//! Bounded HTTP/1.1 JSON-over-local-socket client for zero-TCP-port local AI runtimes.
//!
//! Sends a single `POST` request directly over a verified OS-native local channel
//! (Unix Domain Socket on macOS/Linux or owner-only Named Pipe on Windows) without
//! ever touching the TCP/IP network stack.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write};

use crate::error::{LeviError, Result};

use super::{LocalEndpoint, LocalIpcStream, MAX_LOCAL_IPC_FRAME_BYTES};

/// Maximum number of HTTP response headers accepted from a local model runtime.
const MAX_LOCAL_HTTP_HEADERS: usize = 64;

/// Response returned by [`send_local_http_json_post`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalHttpResponse {
    /// HTTP status code (for example, `200`).
    pub status_code: u16,
    /// Decoded UTF-8 response body.
    pub body: String,
}

/// Sends an HTTP/1.1 JSON `POST` request directly over a local UDS or Windows Named Pipe
/// without touching the TCP/IP network stack.
///
/// # Errors
///
/// Returns [`LeviError::LocalIpc`] if the request path or token is unsafe, connecting
/// fails, or the HTTP/1.1 status/headers/body fail validation.
pub fn send_local_http_json_post(
    endpoint: &LocalEndpoint,
    request_path: &str,
    json_body: &[u8],
    bearer_token: Option<&str>,
) -> Result<LocalHttpResponse> {
    let header_block = build_local_http_post_headers(request_path, json_body.len(), bearer_token)?;
    let mut stream = LocalIpcStream::connect(endpoint)?;
    stream
        .write_all(header_block.as_bytes())
        .and_then(|()| stream.write_all(json_body))
        .and_then(|()| stream.flush())
        .map_err(|error| {
            LeviError::LocalIpc(format!("failed writing local HTTP request: {error}"))
        })?;

    let mut buffered = BufReader::new(stream);
    let status_code = read_http_status_code(&mut buffered)?;
    let content_length = read_http_content_length(&mut buffered)?;
    let body = read_bounded_http_body(&mut buffered, content_length)?;
    Ok(LocalHttpResponse { status_code, body })
}

fn build_local_http_post_headers(
    request_path: &str,
    body_length: usize,
    bearer_token: Option<&str>,
) -> Result<String> {
    let normalized_path = if request_path.starts_with('/') {
        request_path.to_owned()
    } else {
        format!("/{request_path}")
    };
    if normalized_path
        .chars()
        .any(|character| character.is_control() || character.is_whitespace())
    {
        return Err(LeviError::LocalIpc(
            "local HTTP request path must not contain whitespace or control characters".into(),
        ));
    }

    let mut header_block = format!(
        "POST {normalized_path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {body_length}\r\nConnection: close\r\n"
    );
    if let Some(token) = bearer_token
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        if token.chars().any(char::is_control) {
            return Err(LeviError::LocalIpc(
                "bearer token must not contain control characters".into(),
            ));
        }
        let _ = write!(header_block, "Authorization: Bearer {token}\r\n");
    }
    header_block.push_str("\r\n");
    Ok(header_block)
}

fn read_http_status_code<ReaderType: BufRead>(reader: &mut ReaderType) -> Result<u16> {
    let mut status_line = String::new();
    reader.read_line(&mut status_line).map_err(|error| {
        LeviError::LocalIpc(format!("failed reading local HTTP status: {error}"))
    })?;
    let mut segments = status_line.split_whitespace();
    let version = segments.next().unwrap_or_default();
    let code_text = segments.next().unwrap_or_default();
    if !version.starts_with("HTTP/1.") {
        return Err(LeviError::LocalIpc(format!(
            "unexpected local HTTP status line: '{status_line}'"
        )));
    }
    code_text.parse::<u16>().map_err(|error| {
        LeviError::LocalIpc(format!(
            "invalid local HTTP status code '{code_text}': {error}"
        ))
    })
}

fn read_http_content_length<ReaderType: BufRead>(reader: &mut ReaderType) -> Result<Option<usize>> {
    let mut content_length: Option<usize> = None;
    for _header_index in 0..MAX_LOCAL_HTTP_HEADERS {
        let mut header_line = String::new();
        let bytes_read = reader.read_line(&mut header_line).map_err(|error| {
            LeviError::LocalIpc(format!("failed reading local HTTP header: {error}"))
        })?;
        if bytes_read == 0 || header_line == "\r\n" || header_line == "\n" {
            return Ok(content_length);
        }
        if let Some((name, value)) = header_line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            let parsed_length = value.trim().parse::<usize>().map_err(|error| {
                LeviError::LocalIpc(format!("invalid Content-Length header: {error}"))
            })?;
            if parsed_length > MAX_LOCAL_IPC_FRAME_BYTES {
                return Err(LeviError::LocalIpc(format!(
                    "local HTTP response body ({parsed_length} bytes) exceeds limit"
                )));
            }
            content_length = Some(parsed_length);
        }
    }
    Err(LeviError::LocalIpc(format!(
        "local HTTP response exceeded maximum header count ({MAX_LOCAL_HTTP_HEADERS})"
    )))
}

fn read_bounded_http_body<ReaderType: BufRead>(
    reader: &mut ReaderType,
    content_length: Option<usize>,
) -> Result<String> {
    let mut body_bytes = Vec::new();
    if let Some(expected_length) = content_length {
        body_bytes.resize(expected_length, 0);
        reader.read_exact(&mut body_bytes).map_err(|error| {
            LeviError::LocalIpc(format!("failed reading local HTTP body: {error}"))
        })?;
    } else {
        let mut limited = reader.take((MAX_LOCAL_IPC_FRAME_BYTES as u64) + 1);
        limited.read_to_end(&mut body_bytes).map_err(|error| {
            LeviError::LocalIpc(format!("failed reading local HTTP body: {error}"))
        })?;
        if body_bytes.len() > MAX_LOCAL_IPC_FRAME_BYTES {
            return Err(LeviError::LocalIpc(
                "local HTTP response exceeded maximum frame size".into(),
            ));
        }
    }
    String::from_utf8(body_bytes)
        .map_err(|error| LeviError::LocalIpc(format!("invalid UTF-8 response body: {error}")))
}
