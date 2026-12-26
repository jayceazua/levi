//! Cross-OS kernel-authenticated local IPC transport for Levi.
//!
//! Provides a zero-TCP-port local communication channel with OS-native
//! owner-only access controls across all three desktop platforms:
//!
//! - **Linux & macOS (Unix):** `AF_UNIX` Unix Domain Sockets inside an
//!   owner-only `0700` directory with `0600` socket permissions, symlink
//!   rejection, and kernel peer-UID verification (`SO_PEERCRED` on Linux,
//!   `LOCAL_PEERCRED` / `xucred` on macOS & BSD).
//! - **Windows:** Hardened Named Pipes (`\\.\pipe\levi-...`) using
//!   `FILE_FLAG_FIRST_PIPE_INSTANCE` (blocks pipe squatting),
//!   `PIPE_REJECT_REMOTE_CLIENTS` (blocks SMB/network access), and a
//!   protected owner-only SDDL DACL (`D:P(A;;GA;;;OW)(A;;GA;;;SY)`).

use std::fmt::Write as _;
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{LeviError, Result};

mod http_over_socket;
pub mod session_broker;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use http_over_socket::{LocalHttpResponse, send_local_http_json_post};

/// Maximum JSON-RPC or local HTTP frame size accepted over local IPC (`4 MiB`).
pub const MAX_LOCAL_IPC_FRAME_BYTES: usize = 4 * 1024 * 1024;

/// Maximum Unix `sun_path` length tolerated by macOS (`104` bytes minus safety margin).
pub const MAX_UNIX_SOCKET_PATH_BYTES: usize = 96;

/// Default read/write timeout for local IPC connections in seconds.
pub const LOCAL_IPC_IO_TIMEOUT_SECS: u64 = 10;

/// Chunk size used by [`LocalIpcStream`]'s internal read buffer (`8 KiB`).
const LOCAL_IPC_READ_CHUNK_BYTES: usize = 8 * 1024;

/// Maximum accepted length of a Windows Named Pipe leaf name (without `\\.\pipe\`).
const MAX_WINDOWS_PIPE_NAME_LEN: usize = 128;

/// Number of hex characters from the canonical workspace SHA-256 used in endpoint names.
pub(crate) const WORKSPACE_HASH_HEX_LEN: usize = 24;

/// Prefix shared by all Levi Windows named pipes and Unix socket filenames.
pub(crate) const LEVI_ENDPOINT_PREFIX: &str = "levi-";

/// OS-native local transport mechanism used by a verified local channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalTransportKind {
    /// Hardened `AF_UNIX` Unix Domain Socket (Linux, macOS, BSD).
    UnixDomainSocket,
    /// Hardened Windows Named Pipe with owner-only DACL and remote-client rejection.
    WindowsNamedPipe,
}

/// Kernel-verified identity metadata captured for an accepted local IPC peer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedPeerIdentity {
    /// Operating-system user identifier string (numeric UID on Unix, `"windows_current_owner"` on Windows).
    pub os_user_id: String,
    /// Optional peer process identifier reported by the OS kernel.
    pub process_id: Option<u32>,
    /// Underlying OS-native transport used for the connection.
    pub transport_kind: LocalTransportKind,
}

/// Deterministic, workspace-scoped local endpoint address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalEndpoint {
    /// Filesystem path to an owner-only Unix Domain Socket (Linux / macOS / BSD).
    UnixSocketPath(PathBuf),
    /// Windows Named Pipe identifier (without the `\\.\pipe\` prefix).
    WindowsPipeName(String),
}

