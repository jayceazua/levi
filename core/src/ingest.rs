//! CSV and OFX/QFX statement ingestion, deduplication, and reconciliation.

use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;

use csv::StringRecord;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::models::{ReconciliationResult, Transaction};
use crate::reconcile;

/// Column indices for parsing a bank or card CSV statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsvColumnMap {
    /// Zero-based index of the posting-date column.
    pub date_col: usize,
    /// Zero-based index of the description/merchant column.
    pub description_col: usize,
    /// Zero-based index of a signed single amount column, if present.
    pub amount_col: Option<usize>,
    /// Zero-based index of a debit/withdrawal column (paired with `credit_col`).
    pub debit_col: Option<usize>,
    /// Zero-based index of a credit/deposit column (paired with `debit_col`).
    pub credit_col: Option<usize>,
    /// Optional zero-based index of a 4-digit MCC column.
    pub mcc_col: Option<usize>,
}

/// Output of deduplicating transactions across overlapping statement exports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DedupeReport {
    /// Unique transactions preserving original order.
    pub unique: Vec<Transaction>,
    /// Count of duplicate rows removed from overlapping source files.
    pub duplicates_removed: usize,
}

/// End-to-end result of ingesting, deduplicating, and reconciling statements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngestReport {
    /// Deduplicated transactions with source file/line provenance.
    pub transactions: Vec<Transaction>,
    /// Number of overlapping duplicate rows dropped before reconciliation.
    pub duplicates_removed: usize,
    /// Exact `$0.00`-tolerance balance reconciliation outcome.
    pub reconciliation: ReconciliationResult,
}

/// Result of parsing an OFX/QFX statement body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfxStatement {
    /// Parsed transactions in statement order.
    pub transactions: Vec<Transaction>,
    /// Reported closing ledger balance (`<LEDGERBAL><BALAMT>`), if present.
    pub ledger_balance: Option<Decimal>,
}

/// Auto-detects CSV column indices from a header row.
///
/// Supports both single signed `Amount` columns and dual `Debit` / `Credit`
/// columns.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if required date, description, or amount
/// columns cannot be identified.
pub fn detect_csv_columns(headers: &StringRecord) -> Result<CsvColumnMap> {
    let normalized: Vec<String> = headers
        .iter()
        .map(|header| header.trim().to_ascii_lowercase())
        .collect();

    let find = |candidates: &[&str]| -> Option<usize> {
        normalized.iter().position(|header| {
            candidates
                .iter()
                .any(|candidate| header.contains(candidate))
        })
    };

    let date_col =
        find(&["date"]).ok_or_else(|| LeviError::Ingest("CSV missing date column".into()))?;
    let description_col = find(&["description", "merchant", "transaction", "memo", "payee"])
        .ok_or_else(|| LeviError::Ingest("CSV missing description/merchant column".into()))?;
    let amount_col = find(&["amount", "amt"]);
    let debit_col = find(&["debit", "withdrawal", "outflow"]);
    let credit_col = find(&["credit", "deposit", "inflow"]);
    let mcc_col = find(&["mcc", "category code"]);

    if amount_col.is_none() && (debit_col.is_none() || credit_col.is_none()) {
        return Err(LeviError::Ingest(
            "CSV requires either an Amount column or both Debit and Credit columns".into(),
        ));
    }

    Ok(CsvColumnMap {
        date_col,
        description_col,
        amount_col,
        debit_col,
        credit_col,
        mcc_col,
    })
}

/// Optional column hints for pre-categorized CSV workbooks that carry both
/// gross statement amounts and deductible-adjusted tax amounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CategorizedColumnHints {
    /// Optional zero-based index of a deductible-adjusted amount column (e.g. `deductible_amount`).
    pub deductible_amount_col: Option<usize>,
    /// Optional zero-based index of a Schedule C line label column (e.g. `schedule_c_line`).
    pub schedule_c_line_col: Option<usize>,
    /// Optional zero-based index of a verification status column (e.g. `verification_status`).
    pub verification_status_col: Option<usize>,
}

/// Transaction enriched with optional pre-categorized tax workbook metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategorizedTransaction {
    /// Underlying bank-reconciliation transaction (uses gross `orig_amount` / `amount`).
    pub transaction: Transaction,
    /// Optional deductible-adjusted amount when present in categorized exports.
    pub deductible_amount: Option<Decimal>,
    /// Optional Schedule C line label when present in categorized exports.
    pub schedule_c_line: Option<String>,
    /// Optional verification status label when present in categorized exports.
    pub verification_status: Option<String>,
}

