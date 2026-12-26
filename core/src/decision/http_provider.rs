//! Live HTTP and local-socket [`DecisionProvider`] implementations gated behind the `live-ai` feature.
//!
//! Every outbound call passes through:
//! 1. Strict endpoint validation (loopback `url::Url` host parsing, zero redirects, or OS-native local socket)
//! 2. Hard PII scrubbing (`crate::privacy::scrub_merchant_string`)
//! 3. Zero-retention gating (`decide_safely`)
//! 4. Append-only byte accounting (`crate::network_log::append_network_log`)

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::decision::provider::{DecisionAnswer, DecisionProvider, DecisionQuestion};
use crate::error::{LeviError, Result};
use crate::local_ipc::{LocalEndpoint, send_local_http_json_post, validate_windows_pipe_name};
use crate::network_log::{NetworkLogEntry, append_network_log};
use crate::privacy;

const DEFAULT_LOCAL_LLM_ROUTE: &str = "/decide";
const LOCAL_SOCKET_LOG_HOST: &str = "local_socket";
const HTTP_STATUS_OK_START: u16 = 200;
const HTTP_STATUS_OK_END_EXCLUSIVE: u16 = 300;

/// Supported live AI provider backends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveProviderKind {
    /// Local loopback (`http://127.0.0.1:11434`) or local socket (`unix://` / `pipe://`) model server.
    OllamaLocal,
    /// Google Gemini API (requires explicit paid zero-retention opt-in + BYO key).
    Gemini,
    /// OpenAI-compatible JSON endpoint (requires explicit zero-retention opt-in + BYO key).
    OpenAiCompatible,
}

/// Configuration for a live privacy-firewalled [`HttpDecisionProvider`].
#[derive(Debug, Clone)]
pub struct HttpProviderConfig {
    /// Target backend kind.
    pub kind: LiveProviderKind,
    /// Model identifier (e.g. `"llama3.2"`, `"gemini-2.5-flash"`).
    pub model_id: String,
    /// Endpoint URL (`http://127.0.0.1:...`, `http://localhost:...`, `http://[::1]:...`,
    /// `unix:///path/to/socket.sock`, or `pipe://pipe-name` for `OllamaLocal`).
    pub endpoint_url: String,
    /// Optional BYO API key supplied from OS Keychain at runtime (never logged).
    pub api_key: Option<String>,
    /// Explicit user confirmation that this endpoint does not train on or retain payloads.
    pub zero_retention_confirmed: bool,
    /// Active privacy mode string written into `_levi/network_log.jsonl`.
    pub privacy_mode: String,
    /// Path to `_levi/network_log.jsonl`.
    pub network_log_path: PathBuf,
}

enum ResolvedTransport {
    Http {
        endpoint_host: String,
        client: reqwest::blocking::Client,
    },
    LocalSocket {
        endpoint: LocalEndpoint,
        request_route: String,
    },
}

/// Privacy-firewalled HTTP & local-socket [`DecisionProvider`] compiled only with feature `live-ai`.
pub struct HttpDecisionProvider {
    config: HttpProviderConfig,
    transport: ResolvedTransport,
}

impl HttpDecisionProvider {
    /// Validates configuration and constructs an HTTP or local-socket decision provider.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::PrivacyViolation`] if `OllamaLocal` points at a non-loopback host
    /// or malformed local socket URI, or [`LeviError::Verification`] if the HTTP client fails
    /// to initialize.
    pub fn new(config: HttpProviderConfig) -> Result<Self> {
        let transport = resolve_transport(&config)?;
        Ok(Self { config, transport })
    }
}

fn resolve_transport(config: &HttpProviderConfig) -> Result<ResolvedTransport> {
    if config.kind == LiveProviderKind::OllamaLocal {
        return resolve_local_transport(&config.endpoint_url);
    }
    let parsed_url = Url::parse(&config.endpoint_url).map_err(|error| {
        LeviError::PrivacyViolation(format!("invalid provider endpoint URL: {error}"))
    })?;
    if parsed_url.scheme() != "https" {
        return Err(LeviError::PrivacyViolation(
            "remote AI provider endpoints must use https://".into(),
        ));
    }
    let endpoint_host = parsed_url
        .host_str()
        .ok_or_else(|| LeviError::PrivacyViolation("remote AI endpoint missing host".into()))?
        .to_owned();
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| LeviError::Verification(format!("HTTP client init failed: {error}")))?;
    Ok(ResolvedTransport::Http {
        endpoint_host,
        client,
    })
}