impl LocalEndpoint {
    /// Computes the deterministic local endpoint for `workspace_root` on the current OS.
    ///
    /// Canonicalizes `workspace_root` when possible and hashes the path so the
    /// resulting endpoint name never leaks folder names and always fits within
    /// macOS's 104-byte `sun_path` limit.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if the platform runtime path is invalid
    /// or exceeds OS path limits.
    pub fn for_workspace(workspace_root: &Path) -> Result<Self> {
        let canonical = workspace_root
            .canonicalize()
            .unwrap_or_else(|_| workspace_root.to_path_buf());
        let workspace_hash = hash_workspace_key(&canonical.to_string_lossy());
        #[cfg(unix)]
        {
            let socket_path = unix::default_socket_path_for_hash(&workspace_hash)?;
            Ok(Self::UnixSocketPath(socket_path))
        }
        #[cfg(windows)]
        {
            let pipe_name = format!("{LEVI_ENDPOINT_PREFIX}{workspace_hash}");
            validate_windows_pipe_name(&pipe_name)?;
            Ok(Self::WindowsPipeName(pipe_name))
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _unused_hash = workspace_hash;
            Err(LeviError::LocalIpc(
                "local socket transport is supported only on Unix and Windows desktop targets"
                    .into(),
            ))
        }
    }

    /// Returns a display-safe description of the endpoint without sensitive data.
    #[must_use]
    pub fn display_label(&self) -> String {
        match self {
            Self::UnixSocketPath(socket_path) => format!("unix://{}", socket_path.display()),
            Self::WindowsPipeName(pipe_name) => format!(r"\\.\pipe\{pipe_name}"),
        }
    }

    /// Returns the OS-native transport kind for this endpoint.
    #[must_use]
    pub const fn transport_kind(&self) -> LocalTransportKind {
        match self {
            Self::UnixSocketPath(_) => LocalTransportKind::UnixDomainSocket,
            Self::WindowsPipeName(_) => LocalTransportKind::WindowsNamedPipe,
        }
    }
}

/// Validates a Windows Named Pipe leaf name (without `\\.\pipe\`) against traversal characters.
///
/// # Errors
///
/// Returns [`LeviError::LocalIpc`] if `pipe_name` is empty, too long, or contains
/// path separators, `..`, or control characters.
pub fn validate_windows_pipe_name(pipe_name: &str) -> Result<()> {
    let trimmed = pipe_name.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_WINDOWS_PIPE_NAME_LEN {
        return Err(LeviError::LocalIpc(format!(
            "Windows pipe name must be between 1 and {MAX_WINDOWS_PIPE_NAME_LEN} characters"
        )));
    }
    if trimmed.contains("..")
        || trimmed.contains('\\')
        || trimmed.contains('/')
        || trimmed.chars().any(char::is_control)
    {
        return Err(LeviError::LocalIpc(
            "Windows pipe name must not contain path separators, '..', or control characters"
                .into(),
        ));
    }
    Ok(())
}

fn hash_workspace_key(workspace_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(workspace_key.as_bytes());
    let digest = hasher.finalize();
    let mut hex_output = String::with_capacity(WORKSPACE_HASH_HEX_LEN);
    for byte in digest.iter().take(WORKSPACE_HASH_HEX_LEN / 2) {
        let _ = write!(hex_output, "{byte:02x}");
    }
    hex_output
}

/// Hardened OS-native local socket / named-pipe listener.
pub struct LocalIpcServer {
    endpoint: LocalEndpoint,
    #[cfg(unix)]
    inner: unix::UnixIpcServer,
    #[cfg(windows)]
    inner: windows::WindowsIpcServer,
}