/// Strategy controlling how deduplication handles repeated entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DedupeStrategy {
    /// Preserves legitimate same-day identical charges within one `source_file`
    /// while dropping overlaps repeated across different files.
    #[default]
    AcrossDistinctFiles,
    /// Collapses exact `(date, description, amount)` duplicates even when the
    /// same filename is supplied multiple times.
    CollapseDuplicateInputPaths,
}

/// Detects optional categorized-workbook columns without disrupting bank reconciliation.
#[must_use]
pub fn detect_categorized_hints(headers: &StringRecord) -> CategorizedColumnHints {
    let normalized: Vec<String> = headers
        .iter()
        .map(|header| header.trim().to_ascii_lowercase())
        .collect();
    let find_matching = |candidates: &[&str]| -> Option<usize> {
        normalized.iter().position(|header| {
            candidates
                .iter()
                .any(|candidate| header.contains(candidate))
        })
    };
    CategorizedColumnHints {
        deductible_amount_col: find_matching(&[
            "deductible_amount",
            "deductible_amt",
            "tier a amt",
        ]),
        schedule_c_line_col: find_matching(&["schedule_c_line", "sch_c_line", "tier a line"]),
        verification_status_col: find_matching(&["verification_status", "verification status"]),
    }
}

/// Parses a monetary string into an exact [`Decimal`], rejecting floats.
///
/// Handles `$`, commas, whitespace, and accounting parentheses `(42.50)`.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if `raw` cannot be parsed as a finite decimal.
pub fn parse_decimal_amount(raw: &str, context: &str) -> Result<Decimal> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(LeviError::Ingest(format!("{context}: empty amount")));
    }

    let (negative, inner) = match trimmed
        .strip_prefix('(')
        .and_then(|inner_text| inner_text.strip_suffix(')'))
    {
        Some(wrapped) => (true, wrapped),
        None => (false, trimmed),
    };

    let cleaned: String = inner
        .chars()
        .filter(|character| !matches!(character, '$' | ',' | ' '))
        .collect();
    let parsed = Decimal::from_str(&cleaned).map_err(|error| {
        LeviError::Ingest(format!("{context}: invalid amount '{raw}': {error}"))
    })?;

    Ok(if negative { -parsed.abs() } else { parsed })
}

/// Normalizes common bank date strings to ISO-8601 `YYYY-MM-DD`.
///
/// Supports `YYYY-MM-DD`, `YYYYMMDD[...]` (OFX), `MM/DD/YYYY`, and `MM/DD/YY`.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if `raw` does not match a supported format.
pub fn normalize_date(raw: &str, context: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_ascii()
        && trimmed.len() == 10
        && trimmed.as_bytes().get(4) == Some(&b'-')
        && trimmed.as_bytes().get(7) == Some(&b'-')
    {
        return validate_ymd(
            &trimmed[0..4],
            &trimmed[5..7],
            &trimmed[8..10],
            raw,
            context,
        );
    }

    if trimmed.len() >= 8 && trimmed.bytes().take(8).all(|byte| byte.is_ascii_digit()) {
        let year = &trimmed[0..4];
        let month = &trimmed[4..6];
        let day = &trimmed[6..8];
        return validate_ymd(year, month, day, raw, context);
    }

    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() == 3 {
        let month = parts[0];
        let day = parts[1];
        let year = if parts[2].len() == 2 {
            format!("20{}", parts[2])
        } else {
            parts[2].to_owned()
        };
        return validate_ymd(&year, month, day, raw, context);
    }

    Err(LeviError::Ingest(format!(
        "{context}: unsupported date format '{raw}'"
    )))
}

fn validate_ymd(year: &str, month: &str, day: &str, raw: &str, context: &str) -> Result<String> {
    let year_num: u32 = year
        .parse()
        .map_err(|_| LeviError::Ingest(format!("{context}: bad year in '{raw}'")))?;
    let month_num: u32 = month
        .parse()
        .map_err(|_| LeviError::Ingest(format!("{context}: bad month in '{raw}'")))?;
    let day_num: u32 = day
        .parse()
        .map_err(|_| LeviError::Ingest(format!("{context}: bad day in '{raw}'")))?;
    if !(1900..=2100).contains(&year_num)
        || i32::try_from(year_num)
            .ok()
            .and_then(|year_i32| chrono::NaiveDate::from_ymd_opt(year_i32, month_num, day_num))
            .is_none()
    {
        return Err(LeviError::Ingest(format!(
            "{context}: out-of-range date '{raw}'"
        )));
    }
    Ok(format!("{year_num:04}-{month_num:02}-{day_num:02}"))
}

