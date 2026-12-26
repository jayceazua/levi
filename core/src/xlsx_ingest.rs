//! Pure-Rust Excel (`.xlsx` / `.xls`) bookkeeping reader powered by `calamine`.
//!
//! Parses user-owned bookkeeping spreadsheets into exact [`Decimal`] [`Transaction`] rows
//! preserving workbook filename, sheet name, and 1-indexed row number for audit lineage.

use std::path::Path;

use calamine::{Data, Reader, open_workbook_auto};
use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::error::{LeviError, Result};
use crate::ingest::parse_decimal_amount;
use crate::models::Transaction;

const EXCEL_EPOCH_YEAR: i32 = 1899;
const EXCEL_EPOCH_MONTH: u32 = 12;
const EXCEL_EPOCH_DAY: u32 = 30;

struct SheetColumnMap {
    date: usize,
    description: usize,
    amount: Option<usize>,
    debit: Option<usize>,
    credit: Option<usize>,
    mcc: Option<usize>,
}

fn cell_to_text(cell: &Data) -> String {
    match cell {
        Data::String(text) => text.trim().to_owned(),
        Data::Int(integer) => integer.to_string(),
        Data::Float(float_value) => format!("{float_value:.2}"),
        Data::Bool(flag) => flag.to_string(),
        Data::DateTime(excel_date) => {
            let whole_days = excel_date.as_f64().trunc();
            #[allow(clippy::cast_possible_truncation)]
            let days_offset = whole_days as i64;
            NaiveDate::from_ymd_opt(EXCEL_EPOCH_YEAR, EXCEL_EPOCH_MONTH, EXCEL_EPOCH_DAY)
                .and_then(|epoch| epoch.checked_add_signed(chrono::Duration::days(days_offset)))
                .map_or_else(
                    || excel_date.to_string(),
                    |date| date.format("%Y-%m-%d").to_string(),
                )
        }
        Data::DateTimeIso(iso) | Data::DurationIso(iso) => iso.trim().to_owned(),
        Data::Empty | Data::Error(_) => String::new(),
    }
}

fn detect_sheet_columns(header_cells: &[Data]) -> Option<SheetColumnMap> {
    let normalized: Vec<String> = header_cells
        .iter()
        .map(|cell| cell_to_text(cell).to_ascii_lowercase())
        .collect();

    let find = |candidates: &[&str]| -> Option<usize> {
        normalized.iter().position(|header| {
            candidates
                .iter()
                .any(|candidate| header.contains(candidate))
        })
    };

    let date = find(&["date"])?;
    let description = find(&[
        "description",
        "merchant",
        "transaction",
        "memo",
        "payee",
        "vendor",
    ])?;
    let amount = find(&["deductible", "amount", "amt"]);
    let debit = find(&["debit", "withdrawal", "outflow"]);
    let credit = find(&["credit", "deposit", "inflow"]);
    let mcc = find(&["mcc"]);

    if amount.is_none() && (debit.is_none() || credit.is_none()) {
        return None;
    }

    Some(SheetColumnMap {
        date,
        description,
        amount,
        debit,
        credit,
        mcc,
    })
}

fn parse_cell_date(cell: &Data) -> Option<NaiveDate> {
    if let Data::DateTime(excel_date) = cell {
        let whole_days = excel_date.as_f64().trunc();
        #[allow(clippy::cast_possible_truncation)]
        let days_offset = whole_days as i64;
        return NaiveDate::from_ymd_opt(EXCEL_EPOCH_YEAR, EXCEL_EPOCH_MONTH, EXCEL_EPOCH_DAY)
            .and_then(|epoch| epoch.checked_add_signed(chrono::Duration::days(days_offset)));
    }
    let raw = cell_to_text(cell);
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    for format_str in ["%Y-%m-%d", "%m/%d/%Y", "%m/%d/%y", "%Y/%m/%d"] {
        if let Ok(parsed) = NaiveDate::parse_from_str(trimmed, format_str) {
            return Some(parsed);
        }
    }
    None
}

