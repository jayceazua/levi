//! Structured PDF `AcroForm` field extraction (Layer 1) and deterministic verifier
//! for optional local-model JSON extraction claims (Layer 3).
//!
//! Zero regular expressions are used anywhere in this module.

use std::collections::BTreeMap;

use lopdf::{Document, Object};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::doc_lexer::extract_currency_from_slice;
use crate::error::{LeviError, Result};

/// A single structured extraction claim emitted by a local/offline model or OCR pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuredExtractionClaim {
    /// Canonical form label (e.g., `"W-2"`, `"1099-INT"`, `"1099-DIV"`, `"1099-B"`).
    pub form_type: String,
    /// Official box identifier (e.g., `"Box 1"`, `"Box 1a"`, `"Box 1b"`).
    pub box_id: String,
    /// Exact decimal amount asserted by the extractor.
    pub amount: Decimal,
    /// 1-based page number inside the source PDF.
    pub page: u32,
    /// Verbatim source excerpt that MUST appear inside the source document text.
    pub verbatim_quote: String,
}

/// Verified outcome for a [`StructuredExtractionClaim`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedExtractionClaim {
    /// The original claim that passed verbatim and decimal verification.
    pub claim: StructuredExtractionClaim,
    /// Always `true` when returned inside the verified set.
    pub grounded: bool,
}

fn decode_pdf_string(obj: &Object) -> Option<String> {
    match obj {
        Object::String(bytes, _) | Object::Name(bytes) => {
            Some(String::from_utf8_lossy(bytes).trim().to_owned())
        }
        Object::Integer(val) => Some(val.to_string()),
        Object::Real(val) => Some(val.to_string()),
        _ => None,
    }
}

fn resolve_object<'a>(doc: &'a Document, obj: &'a Object) -> Option<&'a Object> {
    match obj {
        Object::Reference(id) => doc.get_object(*id).ok(),
        other => Some(other),
    }
}

/// Reads interactive `AcroForm` `/T` → `/V` field pairs directly from PDF bytes (Layer 1).
///
/// Returns an empty map when the PDF has no `AcroForm` fields (e.g., flattened printouts)
/// so callers seamlessly fall through to Layer 2 lexical parsing.
#[must_use]
pub fn extract_pdf_acroform_fields(pdf_bytes: &[u8]) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    let Ok(doc) = Document::load_mem(pdf_bytes) else {
        return fields;
    };
    for object in doc.objects.values() {
        let Ok(dict) = object.as_dict() else {
            continue;
        };
        let Ok(name_obj) = dict.get(b"T") else {
            continue;
        };
        let Ok(val_obj) = dict.get(b"V") else {
            continue;
        };
        let Some(name_resolved) = resolve_object(&doc, name_obj) else {
            continue;
        };
        let Some(val_resolved) = resolve_object(&doc, val_obj) else {
            continue;
        };
        if let (Some(name), Some(value)) = (
            decode_pdf_string(name_resolved),
            decode_pdf_string(val_resolved),
        ) && !name.is_empty()
            && !value.is_empty()
        {
            fields.insert(name, value);
        }
    }
    fields
}

/// Formats extracted `AcroForm` fields as clean `Field: Value` lines for downstream box mapping.
#[must_use]
pub fn acroform_fields_to_text(fields: &BTreeMap<String, String>) -> String {
    let mut lines = Vec::with_capacity(fields.len());
    for (key, value) in fields {
        lines.push(format!("{key}: {value}"));
    }
    lines.join("\n")
}

/// Deterministically verifies local-model extraction claims against the actual source text.
///
/// Rejects any claim whose `verbatim_quote` does not exist in `source_text` or whose
/// exact [`Decimal`] amount disagrees with the number present inside `verbatim_quote`.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] on any ungrounded or numerically mismatched claim.
pub fn verify_structured_claims(
    source_text: &str,
    claims: &[StructuredExtractionClaim],
) -> Result<Vec<VerifiedExtractionClaim>> {
    let normalized_source = source_text.to_ascii_lowercase();
    let mut verified = Vec::with_capacity(claims.len());

    for claim in claims {
        let quote = claim.verbatim_quote.trim();
        if quote.is_empty() {
            return Err(LeviError::Verification(format!(
                "rejected claim for {} {}: empty verbatim quote",
                claim.form_type, claim.box_id
            )));
        }
        if !normalized_source.contains(&quote.to_ascii_lowercase()) {
            return Err(LeviError::Verification(format!(
                "rejected ungrounded claim for {} {}: quote not found in source text",
                claim.form_type, claim.box_id
            )));
        }
        let quoted_amount = extract_currency_from_slice(quote).ok_or_else(|| {
            LeviError::Verification(format!(
                "rejected claim for {} {}: verbatim quote contains no parseable amount",
                claim.form_type, claim.box_id
            ))
        })?;
        if quoted_amount != claim.amount.round_dp(2) {
            return Err(LeviError::Verification(format!(
                "rejected mismatched amount for {} {}: claimed {} vs quoted {}",
                claim.form_type, claim.box_id, claim.amount, quoted_amount
            )));
        }
        verified.push(VerifiedExtractionClaim {
            claim: claim.clone(),
            grounded: true,
        });
    }
    Ok(verified)
}
