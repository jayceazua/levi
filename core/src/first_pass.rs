//! Intelligent messy-upload organizer, box-value extractor, and first-pass
//! Form 1040 assembler with inline `"Your call"` judgment flags.
//!
//! Users can drop a mixed pile of tax documents (`W-2`, `1099-INT`, `1099-DIV`,
//! `1099-NEC`, `Schedule K-1`, `Form 1098`, receipts, and statements). Levi
//! deduplicates by SHA-256, routes each file into its exact year/bucket folder,
//! extracts verified box amounts locally with exact [`Decimal`] math, populates
//! first-pass `Form 1040` lines with source badges, and flags gray-area tax
//! decisions inline instead of guessing silently.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::audit_trail;
use crate::doc_lexer::{
    KeyValueRow, contains_phrase, find_columnar_box_amount, parse_key_value_rows,
};
use crate::error::{LeviError, Result};
use crate::pdf_intake::{
    DocumentKind, classify_document_text, detect_document_tax_year, extract_pdf_pages,
};
use crate::profile::WorkspaceLayout;
use crate::schema_extract::{acroform_fields_to_text, extract_pdf_acroform_fields};

/// Raw dropped document payload supplied either from disk or browser upload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DroppedDocumentInput {
    /// Base filename (e.g., `"2025_W2_Northwind.pdf"`).
    pub filename: String,
    /// Extracted UTF-8 text layer (empty when scanned/image-only).
    pub text: String,
}

/// Taxpayer configuration used to assemble a first-pass Form 1040.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstPassConfig {
    /// Active filing tax year.
    pub tax_year: i32,
    /// Applicable IRS standard deduction for the taxpayer's filing status.
    pub standard_deduction: Decimal,
    /// Whether the taxpayer profile already recorded dependents.
    pub has_dependents_in_profile: bool,
}

/// Organized routing & box-extraction result for one dropped document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganizedDocument {
    /// Original filename dropped by the user.
    pub filename: String,
    /// Lowercase SHA-256 hex digest of the document payload.
    pub sha256: String,
    /// Classified document kind.
    pub kind: DocumentKind,
    /// Specific human-readable IRS form label (e.g., `"W-2"`, `"1099-INT"`, `"K-1"`).
    pub form_label: String,
    /// Automatically detected tax year (`None` when ambiguous).
    pub detected_tax_year: Option<i32>,
    /// Organized vault folder path (e.g., `"2025/02_source_docs/income_forms"`).
    pub target_folder: String,
    /// Extracted payer, employer, lender, partnership, or vendor name.
    pub payer_name: String,
    /// Primary dollar amount extracted from the form box (`None` when unreadable).
    pub extracted_amount: Option<Decimal>,
    /// Federal income tax withheld when present (e.g., `W-2 Box 2`).
    pub withholding_amount: Option<Decimal>,
    /// Target `Form 1040` line code populated by this document (e.g., `"1a"`, `"2b"`, `"8"`).
    pub target_line_code: String,
    /// Verified green source tag shown under the Form 1040 line (e.g., `"W-2 · Northwind Co."`).
    pub source_badge: String,
    /// `true` when an identical SHA-256 payload already appeared in this batch.
    pub is_duplicate: bool,
    /// `true` when the file is image-only, unclassified, or missing an extractable box figure.
    pub needs_manual_entry: bool,
}

/// One populated Form 1040 line in the prepared first-pass return.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedFormLine {
    /// Canonical line identifier (e.g., `"1040-1a"`).
    pub id: String,
    /// IRS line code (e.g., `"1a"`, `"2b"`, `"3b"`, `"8"`, `"9"`, `"12"`, `"15"`).
    pub line_code: String,
    /// Plain-English IRS line title.
    pub label: String,
    /// Section heading (`"Income"`, `"Deductions"`, `"Taxable Income"`, `"Payments"`).
    pub section: String,
    /// `"source"` when sourced directly from documents, `"calculated"` when summed.
    pub kind: String,
    /// Exact dollar total for this line.
    pub amount: Decimal,
    /// Compact verified source badge (e.g., `"W-2 · Northwind Co."`).
    pub source_badge: Option<String>,
    /// Underlying source filenames contributing to this line.
    pub source_files: Vec<String>,
    /// Governing IRC / IRS instruction citation.
    pub irs_authority: String,
    /// Short audit-proof excerpt summarizing the extracted box(es).
    pub excerpt: String,
}

/// Inline `"Your call"` judgment item surfaced inside the prepared Form 1040.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JudgmentCallFlag {
    /// Stable identifier (e.g., `"call-dependent-eligibility"`).
    pub id: String,
    /// Short prompt shown on the yellow inline bar (e.g., `"Your call: dependent eligibility"`).
    pub title: String,
    /// Plain-English explanation of why human confirmation is required.
    pub reason: String,
    /// Governing IRC citation.
    pub irs_authority: String,
    /// Form line ID this decision impacts.
    pub attached_line_id: String,
    /// Concrete resolution choices shown inline.
    pub options: Vec<String>,
}

