//! Deterministic parser for IRS Tax Return and Account Transcripts (2018–2024+).
//!
//! Converts extracted transcript text into structured summaries and
//! [`YearSnapshot`] values for [`crate::prior_year_diff::compare_years`].

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::ingest::parse_decimal_amount;
use crate::prior_year_diff::YearSnapshot;

/// Single IRS account transcript transaction line (e.g. `TC 150`, `TC 806`, `TC 846`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptCodeEntry {
    /// IRS 3-digit transaction code (e.g. `"150"`).
    pub code: String,
    /// Brief description from the transcript row.
    pub description: String,
    /// Exact monetary amount on the line.
    pub amount: Decimal,
}

/// Structured summary extracted deterministically from an IRS transcript text layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IrsTranscriptSummary {
    /// Tax period year extracted from the transcript header.
    pub tax_year: i32,
    /// Filing status if present on a Return Transcript.
    pub filing_status: Option<String>,
    /// Adjusted Gross Income (`AGI`) if present.
    pub adjusted_gross_income: Option<Decimal>,
    /// Taxable income if present.
    pub taxable_income: Option<Decimal>,
    /// Total tax liability if present.
    pub total_tax: Option<Decimal>,
    /// Total federal withholding / payments if present.
    pub withholding_and_payments: Option<Decimal>,
    /// Account transcript transaction codes (`150`, `806`, `846`, etc.).
    pub transaction_codes: Vec<TranscriptCodeEntry>,
}

impl IrsTranscriptSummary {
    /// Converts the parsed transcript into a [`YearSnapshot`] for prior-year drift checks.
    #[must_use]
    pub fn to_year_snapshot(&self) -> YearSnapshot {
        let mut category_totals = BTreeMap::new();
        if let Some(agi) = self.adjusted_gross_income {
            category_totals.insert("adjusted_gross_income".to_owned(), agi);
        }
        if let Some(taxable) = self.taxable_income {
            category_totals.insert("taxable_income".to_owned(), taxable);
        }
        if let Some(total_tax) = self.total_tax {
            category_totals.insert("total_tax".to_owned(), total_tax);
        }
        let mut income_forms = std::collections::BTreeSet::new();
        if self
            .transaction_codes
            .iter()
            .any(|entry| entry.code == "806")
        {
            income_forms.insert("IRS_TC806_WITHHOLDING".to_owned());
        }
        YearSnapshot {
            tax_year: self.tax_year,
            mailing_address: None,
            domicile_state: None,
            residence_state: None,
            routing_last4: None,
            account_last4: None,
            income_forms,
            category_totals,
            merchant_totals: BTreeMap::new(),
            schedule_l_ending: None,
            schedule_l_beginning: None,
            carryforwards_in: BTreeMap::new(),
            carryforwards_out: BTreeMap::new(),
        }
    }
}

fn detect_transcript_year(raw_text: &str) -> Result<i32> {
    for line in raw_text.lines() {
        let lower = line.to_ascii_lowercase();
        if (lower.contains("tax period") || lower.contains("return transcript"))
            && let Some(year) = crate::doc_lexer::extract_years_in_range(line, 2000, 2099)
                .into_iter()
                .next()
        {
            return Ok(year);
        }
    }
    crate::doc_lexer::extract_years_in_range(raw_text, 2018, 2029)
        .into_iter()
        .next()
        .ok_or_else(|| LeviError::Pdf("IRS transcript missing tax year".into()))
}

fn parse_tc_row(line: &str) -> Option<TranscriptCodeEntry> {
    let trimmed = line.trim();
    let (code, rest) = trimmed.split_once(char::is_whitespace)?;
    if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let rest_trimmed = rest.trim();
    let (desc, amt_str) = rest_trimmed.rsplit_once(char::is_whitespace)?;
    if !amt_str.contains('.') {
        return None;
    }
    let amount = parse_decimal_amount(amt_str, "transcript.tc").ok()?;
    let description = desc.trim();
    if description.is_empty() {
        return None;
    }
    Some(TranscriptCodeEntry {
        code: code.to_owned(),
        description: description.to_owned(),
        amount,
    })
}

/// Parses raw text from an IRS Tax Return Transcript or Account Transcript without regex.
///
/// # Errors
///
/// Returns [`LeviError::Pdf`] if the tax year cannot be identified or an extracted
/// amount cannot be parsed as an exact decimal.
pub fn parse_irs_transcript_text(raw_text: &str) -> Result<IrsTranscriptSummary> {
    let tax_year = detect_transcript_year(raw_text)?;
    let rows = crate::doc_lexer::parse_key_value_rows(raw_text);

    let mut filing_status: Option<String> = None;
    let mut adjusted_gross_income: Option<Decimal> = None;
    let mut taxable_income: Option<Decimal> = None;
    let mut total_tax: Option<Decimal> = None;
    let mut withholding_and_payments: Option<Decimal> = None;

    for row in &rows {
        let tokens = &row.label_tokens;
        if filing_status.is_none()
            && crate::doc_lexer::contains_phrase(tokens, &["filing", "status"])
            && !row.value_text.is_empty()
        {
            filing_status = Some(row.value_text.clone());
        } else if adjusted_gross_income.is_none()
            && crate::doc_lexer::contains_phrase(tokens, &["adjusted", "gross", "income"])
        {
            adjusted_gross_income = row.signed_amount;
        } else if taxable_income.is_none() && *tokens == ["taxable", "income"] {
            taxable_income = row.signed_amount;
        } else if total_tax.is_none() && *tokens == ["total", "tax"] {
            total_tax = row.signed_amount;
        } else if withholding_and_payments.is_none()
            && (crate::doc_lexer::contains_phrase(tokens, &["total", "payments"])
                || crate::doc_lexer::contains_phrase(tokens, &["income", "tax", "withheld"]))
        {
            withholding_and_payments = row.signed_amount;
        }
    }

    let transaction_codes = raw_text.lines().filter_map(parse_tc_row).collect();

    Ok(IrsTranscriptSummary {
        tax_year,
        filing_status,
        adjusted_gross_income,
        taxable_income,
        total_tax,
        withholding_and_payments,
        transaction_codes,
    })
}