fn resolve_local_transport(endpoint_url: &str) -> Result<ResolvedTransport> {
    if let Some(raw_unix) = endpoint_url.strip_prefix("unix://") {
        let (socket_text, request_route) = split_local_route(raw_unix);
        if socket_text.trim().is_empty() {
            return Err(LeviError::PrivacyViolation(
                "unix:// local model endpoint must specify a socket path".into(),
            ));
        }
        return Ok(ResolvedTransport::LocalSocket {
            endpoint: LocalEndpoint::UnixSocketPath(PathBuf::from(socket_text)),
            request_route,
        });
    }
    if let Some(raw_pipe) = endpoint_url.strip_prefix("pipe://") {
        let (pipe_name, request_route) = split_local_route(raw_pipe);
        validate_windows_pipe_name(pipe_name).map_err(|error| {
            LeviError::PrivacyViolation(format!("invalid Windows pipe:// endpoint: {error}"))
        })?;
        return Ok(ResolvedTransport::LocalSocket {
            endpoint: LocalEndpoint::WindowsPipeName(pipe_name.to_owned()),
            request_route,
        });
    }

    let parsed_url = Url::parse(endpoint_url).map_err(|error| {
        LeviError::PrivacyViolation(format!("invalid ollama_local endpoint URL: {error}"))
    })?;
    if parsed_url.scheme() != "http"
        || !parsed_url.username().is_empty()
        || parsed_url.password().is_some()
    {
        return Err(LeviError::PrivacyViolation(
            "ollama_local HTTP endpoint must use plain http:// loopback without embedded credentials"
                .into(),
        ));
    }
    let is_loopback = match parsed_url.host() {
        Some(Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(ipv4_addr)) => ipv4_addr.is_loopback(),
        Some(Host::Ipv6(ipv6_addr)) => ipv6_addr.is_loopback(),
        None => false,
    };
    if !is_loopback {
        return Err(LeviError::PrivacyViolation(
            "ollama_local endpoint must use strict loopback 127.0.0.1, ::1, or localhost".into(),
        ));
    }
    let endpoint_host = match parsed_url.port() {
        Some(port_number) => format!(
            "{}:{port_number}",
            parsed_url.host_str().unwrap_or("localhost")
        ),
        None => parsed_url.host_str().unwrap_or("localhost").to_owned(),
    };
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| LeviError::Verification(format!("HTTP client init failed: {error}")))?;
    Ok(ResolvedTransport::Http {
        endpoint_host,
        client,
    })
}

fn split_local_route(raw_target: &str) -> (&str, String) {
    if let Some((target, route_query)) = raw_target.split_once("?route=")
        && !route_query.trim().is_empty()
    {
        return (target, route_query.trim().to_owned());
    }
    (raw_target, DEFAULT_LOCAL_LLM_ROUTE.to_owned())
}

impl DecisionProvider for HttpDecisionProvider {
    fn model_id(&self) -> &str {
        &self.config.model_id
    }

    fn is_zero_retention(&self) -> bool {
        self.config.kind == LiveProviderKind::OllamaLocal || self.config.zero_retention_confirmed
    }

    fn decide(
        &self,
        shared_state: &str,
        questions: &[DecisionQuestion],
    ) -> Result<Vec<DecisionAnswer>> {
        let scrubbed_state = privacy::scrub_merchant_string(shared_state);
        if privacy::contains_pii(&scrubbed_state) {
            return Err(LeviError::PrivacyViolation(
                "outbound AI state still contains PII after scrubbing".into(),
            ));
        }
        let body = serde_json::json!({
            "model": self.config.model_id,
            "stream": false,
            "state": scrubbed_state,
            "questions": questions,
        });
        let encoded_body = serde_json::to_vec(&body)
            .map_err(|error| LeviError::Verification(format!("request encode failed: {error}")))?;
        let payload_sha256 = crate::audit_trail::sha256_hex(&encoded_body);
        let bytes_sent = u64::try_from(encoded_body.len()).unwrap_or(u64::MAX);

        let (status_code, response_text, logged_host) = match &self.transport {
            ResolvedTransport::Http {
                endpoint_host,
                client,
            } => {
                let mut request = client
                    .post(&self.config.endpoint_url)
                    .header("content-type", "application/json")
                    .body(encoded_body);
                if let Some(api_key) = self.config.api_key.as_deref()
                    && !api_key.trim().is_empty()
                {
                    request = request.bearer_auth(api_key.trim());
                }
                let response = request.send().map_err(|error| {
                    LeviError::Verification(format!("decision HTTP request failed: {error}"))
                })?;
                let status = response.status().as_u16();
                let response_body = response.text().map_err(|error| {
                    LeviError::Verification(format!("response read failed: {error}"))
                })?;
                (status, response_body, endpoint_host.clone())
            }
            ResolvedTransport::LocalSocket {
                endpoint,
                request_route,
            } => {
                let local_response = send_local_http_json_post(
                    endpoint,
                    request_route,
                    &encoded_body,
                    self.config.api_key.as_deref(),
                )?;
                (
                    local_response.status_code,
                    local_response.body,
                    LOCAL_SOCKET_LOG_HOST.to_owned(),
                )
            }
        };

        append_network_log(
            &self.config.network_log_path,
            &NetworkLogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                privacy_mode: self.config.privacy_mode.clone(),
                provider: format!("{:?}", self.config.kind).to_ascii_lowercase(),
                endpoint_host: logged_host,
                bytes_sent,
                payload_sha256,
            },
        )?;

        if !(HTTP_STATUS_OK_START..HTTP_STATUS_OK_END_EXCLUSIVE).contains(&status_code) {
            return Err(LeviError::Verification(format!(
                "decision provider returned HTTP {status_code}"
            )));
        }
        let answers: Vec<DecisionAnswer> = serde_json::from_str(&response_text)
            .map_err(|error| LeviError::Verification(format!("invalid provider JSON: {error}")))?;
        Ok(answers)
    }
}
