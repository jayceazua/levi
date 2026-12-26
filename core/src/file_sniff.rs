//! Deterministic magic-byte and content-header file sniffer.
//!
//! Identifies real document and bank-statement containers from raw leading bytes
//! before falling back to filename extensions, preventing renamed or mislabeled
//! bank exports (e.g., `export.dat` or `download.txt`) from misrouting.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Canonical container format detected from raw file bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SniffedFormat {
    /// Adobe PDF document (`%PDF-`).
    Pdf,
    /// `OpenXML` spreadsheet workbook (`PK\x03\x04` with `.xlsx` or workbook markers).
    XlsxZip,
    /// Open Financial Exchange statement (`OFXHEADER:` or `<OFX>`).
    Ofx,
    /// Quicken Interchange Format (`!Type:` header).
    Qif,
    /// SWIFT MT940 bank statement (`:20:` / `:60F:` / `:61:` tags).
    Mt940,
    /// ISO 20022 CAMT.053 XML bank statement (`<BkToCstmrStmt`).
    Camt053Xml,
    /// Delimited comma-separated statement or ledger text.
    Csv,
    /// Generic UTF-8 plain text (e.g., extracted tax form text or transcript).
    PlainText,
    /// Unrecognized binary payload requiring manual handling.
    BinaryUnknown,
}

fn looks_like_csv(text: &str) -> bool {
    let mut non_empty = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let Some(first) = non_empty.next() else {
        return false;
    };
    let Some(second) = non_empty.next() else {
        return false;
    };
    let first_commas = first.matches(',').count();
    let second_commas = second.matches(',').count();
    first_commas >= 2 && second_commas >= 2
}

/// Inspects raw bytes first (magic bytes & statement headers), then filename extension.
#[must_use]
pub fn sniff_file_format(filename: &str, bytes: &[u8]) -> SniffedFormat {
    if bytes.starts_with(b"%PDF-") {
        return SniffedFormat::Pdf;
    }
    if bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04]) {
        return SniffedFormat::XlsxZip;
    }

    // Check UTF-8 text statement signatures before relying on file extensions.
    let preview_len = bytes.len().min(4096);
    if let Ok(preview) = std::str::from_utf8(&bytes[..preview_len]) {
        let trimmed = preview.trim_start_matches('\u{feff}').trim_start();
        let upper = trimmed.to_ascii_uppercase();
        if upper.contains("OFXHEADER:") || upper.contains("<OFX>") || upper.contains("<STMTTRN>") {
            return SniffedFormat::Ofx;
        }
        if upper.starts_with("!TYPE:") {
            return SniffedFormat::Qif;
        }
        if preview.contains("<BkToCstmrStmt") || preview.contains("camt.053") {
            return SniffedFormat::Camt053Xml;
        }
        if trimmed.contains(":20:") && (trimmed.contains(":60F:") || trimmed.contains(":61:")) {
            return SniffedFormat::Mt940;
        }
        if looks_like_csv(trimmed) {
            return SniffedFormat::Csv;
        }
        if !trimmed.is_empty() {
            return SniffedFormat::PlainText;
        }
    }

    let ext = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .map_or_default(str::to_ascii_lowercase);
    match ext.as_str() {
        "pdf" => SniffedFormat::Pdf,
        "xlsx" | "xls" => SniffedFormat::XlsxZip,
        "ofx" | "qfx" => SniffedFormat::Ofx,
        "qif" => SniffedFormat::Qif,
        "sta" | "mt940" => SniffedFormat::Mt940,
        "xml" => SniffedFormat::Camt053Xml,
        "csv" => SniffedFormat::Csv,
        "txt" => SniffedFormat::PlainText,
        _ => SniffedFormat::BinaryUnknown,
    }
}