fn parse_record_amount(
    record: &StringRecord,
    column_map: CsvColumnMap,
    context: &str,
) -> Result<Decimal> {
    if let Some(amount_column) = column_map.amount_col {
        let raw_amount = record
            .get(amount_column)
            .ok_or_else(|| LeviError::Ingest(format!("{context}: missing amount column")))?;
        return parse_decimal_amount(raw_amount, context);
    }

    let debit_raw = column_map
        .debit_col
        .and_then(|column_index| record.get(column_index))
        .unwrap_or("")
        .trim();
    let credit_raw = column_map
        .credit_col
        .and_then(|column_index| record.get(column_index))
        .unwrap_or("")
        .trim();

    match (debit_raw.is_empty(), credit_raw.is_empty()) {
        (false, true) => Ok(-parse_decimal_amount(debit_raw, context)?.abs()),
        (true, false) => Ok(parse_decimal_amount(credit_raw, context)?.abs()),
        (false, false) => {
            let debit = parse_decimal_amount(debit_raw, context)?.abs();
            let credit = parse_decimal_amount(credit_raw, context)?.abs();
            Ok(credit - debit)
        }
        (true, true) => Err(LeviError::Ingest(format!(
            "{context}: both debit and credit columns are empty"
        ))),
    }
}

/// Parses a CSV bank/card statement from UTF-8 text into typed transactions.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if headers are missing, columns cannot be
/// detected, or any row contains malformed date/amount fields.
pub fn parse_csv_str(
    content: &str,
    source_file: &str,
    column_map: Option<CsvColumnMap>,
) -> Result<Vec<Transaction>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(false)
        .from_reader(content.as_bytes());

    let headers = reader
        .headers()
        .map_err(|error| LeviError::Ingest(format!("{source_file}: header error: {error}")))?
        .clone();
    let column_map = match column_map {
        Some(explicit) => explicit,
        None => detect_csv_columns(&headers)?,
    };

    let mut transactions = Vec::new();
    for (row_index, row) in reader.records().enumerate() {
        let line_number = u32::try_from(row_index + 2).unwrap_or(u32::MAX);
        let row_location = format!("{source_file}:{line_number}");
        let record = row.map_err(|error| {
            LeviError::Ingest(format!("{row_location}: CSV row error: {error}"))
        })?;

        let raw_date = record
            .get(column_map.date_col)
            .ok_or_else(|| LeviError::Ingest(format!("{row_location}: missing date value")))?;
        let raw_description = record.get(column_map.description_col).ok_or_else(|| {
            LeviError::Ingest(format!("{row_location}: missing description value"))
        })?;
        let posted_date = normalize_date(raw_date, &row_location)?;
        let amount = parse_record_amount(&record, column_map, &row_location)?;
        let mcc = column_map
            .mcc_col
            .and_then(|column_index| record.get(column_index))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);

        transactions.push(Transaction {
            posted_date,
            raw_description: raw_description.trim().to_owned(),
            amount,
            source_file: source_file.to_owned(),
            source_page: None,
            source_line: Some(line_number),
            mcc,
        });
    }
    Ok(transactions)
}

/// Parses a CSV bank/card statement from disk.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the file cannot be read or
/// [`LeviError::Ingest`] if CSV parsing fails.
pub fn parse_csv_file(path: &Path, column_map: Option<CsvColumnMap>) -> Result<Vec<Transaction>> {
    let content = crate::validation::read_text(path)?;
    let source_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("statement.csv");
    parse_csv_str(&content, source_name, column_map)
}

