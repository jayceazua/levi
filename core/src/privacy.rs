//! Auditable PII privacy firewall for Levi.
//!
//! Intentionally small and self-contained so any user can inspect every byte
//! permitted to leave their machine under each [`PrivacyMode`].

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::pii_scanner::{contains_pii_span, redact_pii_spans};
use crate::validation;

/// Explicit user-controlled outbound privacy modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyMode {
    /// Zero outbound bytes leave the device (local rules / local models only).
    AirGappedLocal,
    /// Only scrubbed merchant name and optional 4-digit MCC may leave.
    RedactedMerchantLookup,
    /// Only summed category totals may leave for tax-strategy Q&A.
    AggregatesOnlyStrategy,
}

/// Allowlisted outbound payload for merchant verification only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerchantLookupPayload {
    /// Scrubbed merchant descriptor.
    pub merchant: String,
    /// Optional validated 4-digit merchant category code.
    pub mcc: Option<String>,
}

/// Allowlisted outbound payload containing only summed category totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AggregatesPayload {
    /// Four-digit federal tax year.
    pub tax_year: i32,
    /// Map of safe category label to exact cent-formatted total string.
    pub category_totals: BTreeMap<String, String>,
}

fn is_valid_mcc(value: &str) -> bool {
    value.len() == 4 && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_safe_category_label(label: &str) -> bool {
    (1..=64).contains(&label.len())
        && label.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(byte, b' ' | b'&' | b'/' | b'(' | b')' | b',' | b'.' | b'-')
        })
}

/// Returns `true` if `text` matches any high-risk identifier span.
#[must_use]
pub fn contains_pii(text: &str) -> bool {
    contains_pii_span(text)
}

/// Redacts all configured PII spans from arbitrary text in linear `O(n)` time.
///
/// Runs an initial pass on the raw layout (catching line-bounded addresses and
/// labeled accounts), collapses whitespace, and re-runs to a fixed point so
/// identifiers split across PDF line breaks cannot re-form after collapse.
#[must_use]
pub fn scrub_text(raw: &str, max_len: Option<usize>) -> String {
    let first_pass = redact_pii_spans(raw);
    let mut collapsed = first_pass.split_whitespace().collect::<Vec<_>>().join(" ");
    for _ in 0..3 {
        if !contains_pii_span(&collapsed) {
            break;
        }
        let next = redact_pii_spans(&collapsed);
        if next == collapsed {
            break;
        }
        collapsed = next.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    match max_len {
        Some(limit) => collapsed.chars().take(limit).collect(),
        None => collapsed,
    }
}

/// Strips PII-like tokens from a raw bank merchant description (max 80 chars).
#[must_use]
pub fn scrub_merchant_string(raw: &str) -> String {
    scrub_text(raw, Some(80))
}

fn validate_mcc(mcc: Option<&str>) -> Result<Option<String>> {
    match mcc {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if !is_valid_mcc(trimmed) {
                return Err(LeviError::PrivacyViolation(format!(
                    "invalid 4-digit MCC code: '{trimmed}'"
                )));
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn validate_category_label(category: &str) -> Result<String> {
    let label = category.trim();
    if !is_safe_category_label(label) {
        return Err(LeviError::PrivacyViolation(format!(
            "category label contains disallowed characters: '{label}'"
        )));
    }
    if contains_pii(label) {
        return Err(LeviError::PrivacyViolation(format!(
            "category label appears to contain PII: '{label}'"
        )));
    }
    Ok(label.to_owned())
}

/// Builds a strictly allowlisted merchant lookup payload.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if `mode` is not
/// [`PrivacyMode::RedactedMerchantLookup`], the scrubbed merchant string is
/// empty, or `mcc` is not a valid 4-digit code.
pub fn build_merchant_lookup_payload(
    raw_merchant: &str,
    mode: PrivacyMode,
    mcc: Option<&str>,
) -> Result<MerchantLookupPayload> {
    if mode != PrivacyMode::RedactedMerchantLookup {
        return Err(LeviError::PrivacyViolation(
            "merchant lookup outbound payload is blocked in this mode".into(),
        ));
    }
    let merchant = scrub_merchant_string(raw_merchant);
    if merchant.is_empty() {
        return Err(LeviError::PrivacyViolation(
            "merchant description is empty after scrub".into(),
        ));
    }
    Ok(MerchantLookupPayload {
        merchant,
        mcc: validate_mcc(mcc)?,
    })
}

/// Builds an allowlisted category-totals payload for tax strategy Q&A.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if `mode` is
/// [`PrivacyMode::AirGappedLocal`], `tax_year` is out of range, or any label
/// contains disallowed characters or PII patterns.
pub fn build_aggregates_payload(
    tax_year: i32,
    category_totals: &BTreeMap<String, Decimal>,
    mode: PrivacyMode,
) -> Result<AggregatesPayload> {
    if mode == PrivacyMode::AirGappedLocal {
        return Err(LeviError::PrivacyViolation(
            "outbound strategy payload is blocked in air_gapped_local mode".into(),
        ));
    }
    let valid_year = validation::validate_tax_year(
        tax_year,
        validation::DEFAULT_MIN_YEAR,
        validation::DEFAULT_MAX_YEAR,
        LeviError::PrivacyViolation,
    )?;

    let mut normalized = BTreeMap::new();
    for (category, total) in category_totals {
        let label = validate_category_label(category)?;
        normalized.insert(label, total.round_dp(2).to_string());
    }
    Ok(AggregatesPayload {
        tax_year: valid_year,
        category_totals: normalized,
    })
}