fn parse_row_amount(
    row: &[Data],
    columns: &SheetColumnMap,
    context: &str,
) -> Result<Option<Decimal>> {
    if let Some(amount_idx) = columns.amount {
        let raw = row.get(amount_idx).map_or_default(cell_to_text);
        if raw.trim().is_empty() {
            return Ok(None);
        }
        return parse_decimal_amount(&raw, context).map(Some);
    }

    let debit_text = columns
        .debit
        .and_then(|idx| row.get(idx))
        .map_or_default(cell_to_text);
    let credit_text = columns
        .credit
        .and_then(|idx| row.get(idx))
        .map_or_default(cell_to_text);

    let debit = if debit_text.trim().is_empty() {
        Decimal::ZERO
    } else {
        parse_decimal_amount(&debit_text, context)?.abs()
    };
    let credit = if credit_text.trim().is_empty() {
        Decimal::ZERO
    } else {
        parse_decimal_amount(&credit_text, context)?.abs()
    };

    if debit.is_zero() && credit.is_zero() {
        return Ok(None);
    }
    Ok(Some((credit - debit).round_dp(2)))
}

const MONTH_PREFIXES: &[(&str, u32)] = &[
    ("jan", 1),
    ("feb", 2),
    ("mar", 3),
    ("apr", 4),
    ("may", 5),
    ("jun", 6),
    ("jul", 7),
    ("aug", 8),
    ("sep", 9),
    ("oct", 10),
    ("nov", 11),
    ("dec", 12),
];

struct MonthlyMatrixMap {
    label_col: usize,
    vendor_col: Option<usize>,
    month_cols: Vec<(u32, usize)>,
}

fn match_month_column(header: &str) -> Option<u32> {
    let trimmed = header.trim();
    MONTH_PREFIXES
        .iter()
        .find(|(prefix, _)| trimmed == *prefix || trimmed.starts_with(prefix) && trimmed.len() <= 9)
        .map(|(_, month)| *month)
}

fn detect_monthly_matrix(header_cells: &[Data]) -> Option<MonthlyMatrixMap> {
    let normalized: Vec<String> = header_cells
        .iter()
        .map(|cell| cell_to_text(cell).to_ascii_lowercase())
        .collect();

    let mut month_cols = Vec::new();
    for (idx, header) in normalized.iter().enumerate() {
        if let Some(month_num) = match_month_column(header)
            && !month_cols
                .iter()
                .any(|(existing, _)| *existing == month_num)
        {
            month_cols.push((month_num, idx));
        }
    }
    if month_cols.is_empty() {
        return None;
    }

    let label_col = normalized.iter().position(|header| {
        [
            "category",
            "job",
            "item",
            "description",
            "expense",
            "income",
            "vendor",
        ]
        .iter()
        .any(|needle| header.contains(needle))
    })?;
    let vendor_col = normalized
        .iter()
        .enumerate()
        .find(|(idx, header)| *idx != label_col && header.contains("vendor"))
        .map(|(idx, _)| idx);

    Some(MonthlyMatrixMap {
        label_col,
        vendor_col,
        month_cols,
    })
}

fn infer_matrix_year(filename: &str, range: &calamine::Range<Data>) -> i32 {
    if let Some(&year) = crate::doc_lexer::extract_years_in_range(filename, 1950, 2099).first() {
        return year;
    }
    for row in range.rows().take(3) {
        for cell in row {
            let text = cell_to_text(cell);
            if let Some(&year) = crate::doc_lexer::extract_years_in_range(&text, 1950, 2099).first()
            {
                return year;
            }
        }
    }
    2025
}