fn extract_tag_value(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let upper = block.to_ascii_uppercase();
    let start = upper.find(&open)? + open.len();
    let rest = &block[start..];
    let end = rest.find(['<', '\n', '\r']).unwrap_or(rest.len());
    let value = rest[..end].trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Parses OFX/QFX SGML or XML `<STMTTRN>` blocks into typed transactions.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if a transaction block is missing required
/// `<DTPOSTED>` or `<TRNAMT>` tags or contains malformed values.
pub fn parse_ofx_str(content: &str, source_file: &str) -> Result<OfxStatement> {
    let upper = content.to_ascii_uppercase();
    let mut transactions = Vec::new();
    let mut search_from = 0usize;
    let mut entry_index = 0usize;

    while let Some(relative_start) = upper[search_from..].find("<STMTTRN>") {
        let start = search_from + relative_start + "<STMTTRN>".len();
        let relative_end = upper[start..].find("</STMTTRN>").or_else(|| {
            upper[start..]
                .find("<STMTTRN>")
                .or_else(|| upper[start..].find("</BANKTRANLIST>"))
        });
        let end = relative_end.map_or(content.len(), |offset| start + offset);
        let block = &content[start..end];
        entry_index += 1;
        let entry_location = format!("{source_file}:STMTTRN#{entry_index}");

        let date_raw = extract_tag_value(block, "DTPOSTED")
            .ok_or_else(|| LeviError::Ingest(format!("{entry_location}: missing DTPOSTED")))?;
        let amount_raw = extract_tag_value(block, "TRNAMT")
            .ok_or_else(|| LeviError::Ingest(format!("{entry_location}: missing TRNAMT")))?;
        let description = extract_tag_value(block, "NAME")
            .or_else(|| extract_tag_value(block, "MEMO"))
            .unwrap_or_default();

        transactions.push(Transaction {
            posted_date: normalize_date(&date_raw, &entry_location)?,
            raw_description: description,
            amount: parse_decimal_amount(&amount_raw, &entry_location)?,
            source_file: source_file.to_owned(),
            source_page: None,
            source_line: u32::try_from(entry_index).ok(),
            mcc: None,
        });
        search_from = end;
    }

    let ledger_balance = upper.find("<LEDGERBAL>").and_then(|section_offset| {
        let slice = &content[section_offset..];
        let raw_balance = extract_tag_value(slice, "BALAMT")?;
        parse_decimal_amount(&raw_balance, &format!("{source_file}:LEDGERBAL")).ok()
    });

    Ok(OfxStatement {
        transactions,
        ledger_balance,
    })
}

/// Parses an OFX/QFX statement file from disk.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the file cannot be read or
/// [`LeviError::Ingest`] if OFX parsing fails.
pub fn parse_ofx_file(path: &Path) -> Result<OfxStatement> {
    let content = crate::validation::read_text(path)?;
    let source_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("statement.ofx");
    parse_ofx_str(&content, source_name)
}

/// Parses a single CSV, OFX, or QFX statement from UTF-8 text by filename extension.
///
/// Returns parsed transactions along with an optional OFX reported ledger balance.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if the extension is unsupported or parsing fails.
pub fn parse_statement_str(
    content: &str,
    source_file: &str,
) -> Result<(Vec<Transaction>, Option<Decimal>)> {
    let file_extension = Path::new(source_file).extension();
    if file_extension.is_some_and(|extension| {
        extension.eq_ignore_ascii_case("ofx") || extension.eq_ignore_ascii_case("qfx")
    }) {
        let statement = parse_ofx_str(content, source_file)?;
        Ok((statement.transactions, statement.ledger_balance))
    } else if file_extension.is_some_and(|extension| extension.eq_ignore_ascii_case("csv")) {
        let transactions = parse_csv_str(content, source_file, None)?;
        Ok((transactions, None))
    } else {
        Err(LeviError::Ingest(format!(
            "{source_file}: unsupported statement format (expected .csv, .ofx, or .qfx)"
        )))
    }
}

/// Deduplicates transactions across overlapping statement files.
///
/// Preserves legitimate same-day identical charges that appear multiple times
/// within the *same* `source_file`, while dropping duplicates repeated in a
/// different overlapping statement.
#[must_use]
pub fn deduplicate_transactions(transactions: Vec<Transaction>) -> DedupeReport {
    type TxnKey = (String, String, Decimal);

    let mut max_seen_per_key: HashMap<TxnKey, usize> = HashMap::new();
    let mut current_file_counts: HashMap<(String, TxnKey), usize> = HashMap::new();
    let mut unique = Vec::with_capacity(transactions.len());
    let mut duplicates_removed = 0usize;

    for transaction in transactions {
        let key: TxnKey = (
            transaction.posted_date.clone(),
            transaction.raw_description.trim().to_ascii_uppercase(),
            transaction.amount.round_dp(2),
        );
        let file_entry = current_file_counts
            .entry((transaction.source_file.clone(), key.clone()))
            .or_insert(0);
        *file_entry += 1;
        let occurrence = *file_entry;

        let global_max = max_seen_per_key.entry(key).or_insert(0);
        if occurrence <= *global_max {
            duplicates_removed += 1;
        } else {
            *global_max = occurrence;
            unique.push(transaction);
        }
    }

    DedupeReport {
        unique,
        duplicates_removed,
    }
}

/// Parses a categorized CSV export preserving both gross reconciliation amounts
/// and optional deductible-adjusted tax metadata.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if required columns are missing or any row is malformed.
pub fn parse_categorized_csv_str(
    content: &str,
    source_file: &str,
) -> Result<Vec<CategorizedTransaction>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(false)
        .from_reader(content.as_bytes());
    let headers = reader
        .headers()
        .map_err(|error| LeviError::Ingest(format!("{source_file}: header error: {error}")))?
        .clone();
    let column_map = detect_csv_columns(&headers)?;
    let hints = detect_categorized_hints(&headers);
    let mut rows = Vec::new();
    for (row_index, row) in reader.records().enumerate() {
        let line_number = u32::try_from(row_index + 2).unwrap_or(u32::MAX);
        let row_location = format!("{source_file}:{line_number}");
        let record = row.map_err(|error| {
            LeviError::Ingest(format!("{row_location}: CSV row error: {error}"))
        })?;
        let raw_date = record
            .get(column_map.date_col)
            .ok_or_else(|| LeviError::Ingest(format!("{row_location}: missing date value")))?;
        let raw_description = record.get(column_map.description_col).ok_or_else(|| {
            LeviError::Ingest(format!("{row_location}: missing description value"))
        })?;
        let posted_date = normalize_date(raw_date, &row_location)?;
        let amount = parse_record_amount(&record, column_map, &row_location)?;
        let mcc = column_map
            .mcc_col
            .and_then(|column_index| record.get(column_index))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let deductible_amount = match hints.deductible_amount_col {
            Some(column_index) => record
                .get(column_index)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|raw_value| parse_decimal_amount(raw_value, &row_location))
                .transpose()?,
            None => None,
        };
        let schedule_c_line = hints
            .schedule_c_line_col
            .and_then(|column_index| record.get(column_index))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let verification_status = hints
            .verification_status_col
            .and_then(|column_index| record.get(column_index))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        rows.push(CategorizedTransaction {
            transaction: Transaction {
                posted_date,
                raw_description: raw_description.trim().to_owned(),
                amount,
                source_file: source_file.to_owned(),
                source_page: None,
                source_line: Some(line_number),
                mcc,
            },
            deductible_amount,
            schedule_c_line,
            verification_status,
        });
    }
    Ok(rows)
}

