//! Append-only outbound-network audit log (`_levi/network_log.jsonl`).
//!
//! Records byte counts, endpoint host, privacy mode, and payload SHA-256 digest
//! for every outbound request. Raw payloads, secrets, and PII are never logged.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::validation;

/// Single outbound-request audit record stored in `_levi/network_log.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkLogEntry {
    /// ISO-8601 UTC timestamp of the request.
    pub timestamp: String,
    /// Active privacy mode (`air_gapped_local`, `redacted_merchant_lookup`, `aggregates_only_strategy`).
    pub privacy_mode: String,
    /// Logical provider name (e.g. `"ollama_local"`, `"gemini"`, `"openai_compatible"`).
    pub provider: String,
    /// Hostname only (never query strings or credentials).
    pub endpoint_host: String,
    /// Exact UTF-8 byte length transmitted in the outbound payload.
    pub bytes_sent: u64,
    /// SHA-256 hex digest of the transmitted payload body.
    pub payload_sha256: String,
}

/// Aggregated network usage summary shown in the Topbar badge.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NetworkAuditSummary {
    /// Total recorded outbound bytes across all entries.
    pub total_bytes_sent: u64,
    /// Total recorded outbound request count.
    pub request_count: usize,
    /// Most recent entries in chronological order (capped at 20 for UI previews).
    pub recent_entries: Vec<NetworkLogEntry>,
}

/// Appends one validated [`NetworkLogEntry`] line to `_levi/network_log.jsonl`.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the parent directory or file cannot be opened/written,
/// or [`LeviError::JsonParse`] if serialization fails.
pub fn append_network_log(path: &Path, entry: &NetworkLogEntry) -> Result<()> {
    if let Some(parent_directory) = path.parent() {
        fs::create_dir_all(parent_directory).map_err(|source| LeviError::Io {
            path: parent_directory.to_path_buf(),
            source,
        })?;
    }
    let mut encoded = serde_json::to_string(entry).map_err(|source| LeviError::JsonParse {
        path: path.to_path_buf(),
        source,
    })?;
    encoded.push('\n');

    let mut log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|source| LeviError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    log_file
        .write_all(encoded.as_bytes())
        .map_err(|source| LeviError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(())
}

/// Reads and summarizes `_levi/network_log.jsonl`. Returns `0` bytes if missing.
///
/// # Errors
///
/// Returns [`LeviError::Io`] or [`LeviError::JsonParse`] if an existing log file
/// cannot be read or contains malformed JSON lines.
pub fn summarize_network_log(path: &Path) -> Result<NetworkAuditSummary> {
    if !path.is_file() {
        return Ok(NetworkAuditSummary::default());
    }
    let raw_contents = validation::read_text(path)?;
    let mut entries = Vec::new();
    let mut total_bytes_sent = 0u64;
    for raw_line in raw_contents.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: NetworkLogEntry =
            serde_json::from_str(trimmed).map_err(|source| LeviError::JsonParse {
                path: path.to_path_buf(),
                source,
            })?;
        total_bytes_sent = total_bytes_sent.saturating_add(parsed.bytes_sent);
        entries.push(parsed);
    }
    let request_count = entries.len();
    let start_index = request_count.saturating_sub(20);
    let recent_entries = entries.split_off(start_index);
    Ok(NetworkAuditSummary {
        total_bytes_sent,
        request_count,
        recent_entries,
    })
}