impl LocalIpcServer {
    /// Binds a hardened local IPC listener at `endpoint`.
    ///
    /// On Unix, creates the parent directory with `0700`, verifies ownership,
    /// rejects symlinks, binds the socket, and sets permissions to `0600`.
    /// On Windows, creates a local-only Named Pipe with `FILE_FLAG_FIRST_PIPE_INSTANCE`,
    /// `PIPE_REJECT_REMOTE_CLIENTS`, and an owner-only SDDL DACL.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if permissions, ownership, anti-squatting,
    /// or bind validation fails.
    pub fn bind(endpoint: LocalEndpoint) -> Result<Self> {
        #[cfg(unix)]
        {
            let LocalEndpoint::UnixSocketPath(ref socket_path) = endpoint else {
                return Err(LeviError::LocalIpc(
                    "Unix builds require LocalEndpoint::UnixSocketPath".into(),
                ));
            };
            let inner = unix::UnixIpcServer::bind(socket_path)?;
            Ok(Self { endpoint, inner })
        }
        #[cfg(windows)]
        {
            let LocalEndpoint::WindowsPipeName(ref pipe_name) = endpoint else {
                return Err(LeviError::LocalIpc(
                    "Windows builds require LocalEndpoint::WindowsPipeName".into(),
                ));
            };
            let inner = windows::WindowsIpcServer::bind(pipe_name)?;
            Ok(Self { endpoint, inner })
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _unused_endpoint = endpoint;
            Err(LeviError::LocalIpc(
                "local IPC server is unsupported on this platform".into(),
            ))
        }
    }

    /// Returns the bound endpoint metadata.
    #[must_use]
    pub const fn endpoint(&self) -> &LocalEndpoint {
        &self.endpoint
    }

    /// Switches the underlying listener between blocking and nonblocking accept modes.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if the OS refuses to update nonblocking mode.
    pub fn set_nonblocking(&self, nonblocking: bool) -> Result<()> {
        self.inner.set_nonblocking(nonblocking)
    }

    /// Accepts one local connection and enforces kernel-level peer authentication.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if accepting fails or if the connecting peer
    /// does not match the current OS user.
    pub fn accept_verified(&self) -> Result<(LocalIpcStream, VerifiedPeerIdentity)> {
        self.inner.accept_verified()
    }
}

/// Bidirectional, chunk-buffered stream connected over a verified OS-native local channel.
pub struct LocalIpcStream {
    #[cfg(unix)]
    inner: unix::UnixIpcStream,
    #[cfg(windows)]
    inner: windows::WindowsIpcStream,
    read_buffer: Vec<u8>,
    read_cursor: usize,
}

impl LocalIpcStream {
    #[cfg(unix)]
    pub(crate) const fn from_unix(inner: unix::UnixIpcStream) -> Self {
        Self {
            inner,
            read_buffer: Vec::new(),
            read_cursor: 0,
        }
    }

    #[cfg(windows)]
    pub(crate) const fn from_windows(inner: windows::WindowsIpcStream) -> Self {
        Self {
            inner,
            read_buffer: Vec::new(),
            read_cursor: 0,
        }
    }

    /// Connects to a verified owner-owned local endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if endpoint verification or connection fails.
    pub fn connect(endpoint: &LocalEndpoint) -> Result<Self> {
        #[cfg(unix)]
        {
            let LocalEndpoint::UnixSocketPath(socket_path) = endpoint else {
                return Err(LeviError::LocalIpc(
                    "Unix builds require LocalEndpoint::UnixSocketPath".into(),
                ));
            };
            Ok(Self::from_unix(unix::UnixIpcStream::connect(
                socket_path,
                Duration::from_secs(LOCAL_IPC_IO_TIMEOUT_SECS),
            )?))
        }
        #[cfg(windows)]
        {
            let LocalEndpoint::WindowsPipeName(pipe_name) = endpoint else {
                return Err(LeviError::LocalIpc(
                    "Windows builds require LocalEndpoint::WindowsPipeName".into(),
                ));
            };
            Ok(Self::from_windows(windows::WindowsIpcStream::connect(
                pipe_name,
            )?))
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _unused_endpoint = endpoint;
            Err(LeviError::LocalIpc(
                "local IPC client is unsupported on this platform".into(),
            ))
        }
    }

    /// Reads one newline-delimited UTF-8 frame up to `max_bytes` bytes using 8 KiB chunk reads.
    ///
    /// Returns `Ok(None)` cleanly on EOF before any bytes are read.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if the frame exceeds `max_bytes`, is invalid
    /// UTF-8, or encounters an I/O error.
    pub fn read_bounded_line(&mut self, max_bytes: usize) -> Result<Option<String>> {
        read_bounded_line_from_buf_read(self, max_bytes)
    }

