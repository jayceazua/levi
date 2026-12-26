//! Append-only local audit log and `Draft -> Reviewed -> Approved` sign-off state.
//!
//! Stores records inside `<YYYY>/04_audit_binder/audit_log.jsonl`. Any change
//! to the SHA-256 digest of the underlying binder inputs automatically moves an
//! `Approved` or `Reviewed` return back to `Draft` so stale sign-offs never
//! slip into a filing packet.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::validation;

/// Review lifecycle state for a tax-year audit binder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReturnStatus {
    /// Work in progress or invalidated after input edits.
    Draft,
    /// Reviewed against source docs and citations.
    Reviewed,
    /// Signed off for export / filing.
    Approved,
}

/// Role recorded on a sign-off transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignOffRole {
    /// Taxpayer self-reviewing a DIY return.
    TaxpayerSelf,
    /// Non-signing or internal preparer.
    Preparer,
    /// Licensed CPA or Enrolled Agent reviewer.
    CpaEa,
}

/// Single immutable event appended to `audit_log.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    /// ISO-8601 UTC timestamp provided by caller (deterministic in tests).
    pub timestamp: String,
    /// Tax year governed by this binder.
    pub tax_year: i32,
    /// Human-readable reviewer/actor name.
    pub actor: String,
    /// Role of `actor`.
    pub role: SignOffRole,
    /// Resulting binder status.
    pub status: ReturnStatus,
    /// Hex SHA-256 digest of binder inputs at sign-off time.
    pub input_sha256: String,
    /// Optional concise note attached to the transition.
    #[serde(default)]
    pub note: Option<String>,
}

/// Computes a lowercase hex SHA-256 digest for arbitrary binder input bytes.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    validation::sha256_hex(bytes)
}

/// Validates and appends a sign-off event to `log_path`.
///
/// Enforces forward transitions (`Draft -> Reviewed -> Approved`) or explicit
/// reset back to `Draft`.
///
/// # Errors
///
/// Returns [`LeviError::AuditTrail`] for blank actor/timestamp/hash or illegal
/// direct `Draft -> Approved` skips, or [`LeviError::Io`] on write failure.
pub fn record_sign_off(log_path: &Path, event: &AuditEvent) -> Result<Vec<AuditEvent>> {
    if event.actor.trim().is_empty()
        || event.timestamp.trim().is_empty()
        || !validation::is_valid_sha256_hex(&event.input_sha256)
    {
        return Err(LeviError::AuditTrail(
            "actor, timestamp, and valid lowercase 64-char hex input_sha256 are required".into(),
        ));
    }

    let mut events = load_audit_log(log_path)?;
    let previous_status = events
        .last()
        .map_or(ReturnStatus::Draft, |entry| entry.status);
    let previous_hash = events.last().map(|entry| entry.input_sha256.as_str());

    if event.status == ReturnStatus::Approved
        && (previous_status != ReturnStatus::Reviewed
            || previous_hash != Some(event.input_sha256.as_str()))
    {
        return Err(LeviError::AuditTrail(
            "cannot approve without a matching Reviewed event for the exact same input SHA-256"
                .into(),
        ));
    }

    events.push(event.clone());
    let mut lines = Vec::with_capacity(events.len());
    for item in &events {
        lines.push(
            serde_json::to_string(item)
                .map_err(|error| LeviError::AuditTrail(error.to_string()))?,
        );
    }
    let mut content = lines.join("\n");
    content.push('\n');
    validation::atomic_write_text(log_path, &content)?;
    Ok(events)
}

/// Loads all recorded events from `log_path` (returns empty vector if absent).
///
/// # Errors
///
/// Returns [`LeviError::Io`] on read failure or [`LeviError::AuditTrail`] if a
/// JSONL line cannot be parsed.
pub fn load_audit_log(log_path: &Path) -> Result<Vec<AuditEvent>> {
    if !log_path.exists() {
        return Ok(Vec::new());
    }
    let raw = validation::read_text(log_path)?;
    let mut events = Vec::new();
    for (line_index, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: AuditEvent = serde_json::from_str(trimmed).map_err(|parse_error| {
            LeviError::AuditTrail(format!(
                "invalid audit log line {}: {parse_error}",
                line_index + 1
            ))
        })?;
        events.push(parsed);
    }
    Ok(events)
}

/// Computes the effective status given the latest `current_input_sha256`.
///
/// Automatically downgrades `Reviewed`/`Approved` to `Draft` whenever inputs change.
#[must_use]
pub fn effective_status(events: &[AuditEvent], current_input_sha256: &str) -> ReturnStatus {
    match events.last() {
        Some(last) if last.input_sha256 == current_input_sha256 => last.status,
        _ => ReturnStatus::Draft,
    }
}