/// Deduplicates `transactions` according to `strategy`.
#[must_use]
pub fn deduplicate_with_strategy(
    transactions: Vec<Transaction>,
    strategy: DedupeStrategy,
) -> DedupeReport {
    match strategy {
        DedupeStrategy::AcrossDistinctFiles => deduplicate_transactions(transactions),
        DedupeStrategy::CollapseDuplicateInputPaths => {
            type TxnKey = (String, String, Decimal);
            let mut seen = std::collections::HashSet::<TxnKey>::new();
            let mut unique = Vec::with_capacity(transactions.len());
            let mut duplicates_removed = 0usize;
            for transaction in transactions {
                let key: TxnKey = (
                    transaction.posted_date.clone(),
                    transaction.raw_description.trim().to_ascii_uppercase(),
                    transaction.amount.round_dp(2),
                );
                if seen.insert(key) {
                    unique.push(transaction);
                } else {
                    duplicates_removed += 1;
                }
            }
            DedupeReport {
                unique,
                duplicates_removed,
            }
        }
    }
}

/// Deduplicates `transactions` and runs the exact `$0.00` reconciliation gate.
#[must_use]
pub fn ingest_and_reconcile(
    beginning_balance: Decimal,
    statement_ending_balance: Decimal,
    transactions: Vec<Transaction>,
) -> IngestReport {
    let dedupe = deduplicate_transactions(transactions);
    let reconciliation =
        reconcile::reconcile_statement(beginning_balance, statement_ending_balance, &dedupe.unique);
    IngestReport {
        transactions: dedupe.unique,
        duplicates_removed: dedupe.duplicates_removed,
        reconciliation,
    }
}