fn parse_monthly_matrix_sheet(
    filename: &str,
    sheet_name: &str,
    range: &calamine::Range<Data>,
    transactions: &mut Vec<Transaction>,
) {
    let mut rows_iter = range.rows().enumerate();
    let mut detected: Option<MonthlyMatrixMap> = None;
    for (_idx, row) in rows_iter.by_ref() {
        if let Some(matrix) = detect_monthly_matrix(row) {
            detected = Some(matrix);
            break;
        }
    }
    let Some(matrix) = detected else {
        return;
    };

    let year = infer_matrix_year(filename, range);
    let lower_sheet = sheet_name.to_ascii_lowercase();
    let is_expense_sheet = lower_sheet.contains("expense") || lower_sheet.contains("cost");
    let source_label = format!("{filename}#{sheet_name}");

    for (row_idx, row) in rows_iter {
        let primary = row.get(matrix.label_col).map_or_default(cell_to_text);
        let lower_primary = primary.to_ascii_lowercase();
        if primary.is_empty()
            || lower_primary.starts_with("total")
            || lower_primary.starts_with("subtotal")
            || lower_primary == "net income"
        {
            continue;
        }
        let vendor = matrix
            .vendor_col
            .and_then(|idx| row.get(idx))
            .map(cell_to_text)
            .filter(|val| !val.is_empty());
        let description = match vendor {
            Some(v) => format!("{primary} — {v}"),
            None => primary,
        };
        let row_number = u32::try_from(row_idx + 1).unwrap_or(u32::MAX);

        for &(month_num, col_idx) in &matrix.month_cols {
            let raw_val = row.get(col_idx).map_or_default(cell_to_text);
            let trimmed = raw_val.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Ok(parsed) = parse_decimal_amount(trimmed, &source_label) else {
                continue;
            };
            if parsed.is_zero() {
                continue;
            }
            let signed = if is_expense_sheet && parsed.is_sign_positive() {
                -parsed
            } else {
                parsed
            };
            transactions.push(Transaction {
                posted_date: format!("{year}-{month_num:02}-01"),
                raw_description: description.clone(),
                amount: signed.round_dp(2),
                source_file: source_label.clone(),
                source_page: None,
                source_line: Some(row_number),
                mcc: None,
            });
        }
    }
}

/// Reads transactions from every structured ledger or monthly-matrix sheet inside a local `.xlsx`/`.xls` file.
///
/// Supports both vertical ledgers (`Date`, `Description`, `Amount`/`Debit`/`Credit`) and
/// monthly pivot bookkeeping workbooks (`CATEGORY`/`VENDOR`/`Job` across `Jan..Dec` columns).
/// Summary cover sheets are skipped cleanly.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if the workbook cannot be opened or contains malformed amounts.
pub fn parse_xlsx_workbook(path: &Path) -> Result<Vec<Transaction>> {
    let mut workbook = open_workbook_auto(path).map_err(|error| {
        LeviError::Ingest(format!(
            "failed to open workbook {}: {error}",
            path.display()
        ))
    })?;

    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("workbook.xlsx")
        .to_owned();
    let sheet_names = workbook.sheet_names();
    let mut transactions = Vec::new();

    for sheet_name in sheet_names {
        let Ok(range) = workbook.worksheet_range(&sheet_name) else {
            continue;
        };
        let mut rows_iter = range.rows().enumerate();
        let mut detected_columns: Option<SheetColumnMap> = None;

        for (_row_idx, row) in rows_iter.by_ref() {
            if let Some(map) = detect_sheet_columns(row) {
                detected_columns = Some(map);
                break;
            }
        }
        let Some(columns) = detected_columns else {
            parse_monthly_matrix_sheet(&filename, &sheet_name, &range, &mut transactions);
            continue;
        };

        let source_label = format!("{filename}#{sheet_name}");
        for (row_idx, row) in rows_iter {
            let Some(date_cell) = row.get(columns.date) else {
                continue;
            };
            let Some(posted_date) = parse_cell_date(date_cell) else {
                continue;
            };
            let description = row.get(columns.description).map_or_default(cell_to_text);
            if description.trim().is_empty() {
                continue;
            }
            let row_number = u32::try_from(row_idx + 1).unwrap_or(u32::MAX);
            let context = format!("{source_label} row {row_number}");
            let Some(amount) = parse_row_amount(row, &columns, &context)? else {
                continue;
            };
            let mcc = columns
                .mcc
                .and_then(|idx| row.get(idx))
                .map(cell_to_text)
                .filter(|value| !value.is_empty());

            transactions.push(Transaction {
                posted_date: posted_date.format("%Y-%m-%d").to_string(),
                raw_description: description,
                amount,
                source_file: source_label.clone(),
                source_page: None,
                source_line: Some(row_number),
                mcc,
            });
        }
    }

    Ok(transactions)
}