/// Complete first-pass return summary produced from a messy document upload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstPassSummary {
    /// Active filing tax year.
    pub tax_year: i32,
    /// Total files dropped in the batch.
    pub files_received: usize,
    /// Unique non-duplicate files processed.
    pub unique_files: usize,
    /// Duplicate files skipped cleanly by SHA-256.
    pub duplicates_skipped: usize,
    /// Files requiring manual review or OCR.
    pub needs_review_count: usize,
    /// Per-file routing and extraction results.
    pub organized_documents: Vec<OrganizedDocument>,
    /// Populated Form 1040 lines ready to inspect.
    pub prepared_lines: Vec<PreparedFormLine>,
    /// Inline `"Your call"` judgment flags requiring user confirmation.
    pub judgment_calls: Vec<JudgmentCallFlag>,
    /// Total Form 1040 Line 1a wages.
    pub wages_total: Decimal,
    /// Total Form 1040 Line 2b taxable interest.
    pub interest_total: Decimal,
    /// Total Form 1040 Line 3b ordinary dividends.
    pub dividends_total: Decimal,
    /// Total Form 1040 Line 3a qualified dividends (subset of Line 3b).
    #[serde(default)]
    pub qualified_dividends_total: Decimal,
    /// Total Form 1040 Line 7 capital gain or (loss) from Schedule D / 1099-B.
    #[serde(default)]
    pub capital_gains_total: Decimal,
    /// Total Form 1040 Line 8 other income (`K-1` / `1099-NEC` / `Schedule C` net).
    pub other_income_total: Decimal,
    /// Total Form 1098 mortgage interest detected.
    pub mortgage_interest_total: Decimal,
    /// Total deductible business receipts detected.
    pub receipts_total: Decimal,
    /// Total federal tax withheld (`W-2 Box 2`).
    pub withholding_total: Decimal,
    /// Form 1040 Line 9 total income.
    pub total_income: Decimal,
    /// Form 1040 Line 15 taxable income.
    pub taxable_income: Decimal,
}

const PAYER_KEYS: &[&[&str]] = &[
    &["employer"],
    &["employer", "name"],
    &["payer"],
    &["payer", "name"],
    &["partnership"],
    &["partnership", "name"],
    &["s", "corp"],
    &["scorp"],
    &["entity"],
    &["entity", "name"],
    &["lender"],
    &["lender", "name"],
    &["institution"],
    &["broker"],
    &["broker", "name"],
    &["vendor"],
    &["merchant"],
    &["from"],
];

fn extract_payer_name(filename: &str, text: &str) -> String {
    for row in parse_key_value_rows(text) {
        if row.value_text.is_empty() {
            continue;
        }
        let matches_key = PAYER_KEYS.iter().any(|key| {
            row.label_tokens.len() == key.len()
                && row
                    .label_tokens
                    .iter()
                    .zip(key.iter())
                    .all(|(actual, expected)| actual == expected)
        });
        if matches_key {
            let trimmed = row.value_text.trim();
            if (2..=64).contains(&trimmed.len()) {
                return trimmed.to_string();
            }
        }
    }
    let stem = Path::new(filename)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(filename);
    let cleaned = stem.replace(['_', '-'], " ");
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        String::from("Uploaded Source")
    } else {
        trimmed.to_string()
    }
}

fn find_unsigned_row_amount(rows: &[KeyValueRow], phrases: &[&[&str]]) -> Option<Decimal> {
    for phrase in phrases {
        for row in rows {
            if let Some(amount) = row.signed_amount
                && !amount.is_sign_negative()
                && contains_phrase(&row.label_tokens, phrase)
            {
                return Some(amount);
            }
        }
    }
    None
}