    /// Writes a single newline-delimited UTF-8 payload and flushes immediately.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if the payload exceeds
    /// [`MAX_LOCAL_IPC_FRAME_BYTES`] or writing fails.
    pub fn write_bounded_line(&mut self, payload: &str) -> Result<()> {
        if payload.len() > MAX_LOCAL_IPC_FRAME_BYTES {
            return Err(LeviError::LocalIpc(format!(
                "outbound local IPC frame ({} bytes) exceeds limit ({MAX_LOCAL_IPC_FRAME_BYTES} bytes)",
                payload.len()
            )));
        }
        self.write_all(payload.as_bytes())
            .and_then(|()| self.write_all(b"\n"))
            .and_then(|()| self.flush())
            .map_err(|error| {
                LeviError::LocalIpc(format!("failed writing local IPC frame: {error}"))
            })
    }
}

impl Read for LocalIpcStream {
    fn read(&mut self, destination: &mut [u8]) -> io::Result<usize> {
        let available = self.fill_buf()?;
        let copy_count = available.len().min(destination.len());
        destination[..copy_count].copy_from_slice(&available[..copy_count]);
        self.consume(copy_count);
        Ok(copy_count)
    }
}

impl BufRead for LocalIpcStream {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.read_cursor >= self.read_buffer.len() {
            self.read_buffer.resize(LOCAL_IPC_READ_CHUNK_BYTES, 0);
            let bytes_read = self.inner.read(&mut self.read_buffer)?;
            self.read_buffer.truncate(bytes_read);
            self.read_cursor = 0;
        }
        Ok(&self.read_buffer[self.read_cursor..])
    }

    fn consume(&mut self, amount: usize) {
        self.read_cursor = (self.read_cursor + amount).min(self.read_buffer.len());
    }
}

impl Write for LocalIpcStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.inner.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Reads a single newline-terminated UTF-8 line from a buffered reader without exceeding `max_bytes`.
///
/// Uses chunked `BufRead::fill_buf` / `consume` instead of 1-byte syscalls.
///
/// # Errors
///
/// Returns [`LeviError::LocalIpc`] if the line exceeds `max_bytes`, contains invalid
/// UTF-8, or fails to read.
pub fn read_bounded_line_from_buf_read<ReaderType: BufRead>(
    reader: &mut ReaderType,
    max_bytes: usize,
) -> Result<Option<String>> {
    let mut collected_bytes = Vec::new();
    loop {
        let available = reader.fill_buf().map_err(|error| {
            LeviError::LocalIpc(format!("failed reading local IPC frame: {error}"))
        })?;
        if available.is_empty() {
            if collected_bytes.is_empty() {
                return Ok(None);
            }
            break;
        }
        if let Some(newline_index) = available.iter().position(|byte| *byte == b'\n') {
            if collected_bytes.len() + newline_index > max_bytes {
                return Err(LeviError::LocalIpc(format!(
                    "incoming local IPC frame exceeded maximum size of {max_bytes} bytes"
                )));
            }
            collected_bytes.extend_from_slice(&available[..newline_index]);
            reader.consume(newline_index + 1);
            break;
        }
        if collected_bytes.len() + available.len() > max_bytes {
            return Err(LeviError::LocalIpc(format!(
                "incoming local IPC frame exceeded maximum size of {max_bytes} bytes"
            )));
        }
        let consumed_count = available.len();
        collected_bytes.extend_from_slice(available);
        reader.consume(consumed_count);
    }
    if collected_bytes.last() == Some(&b'\r') {
        collected_bytes.pop();
    }
    let decoded = String::from_utf8(collected_bytes).map_err(|error| {
        LeviError::LocalIpc(format!("invalid UTF-8 in local IPC frame: {error}"))
    })?;
    Ok(Some(decoded))
}