fn find_signed_row_amount(rows: &[KeyValueRow], phrases: &[&[&str]]) -> Option<Decimal> {
    for phrase in phrases {
        for row in rows {
            if let Some(amount) = row.signed_amount
                && contains_phrase(&row.label_tokens, phrase)
            {
                return Some(amount);
            }
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BrokerSection {
    None,
    Int,
    Div,
    B,
}

struct ConsolidatedBoxes {
    interest: Option<Decimal>,
    ordinary_dividends: Option<Decimal>,
    qualified_dividends: Option<Decimal>,
    capital_gains: Option<Decimal>,
}

fn extract_consolidated_boxes(text: &str) -> ConsolidatedBoxes {
    let rows = parse_key_value_rows(text);
    let mut section = BrokerSection::None;
    let mut interest: Option<Decimal> = None;
    let mut ordinary_dividends: Option<Decimal> = None;
    let mut qualified_dividends: Option<Decimal> = None;
    let mut capital_gains: Option<Decimal> = None;

    for row in &rows {
        let tokens = &row.label_tokens;
        if contains_phrase(tokens, &["1099", "int"]) {
            section = BrokerSection::Int;
        } else if contains_phrase(tokens, &["1099", "div"]) {
            section = BrokerSection::Div;
        } else if contains_phrase(tokens, &["1099", "b"]) {
            section = BrokerSection::B;
        }

        let Some(amount) = row.signed_amount else {
            continue;
        };
        if interest.is_none()
            && !amount.is_sign_negative()
            && (contains_phrase(tokens, &["taxable", "interest"])
                || contains_phrase(tokens, &["interest", "income"])
                || (section == BrokerSection::Int && contains_phrase(tokens, &["box", "1"])))
        {
            interest = Some(amount);
        } else if qualified_dividends.is_none()
            && !amount.is_sign_negative()
            && (contains_phrase(tokens, &["qualified", "dividends"])
                || contains_phrase(tokens, &["box", "1b"]))
        {
            qualified_dividends = Some(amount);
        } else if ordinary_dividends.is_none()
            && !amount.is_sign_negative()
            && (contains_phrase(tokens, &["ordinary", "dividends"])
                || contains_phrase(tokens, &["box", "1a"]))
        {
            ordinary_dividends = Some(amount);
        } else if capital_gains.is_none()
            && (contains_phrase(tokens, &["capital", "gain"])
                || contains_phrase(tokens, &["realized", "gain"])
                || contains_phrase(tokens, &["net", "gain"])
                || section == BrokerSection::B)
        {
            capital_gains = Some(amount);
        }
    }

    ConsolidatedBoxes {
        interest: interest.or_else(|| {
            find_columnar_box_amount(
                text,
                &[&["taxable", "interest"], &["interest", "income"]],
                false,
            )
        }),
        ordinary_dividends: ordinary_dividends.or_else(|| {
            find_columnar_box_amount(
                text,
                &[
                    &["total", "ordinary", "dividends"],
                    &["ordinary", "dividends"],
                    &["1a", "total", "ordinary"],
                ],
                false,
            )
        }),
        qualified_dividends: qualified_dividends.or_else(|| {
            find_columnar_box_amount(
                text,
                &[
                    &["1b", "qualified", "dividends"],
                    &["qualified", "dividends"],
                ],
                false,
            )
        }),
        capital_gains: capital_gains.or_else(|| {
            find_columnar_box_amount(
                text,
                &[&["total", "capital", "gain"], &["capital", "gain"]],
                true,
            )
        }),
    }
}

fn resolve_specific_form_label(kind: DocumentKind, filename: &str, text: &str) -> String {
    let lower = format!("{filename}\n{text}").to_ascii_lowercase();
    match kind {
        DocumentKind::W2 => String::from("W-2"),
        DocumentKind::Form1099Nec => String::from("1099-NEC"),
        DocumentKind::Form1099Broker => {
            let has_int = lower.contains("1099-int") || lower.contains("taxable interest");
            let has_div = lower.contains("1099-div") || lower.contains("ordinary dividends");
            let has_b = lower.contains("1099-b")
                || lower.contains("proceeds from broker")
                || lower.contains("net capital gain")
                || lower.contains("realized gain");
            let section_count = u8::from(has_int) + u8::from(has_div) + u8::from(has_b);
            if lower.contains("consolidated 1099") || section_count >= 2 {
                String::from("Consolidated 1099")
            } else if has_div {
                String::from("1099-DIV")
            } else if has_b {
                String::from("1099-B")
            } else {
                String::from("1099-INT")
            }
        }
        DocumentKind::ScheduleK1 => String::from("K-1"),
        DocumentKind::Form1098 => String::from("1098"),
        DocumentKind::Receipt => String::from("Receipt"),
        DocumentKind::BankStatement => String::from("Bank Statement"),
        DocumentKind::BookkeepingWorkbook => String::from("Books"),
        DocumentKind::PriorYearOrTranscript => String::from("IRS Transcript"),
        DocumentKind::FiledReturn => String::from("Prior 1040"),
        DocumentKind::Unknown => String::from("Unclassified"),
    }
}

fn find_box_unsigned(rows: &[KeyValueRow], text: &str, phrases: &[&[&str]]) -> Option<Decimal> {
    for phrase in phrases {
        if let Some(amount) = find_unsigned_row_amount(rows, &[phrase])
            .or_else(|| find_columnar_box_amount(text, &[phrase], false))
        {
            return Some(amount);
        }
    }
    None
}

fn find_box_signed(rows: &[KeyValueRow], text: &str, phrases: &[&[&str]]) -> Option<Decimal> {
    for phrase in phrases {
        if let Some(amount) = find_signed_row_amount(rows, &[phrase])
            .or_else(|| find_columnar_box_amount(text, &[phrase], true))
        {
            return Some(amount);
        }
    }
    None
}

fn extract_brokerage_amount(
    form_label: &str,
    rows: &[KeyValueRow],
    text: &str,
) -> Option<(Option<Decimal>, Option<Decimal>, &'static str)> {
    match form_label {
        "Consolidated 1099" => {
            let boxes = extract_consolidated_boxes(text);
            let combined = boxes.interest.unwrap_or(Decimal::ZERO)
                + boxes.ordinary_dividends.unwrap_or(Decimal::ZERO)
                + boxes.capital_gains.unwrap_or(Decimal::ZERO);
            let has_any = boxes.interest.is_some()
                || boxes.ordinary_dividends.is_some()
                || boxes.capital_gains.is_some();
            Some((has_any.then_some(combined.round_dp(2)), None, "2b/3b/7"))
        }
        "1099-B" => {
            let cap_gain = find_box_signed(
                rows,
                text,
                &[
                    &["capital", "gain"],
                    &["realized", "gain"],
                    &["net", "gain"],
                    &["1099", "b"],
                ],
            );
            Some((cap_gain, None, "7"))
        }
        "1099-INT" => {
            let interest = find_box_unsigned(
                rows,
                text,
                &[
                    &["box", "1"],
                    &["taxable", "interest"],
                    &["interest", "income"],
                ],
            );
            Some((interest, None, "2b"))
        }
        "1099-DIV" => {
            let dividends = find_box_unsigned(
                rows,
                text,
                &[
                    &["1a", "total", "ordinary", "dividends"],
                    &["box", "1a"],
                    &["total", "ordinary", "dividends"],
                    &["ordinary", "dividends"],
                ],
            );
            let withheld = find_box_unsigned(
                rows,
                text,
                &[&["4", "federal", "income", "tax", "withheld"]],
            );
            Some((dividends, withheld, "3b"))
        }
        _ => None,
    }
}

fn extract_document_amounts(
    form_label: &str,
    text: &str,
) -> (Option<Decimal>, Option<Decimal>, &'static str) {
    let rows = parse_key_value_rows(text);
    if let Some(brokerage) = extract_brokerage_amount(form_label, &rows, text) {
        return brokerage;
    }
    match form_label {
        "W-2" => {
            let wages = find_box_unsigned(
                &rows,
                text,
                &[
                    &["1", "wages", "tips"],
                    &["box", "1"],
                    &["wages", "tips"],
                    &["wages"],
                ],
            );
            let withheld = find_box_unsigned(
                &rows,
                text,
                &[
                    &["2", "federal", "income", "tax", "withheld"],
                    &["box", "2"],
                    &["federal", "income", "tax", "withheld"],
                ],
            );
            (wages, withheld, "1a")
        }
        "1099-NEC" => {
            let nec = find_box_unsigned(
                &rows,
                text,
                &[
                    &["1", "nonemployee", "compensation"],
                    &["box", "1"],
                    &["nonemployee", "compensation"],
                ],
            );
            let withheld = find_box_unsigned(
                &rows,
                text,
                &[&["4", "federal", "income", "tax", "withheld"]],
            );
            (nec, withheld, "8")
        }
        "K-1" => {
            let k1 = find_box_signed(
                &rows,
                text,
                &[
                    &["ordinary", "business", "income"],
                    &["ordinary", "income", "k", "1"],
                    &["box", "1"],
                ],
            );
            (k1, None, "8")
        }
        "1098" => {
            let interest = find_box_unsigned(
                &rows,
                text,
                &[
                    &["1", "student", "loan", "interest"],
                    &["student", "loan", "interest"],
                    &["1", "mortgage", "interest"],
                    &["box", "1"],
                    &["mortgage", "interest"],
                ],
            );
            (interest, None, "12")
        }
        "Receipt" => {
            let receipt = find_box_unsigned(
                &rows,
                text,
                &[
                    &["total", "paid"],
                    &["amount", "paid"],
                    &["total"],
                    &["subtotal"],
                ],
            );
            (receipt, None, "8")
        }
        _ => (None, None, "—"),
    }
}

fn format_source_badge(form_label: &str, payer_name: &str) -> String {
    if form_label == "K-1" {
        format!("Schedule 1 · K-1 {payer_name}")
    } else if form_label == "1099-NEC" {
        format!("Schedule C · 1099-NEC {payer_name}")
    } else {
        format!("{form_label} · {payer_name}")
    }
}

struct LineAccumulator {
    wages: Decimal,
    wages_sources: Vec<String>,
    wages_files: Vec<String>,
    interest: Decimal,
    interest_sources: Vec<String>,
    interest_files: Vec<String>,
    dividends: Decimal,
    dividends_sources: Vec<String>,
    dividends_files: Vec<String>,
    qualified_dividends: Decimal,
    capital_gains: Decimal,
    capital_gains_sources: Vec<String>,
    capital_gains_files: Vec<String>,
    other_income: Decimal,
    other_sources: Vec<String>,
    other_files: Vec<String>,
    mortgage_interest: Decimal,
    receipts: Decimal,
    withholding: Decimal,
    withholding_files: Vec<String>,
    saw_home_office_signal: bool,
}

impl LineAccumulator {
    fn new() -> Self {
        Self {
            wages: Decimal::ZERO,
            wages_sources: Vec::new(),
            wages_files: Vec::new(),
            interest: Decimal::ZERO,
            interest_sources: Vec::new(),
            interest_files: Vec::new(),
            dividends: Decimal::ZERO,
            dividends_sources: Vec::new(),
            dividends_files: Vec::new(),
            qualified_dividends: Decimal::ZERO,
            capital_gains: Decimal::ZERO,
            capital_gains_sources: Vec::new(),
            capital_gains_files: Vec::new(),
            other_income: Decimal::ZERO,
            other_sources: Vec::new(),
            other_files: Vec::new(),
            mortgage_interest: Decimal::ZERO,
            receipts: Decimal::ZERO,
            withholding: Decimal::ZERO,
            withholding_files: Vec::new(),
            saw_home_office_signal: false,
        }
    }

    fn record_consolidated(&mut self, doc: &OrganizedDocument, raw_text: &str) {
        let boxes = extract_consolidated_boxes(raw_text);
        if let Some(interest) = boxes.interest {
            self.interest += interest;
            self.interest_sources
                .push(format!("1099-INT · {}", doc.payer_name));
            self.interest_files.push(doc.filename.clone());
        }
        if let Some(ord_div) = boxes.ordinary_dividends {
            self.dividends += ord_div;
            self.dividends_sources
                .push(format!("1099-DIV · {}", doc.payer_name));
            self.dividends_files.push(doc.filename.clone());
        }
        if let Some(qual_div) = boxes.qualified_dividends {
            self.qualified_dividends += qual_div;
        }
        if let Some(cap_gain) = boxes.capital_gains {
            self.capital_gains += cap_gain;
            self.capital_gains_sources
                .push(format!("1099-B · {}", doc.payer_name));
            self.capital_gains_files.push(doc.filename.clone());
        }
    }

    fn record(&mut self, doc: &OrganizedDocument, raw_text: &str) {
        let lower = format!("{}\n{raw_text}", doc.filename).to_ascii_lowercase();
        if lower.contains("home office")
            || lower.contains("internet")
            || lower.contains("fiber")
            || lower.contains("utility")
            || lower.contains("workspace")
            || doc.form_label == "1099-NEC"
            || doc.form_label == "K-1"
            || doc.form_label == "Receipt"
        {
            self.saw_home_office_signal = true;
        }
        if let Some(withheld) = doc.withholding_amount {
            self.withholding += withheld;
            self.withholding_files.push(doc.filename.clone());
        }
        if doc.form_label == "Consolidated 1099" {
            self.record_consolidated(doc, raw_text);
            return;
        }
        let Some(amount) = doc.extracted_amount else {
            return;
        };
        match doc.form_label.as_str() {
            "W-2" => {
                self.wages += amount;
                self.wages_sources.push(doc.source_badge.clone());
                self.wages_files.push(doc.filename.clone());
            }
            "1099-INT" => {
                self.interest += amount;
                self.interest_sources.push(doc.source_badge.clone());
                self.interest_files.push(doc.filename.clone());
            }
            "1099-DIV" => {
                self.dividends += amount;
                self.dividends_sources.push(doc.source_badge.clone());
                self.dividends_files.push(doc.filename.clone());
                if let Some(qual) = extract_consolidated_boxes(raw_text).qualified_dividends {
                    self.qualified_dividends += qual;
                }
            }
            "1099-B" => {
                self.capital_gains += amount;
                self.capital_gains_sources.push(doc.source_badge.clone());
                self.capital_gains_files.push(doc.filename.clone());
            }
            "K-1" | "1099-NEC" => {
                self.other_income += amount;
                self.other_sources.push(doc.source_badge.clone());
                self.other_files.push(doc.filename.clone());
            }
            "1098" => {
                self.mortgage_interest += amount;
            }
            "Receipt" => {
                self.receipts += amount;
            }
            _ => {}
        }
    }
}

fn join_badges(badges: &[String]) -> Option<String> {
    if badges.is_empty() {
        None
    } else if badges.len() == 1 {
        Some(badges[0].clone())
    } else {
        Some(format!("{} (+{} more)", badges[0], badges.len() - 1))
    }
}

fn push_income_lines(lines: &mut Vec<PreparedFormLine>, acc: &LineAccumulator) {
    if acc.wages > Decimal::ZERO {
        lines.push(PreparedFormLine {
            id: String::from("1040-1a"),
            line_code: String::from("1a"),
            label: String::from("Wages"),
            section: String::from("Income"),
            kind: String::from("source"),
            amount: acc.wages,
            source_badge: join_badges(&acc.wages_sources),
            source_files: acc.wages_files.clone(),
            irs_authority: String::from("IRC §61(a)(1) · Form W-2 Box 1"),
            excerpt: format!(
                "Extracted locally from {} W-2 file(s).",
                acc.wages_files.len()
            ),
        });
    }
    if acc.interest > Decimal::ZERO {
        lines.push(PreparedFormLine {
            id: String::from("1040-2b"),
            line_code: String::from("2b"),
            label: String::from("Taxable interest"),
            section: String::from("Income"),
            kind: String::from("source"),
            amount: acc.interest,
            source_badge: join_badges(&acc.interest_sources),
            source_files: acc.interest_files.clone(),
            irs_authority: String::from("IRC §61(a)(4) · Form 1099-INT Box 1"),
            excerpt: format!(
                "Extracted locally from {} 1099-INT source(s).",
                acc.interest_files.len()
            ),
        });
    }
    if acc.dividends > Decimal::ZERO {
        lines.push(PreparedFormLine {
            id: String::from("1040-3b"),
            line_code: String::from("3b"),
            label: String::from("Ordinary dividends"),
            section: String::from("Income"),
            kind: String::from("source"),
            amount: acc.dividends,
            source_badge: join_badges(&acc.dividends_sources),
            source_files: acc.dividends_files.clone(),
            irs_authority: String::from("IRC §61(a)(7) · Form 1099-DIV Box 1a"),
            excerpt: format!(
                "Extracted locally from {} 1099-DIV source(s).",
                acc.dividends_files.len()
            ),
        });
    }
    if !acc.capital_gains.is_zero() {
        lines.push(PreparedFormLine {
            id: String::from("1040-7"),
            line_code: String::from("7"),
            label: String::from("Capital gain or (loss)"),
            section: String::from("Income"),
            kind: String::from("source"),
            amount: acc.capital_gains,
            source_badge: join_badges(&acc.capital_gains_sources),
            source_files: acc.capital_gains_files.clone(),
            irs_authority: String::from("IRC §1222 · Schedule D · Form 1099-B"),
            excerpt: format!(
                "Extracted locally from {} 1099-B / Consolidated brokerage source(s).",
                acc.capital_gains_files.len()
            ),
        });
    }
    if !acc.other_income.is_zero() {
        lines.push(PreparedFormLine {
            id: String::from("1040-8"),
            line_code: String::from("8"),
            label: String::from("Other income"),
            section: String::from("Income"),
            kind: String::from("source"),
            amount: acc.other_income,
            source_badge: join_badges(&acc.other_sources),
            source_files: acc.other_files.clone(),
            irs_authority: String::from("Form 1040 Line 8 · Schedule 1 / K-1 / Schedule C"),
            excerpt: format!(
                "Aggregated locally from {} K-1 / 1099-NEC source(s).",
                acc.other_files.len()
            ),
        });
    }
}

fn build_prepared_lines(
    acc: &LineAccumulator,
    config: &FirstPassConfig,
    total_income: Decimal,
    taxable_income: Decimal,
) -> Vec<PreparedFormLine> {
    let mut lines = Vec::new();
    push_income_lines(&mut lines, acc);
    lines.push(PreparedFormLine {
        id: String::from("1040-9"),
        line_code: String::from("9"),
        label: String::from("Total income"),
        section: String::from("Income"),
        kind: String::from("calculated"),
        amount: total_income,
        source_badge: Some(String::from("Sum of verified income lines")),
        source_files: Vec::new(),
        irs_authority: String::from("Form 1040 Line 9"),
        excerpt: String::from("Calculated directly from sourced lines 1a + 2b + 3b + 8."),
    });
    lines.push(PreparedFormLine {
        id: String::from("1040-12"),
        line_code: String::from("12"),
        label: String::from("Standard deduction"),
        section: String::from("Deductions"),
        kind: String::from("source"),
        amount: config.standard_deduction,
        source_badge: Some(format!("{} Federal Rule Pack", config.tax_year)),
        source_files: Vec::new(),
        irs_authority: String::from("IRC §63(c)"),
        excerpt: String::from("Applied automatically from your filing status and tax year."),
    });
    lines.push(PreparedFormLine {
        id: String::from("1040-15"),
        line_code: String::from("15"),
        label: String::from("Taxable income"),
        section: String::from("Taxable Income"),
        kind: String::from("calculated"),
        amount: taxable_income,
        source_badge: Some(String::from("Line 9 minus Line 12")),
        source_files: Vec::new(),
        irs_authority: String::from("Form 1040 Line 15"),
        excerpt: String::from("Floored at $0.00 when deductions exceed total income."),
    });
    if acc.withholding > Decimal::ZERO {
        lines.push(PreparedFormLine {
            id: String::from("1040-25a"),
            line_code: String::from("25a"),
            label: String::from("Federal income tax withheld from Form(s) W-2"),
            section: String::from("Payments"),
            kind: String::from("source"),
            amount: acc.withholding,
            source_badge: join_badges(&acc.wages_sources),
            source_files: acc.withholding_files.clone(),
            irs_authority: String::from("Form W-2 Box 2 · Form 1040 Line 25a"),
            excerpt: String::from("Federal withholding credited directly toward your tax bill."),
        });
    }
    lines
}

fn build_judgment_calls(
    acc: &LineAccumulator,
    config: &FirstPassConfig,
    needs_review_files: &[String],
) -> Vec<JudgmentCallFlag> {
    let mut calls = Vec::new();
    calls.push(JudgmentCallFlag {
        id: String::from("call-dependent-eligibility"),
        title: String::from("Your call: dependent eligibility"),
        reason: if config.has_dependents_in_profile {
            String::from(
                "Confirm each dependent's residency (>6 months), SSN validity, and support test before claiming CTC / ODC.",
            )
        } else {
            String::from(
                "Confirm whether any qualifying child or relative can be claimed on this return before locking credits.",
            )
        },
        irs_authority: String::from("IRC §152 · IRC §24"),
        attached_line_id: String::from("1040-15"),
        options: vec![
            String::from("Confirm profile dependents"),
            String::from("No dependents this year"),
            String::from("Flag for CPA review"),
        ],
    });

    if acc.saw_home_office_signal {
        calls.push(JudgmentCallFlag {
            id: String::from("call-home-office"),
            title: String::from("Your call: home office deduction"),
            reason: String::from(
                "Self-employment / pass-through income or workspace receipts detected. Confirm exclusive-use space before claiming Simplified ($5/sq ft) or Form 8829.",
            ),
            irs_authority: String::from("IRC §280A(c) · Form 8829"),
            attached_line_id: String::from("1040-8"),
            options: vec![
                String::from("Use simplified method ($5/sq ft)"),
                String::from("Skip home office deduction"),
                String::from("Defer to CPA"),
            ],
        });
    }

    if acc.mortgage_interest > Decimal::ZERO {
        let comparison = if acc.mortgage_interest >= config.standard_deduction {
            format!(
                "Form 1098 mortgage interest (${}) meets or exceeds your standard deduction (${}). Itemizing on Schedule A likely saves tax.",
                acc.mortgage_interest, config.standard_deduction
            )
        } else {
            format!(
                "Form 1098 mortgage interest (${}) is below your standard deduction (${}). Check SALT and charity totals before deciding whether to itemize.",
                acc.mortgage_interest, config.standard_deduction
            )
        };
        calls.push(JudgmentCallFlag {
            id: String::from("call-standard-vs-itemized"),
            title: String::from("Your call: standard vs. itemized deduction"),
            reason: comparison,
            irs_authority: String::from("IRC §63 · Schedule A · Form 1098"),
            attached_line_id: String::from("1040-12"),
            options: vec![
                String::from("Keep standard deduction"),
                String::from("Switch to itemized (Schedule A)"),
                String::from("Flag for CPA review"),
            ],
        });
    }

    if !needs_review_files.is_empty() {
        calls.push(JudgmentCallFlag {
            id: String::from("call-manual-doc-review"),
            title: format!(
                "Your call: review {} unreadable or unclassified file(s)",
                needs_review_files.len()
            ),
            reason: format!(
                "Levi never guesses missing box figures: verify {} manually or run local OCR.",
                needs_review_files.join(", ")
            ),
            irs_authority: String::from("IRC §6001 Substantiation"),
            attached_line_id: String::from("1040-9"),
            options: vec![
                String::from("Reviewed & entered manually"),
                String::from("Exclude from this year"),
            ],
        });
    }
    calls
}

/// Organizes a messy batch of tax documents, extracts verified dollar boxes,
/// and assembles a first-pass Form 1040 with inline `"Your call"` flags.
#[must_use]
pub fn organize_and_prepare_first_pass(
    documents: &[DroppedDocumentInput],
    config: &FirstPassConfig,
) -> FirstPassSummary {
    let mut seen_hashes = BTreeSet::new();
    let mut organized_documents = Vec::with_capacity(documents.len());
    let mut needs_review_files = Vec::new();
    let mut duplicates_skipped = 0usize;
    let mut acc = LineAccumulator::new();

    for input in documents {
        let digest = audit_trail::sha256_hex(input.text.as_bytes());
        let is_duplicate = !seen_hashes.insert(digest.clone());
        let (kind, _confidence) = classify_document_text(&input.filename, &input.text);
        let form_label = resolve_specific_form_label(kind, &input.filename, &input.text);
        let detected_tax_year = detect_document_tax_year(&input.filename, &input.text);
        let resolved_year = detected_tax_year.unwrap_or(config.tax_year);
        let target_folder = format!("{resolved_year}/02_source_docs/{}", kind.target_subdir());
        let payer_name = extract_payer_name(&input.filename, &input.text);
        let (extracted_amount, withholding_amount, target_line_code) =
            extract_document_amounts(&form_label, &input.text);
        let expects_box = matches!(
            form_label.as_str(),
            "W-2"
                | "Consolidated 1099"
                | "1099-INT"
                | "1099-DIV"
                | "1099-B"
                | "1099-NEC"
                | "K-1"
                | "1098"
                | "Receipt"
        );
        let needs_manual_entry = input.text.trim().is_empty()
            || kind == DocumentKind::Unknown
            || (expects_box && extracted_amount.is_none());
        let source_badge = format_source_badge(&form_label, &payer_name);

        let organized = OrganizedDocument {
            filename: input.filename.clone(),
            sha256: digest,
            kind,
            form_label,
            detected_tax_year,
            target_folder,
            payer_name,
            extracted_amount,
            withholding_amount,
            target_line_code: target_line_code.to_string(),
            source_badge,
            is_duplicate,
            needs_manual_entry,
        };

        if is_duplicate {
            duplicates_skipped += 1;
        } else {
            acc.record(&organized, &input.text);
            if needs_manual_entry {
                needs_review_files.push(organized.filename.clone());
            }
        }
        organized_documents.push(organized);
    }

    let capped_capital_gains = acc.capital_gains.max(Decimal::from(-3_000));
    let total_income =
        (acc.wages + acc.interest + acc.dividends + capped_capital_gains + acc.other_income)
            .round_dp(2);
    let taxable_income = (total_income - config.standard_deduction)
        .max(Decimal::ZERO)
        .round_dp(2);
    let prepared_lines = build_prepared_lines(&acc, config, total_income, taxable_income);
    let judgment_calls = build_judgment_calls(&acc, config, &needs_review_files);

    FirstPassSummary {
        tax_year: config.tax_year,
        files_received: documents.len(),
        unique_files: documents.len().saturating_sub(duplicates_skipped),
        duplicates_skipped,
        needs_review_count: needs_review_files.len(),
        organized_documents,
        prepared_lines,
        judgment_calls,
        wages_total: acc.wages,
        interest_total: acc.interest,
        dividends_total: acc.dividends,
        qualified_dividends_total: acc.qualified_dividends,
        capital_gains_total: acc.capital_gains,
        other_income_total: acc.other_income,
        mortgage_interest_total: acc.mortgage_interest,
        receipts_total: acc.receipts,
        withholding_total: acc.withholding,
        total_income,
        taxable_income,
    }
}

fn summarize_xlsx_for_first_pass(path: &Path, filename: &str) -> String {
    match crate::xlsx_ingest::parse_xlsx_workbook(path) {
        Ok(txns) => {
            let mut inflows = Decimal::ZERO;
            let mut outflows = Decimal::ZERO;
            for tx in &txns {
                if tx.amount.is_sign_positive() {
                    inflows += tx.amount;
                } else {
                    outflows += tx.amount.abs();
                }
            }
            format!(
                "Bookkeeping Workbook: {filename}\nTransactions: {}\nTotal Inflows: ${:.2}\nTotal Outflows: ${:.2}",
                txns.len(),
                inflows.round_dp(2),
                outflows.round_dp(2),
            )
        }
        Err(_) => format!("Bookkeeping Workbook: {filename}"),
    }
}

fn read_text_for_path(path: &Path) -> Result<(String, Vec<u8>)> {
    let bytes = fs::read(path).map_err(|source| LeviError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let filename = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("uploaded_file");
    let is_excel = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xlsx") || ext.eq_ignore_ascii_case("xls"));
    let sniffed = crate::file_sniff::sniff_file_format(filename, &bytes);
    let text = if is_excel {
        summarize_xlsx_for_first_pass(path, filename)
    } else if sniffed == crate::file_sniff::SniffedFormat::Pdf {
        let acroform_text = acroform_fields_to_text(&extract_pdf_acroform_fields(&bytes));
        let page_text = extract_pdf_pages(path).map_or_default(|pages| {
            pages
                .into_iter()
                .map(|page| page.text)
                .collect::<Vec<String>>()
                .join("\n")
        });
        if acroform_text.is_empty() {
            page_text
        } else if page_text.is_empty() {
            acroform_text
        } else {
            format!("{acroform_text}\n{page_text}")
        }
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok((text, bytes))
}

/// Scans dropped local file paths, copies unique originals read-only into
/// organized vault folders, persists `03_working/first_pass_return.json`, and
/// returns the prepared first-pass return.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if any source file cannot be read or vault output
/// cannot be written.
pub fn prepare_first_pass_from_paths(
    layout: &WorkspaceLayout,
    source_paths: &[PathBuf],
    config: &FirstPassConfig,
) -> Result<FirstPassSummary> {
    let mut inputs = Vec::with_capacity(source_paths.len());
    let mut raw_payloads = Vec::with_capacity(source_paths.len());
    for source_path in source_paths {
        let filename = source_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("uploaded_file")
            .to_string();
        let (text, bytes) = read_text_for_path(source_path)?;
        inputs.push(DroppedDocumentInput { filename, text });
        raw_payloads.push((source_path.clone(), bytes));
    }

    let summary = organize_and_prepare_first_pass(&inputs, config);

    for (organized, (_src_path, bytes)) in
        summary.organized_documents.iter().zip(raw_payloads.iter())
    {
        if organized.is_duplicate {
            continue;
        }
        let target_dir = layout.root.join(&organized.target_folder);
        fs::create_dir_all(&target_dir).map_err(|source| LeviError::Io {
            path: target_dir.clone(),
            source,
        })?;
        let dest_path = target_dir.join(&organized.filename);
        if !dest_path.exists() {
            fs::write(&dest_path, bytes).map_err(|source| LeviError::Io {
                path: dest_path,
                source,
            })?;
        }
    }

    let working_dir = layout.year_dir(config.tax_year)?.join("03_working");
    fs::create_dir_all(&working_dir).map_err(|source| LeviError::Io {
        path: working_dir.clone(),
        source,
    })?;
    let snapshot_path = working_dir.join("first_pass_return.json");
    let serialized = serde_json::to_string_pretty(&summary)
        .map_err(|err| LeviError::Pdf(format!("failed to serialize first pass: {err}")))?;
    fs::write(&snapshot_path, serialized).map_err(|source| LeviError::Io {
        path: snapshot_path,
        source,
    })?;

    Ok(summary)
}

/// Loads a previously persisted `03_working/first_pass_return.json` for `tax_year`, if present.
///
/// # Errors
///
/// Returns [`LeviError::Io`] or [`LeviError::Pdf`] if the persisted file cannot be read or parsed.
pub fn load_saved_first_pass(
    layout: &WorkspaceLayout,
    tax_year: i32,
) -> Result<Option<FirstPassSummary>> {
    let snapshot_path = layout
        .year_dir(tax_year)?
        .join("03_working")
        .join("first_pass_return.json");
    if !snapshot_path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&snapshot_path).map_err(|source| LeviError::Io {
        path: snapshot_path,
        source,
    })?;
    let parsed: FirstPassSummary = serde_json::from_str(&raw)
        .map_err(|err| LeviError::Pdf(format!("failed to parse saved first pass: {err}")))?;
    Ok(Some(parsed))
}
