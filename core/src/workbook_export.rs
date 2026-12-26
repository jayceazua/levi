//! Multi-tab Excel workbook (`Books_Workbook.xlsx`) and preparer CSV (`Tax_Summary.csv`)
//! audit-binder exporters using `rust_xlsxwriter`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rust_decimal::Decimal;
use rust_xlsxwriter::{Format, Workbook};

use crate::error::{LeviError, Result};
use crate::ingest::IngestReport;
use crate::validation;

#[derive(Clone, Copy)]
struct SheetHeaders<'header> {
    label: &'header str,
    value: &'header str,
}

fn map_xlsx_error(path: &Path, message: &str) -> LeviError {
    LeviError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::other(message.to_owned()),
    }
}

fn write_key_value_sheet(
    workbook: &mut Workbook,
    output_path: &Path,
    sheet_name: &str,
    headers: SheetHeaders<'_>,
    rows: &[(&str, String)],
    header_format: &Format,
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet
        .set_name(sheet_name)
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    sheet
        .write_with_format(0, 0, headers.label, header_format)
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    sheet
        .write_with_format(0, 1, headers.value, header_format)
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    for (row_offset, (label, value)) in rows.iter().enumerate() {
        let excel_row = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        sheet
            .write_string(excel_row, 0, *label)
            .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
        sheet
            .write_string(excel_row, 1, value)
            .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    }
    Ok(())
}

fn write_ledger_sheet(
    workbook: &mut Workbook,
    output_path: &Path,
    report: &IngestReport,
    header_format: &Format,
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet
        .set_name("Verified_Ledger")
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    let headers = [
        "Posted Date",
        "Description",
        "Amount (Exact)",
        "MCC",
        "Source File",
        "Source Line",
        "Source Page",
    ];
    for (column_index, header_text) in headers.iter().enumerate() {
        let excel_column = u16::try_from(column_index).unwrap_or(u16::MAX);
        sheet
            .write_with_format(0, excel_column, *header_text, header_format)
            .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    }
    for (row_offset, transaction) in report.transactions.iter().enumerate() {
        let excel_row = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        let source_line_text = transaction
            .source_line
            .map_or_else(String::new, |line_number| line_number.to_string());
        let source_page_text = transaction
            .source_page
            .map_or_else(String::new, |page_number| page_number.to_string());
        let values = [
            transaction.posted_date.as_str(),
            transaction.raw_description.as_str(),
            &transaction.amount.to_string(),
            transaction.mcc.as_deref().unwrap_or(""),
            transaction.source_file.as_str(),
            source_line_text.as_str(),
            source_page_text.as_str(),
        ];
        for (column_index, cell_value) in values.iter().enumerate() {
            let excel_column = u16::try_from(column_index).unwrap_or(u16::MAX);
            sheet
                .write_string(excel_row, excel_column, *cell_value)
                .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
        }
    }
    Ok(())
}

fn write_lineage_sheet(
    workbook: &mut Workbook,
    output_path: &Path,
    report: &IngestReport,
    category_totals: &BTreeMap<String, Decimal>,
    header_format: &Format,
) -> Result<()> {
    let sheet = workbook.add_worksheet();
    sheet
        .set_name("Source_Lineage")
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    let headers = [
        "Form Line / Category",
        "Total (Exact)",
        "Source Document(s)",
        "Line / Page Trace",
        "Transaction Count",
    ];
    for (column_index, header_text) in headers.iter().enumerate() {
        let excel_column = u16::try_from(column_index).unwrap_or(u16::MAX);
        sheet
            .write_with_format(0, excel_column, *header_text, header_format)
            .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    }
    let unique_files: Vec<&str> = {
        let mut files: Vec<&str> = report
            .transactions
            .iter()
            .map(|transaction| transaction.source_file.as_str())
            .collect();
        files.sort_unstable();
        files.dedup();
        files
    };
    let source_files_label = if unique_files.is_empty() {
        "No imported statements".to_owned()
    } else {
        unique_files.join("; ")
    };
    let transaction_count = report.transactions.len().to_string();
    for (row_offset, (line_label, total)) in category_totals.iter().enumerate() {
        let excel_row = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        let trace_note = format!(
            "See Verified_Ledger ({} rows) · Source Page & Line columns",
            report.transactions.len()
        );
        let values = [
            line_label.as_str(),
            &total.to_string(),
            source_files_label.as_str(),
            trace_note.as_str(),
            transaction_count.as_str(),
        ];
        for (column_index, cell_value) in values.iter().enumerate() {
            let excel_column = u16::try_from(column_index).unwrap_or(u16::MAX);
            sheet
                .write_string(excel_row, excel_column, *cell_value)
                .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
        }
    }
    Ok(())
}

/// Writes the multi-tab reconciled `Books_Workbook.xlsx` into `<YYYY>/04_audit_binder/`.
///
/// Tabs created: `Summary`, `Verified_Ledger`, `Reconciliation_Proof`, `Category_Rollup`.
/// Monetary values are written as exact decimal strings so binary floats never introduce drift.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the output directory or `.xlsx` file cannot be written.
pub fn write_audit_workbook(
    output_path: &Path,
    tax_year: i32,
    report: &IngestReport,
    category_totals: &BTreeMap<String, Decimal>,
) -> Result<()> {
    if let Some(parent_directory) = output_path.parent() {
        fs::create_dir_all(parent_directory).map_err(|source| LeviError::Io {
            path: parent_directory.to_path_buf(),
            source,
        })?;
    }

    let mut workbook = Workbook::new();
    let header_format = Format::new().set_bold();

    let summary_rows = [
        ("Tax Year", tax_year.to_string()),
        ("Unique Transactions", report.transactions.len().to_string()),
        ("Duplicates Removed", report.duplicates_removed.to_string()),
        (
            "Reconciliation Delta",
            report.reconciliation.delta.to_string(),
        ),
        (
            "Gate Status",
            if report.reconciliation.is_reconciled() {
                "RECONCILED".to_owned()
            } else {
                "UNRECONCILED".to_owned()
            },
        ),
    ];
    write_key_value_sheet(
        &mut workbook,
        output_path,
        "Summary",
        SheetHeaders {
            label: "Metric",
            value: "Value",
        },
        &summary_rows,
        &header_format,
    )?;

    write_ledger_sheet(&mut workbook, output_path, report, &header_format)?;

    let proof_rows = [
        (
            "Beginning Balance",
            report.reconciliation.beginning_balance.to_string(),
        ),
        (
            "Total Inflows",
            report.reconciliation.total_inflows.to_string(),
        ),
        (
            "Total Outflows",
            report.reconciliation.total_outflows.to_string(),
        ),
        (
            "Expected Ending Balance",
            report.reconciliation.expected_ending_balance.to_string(),
        ),
        (
            "Statement Ending Balance",
            report.reconciliation.statement_ending_balance.to_string(),
        ),
        ("Delta", report.reconciliation.delta.to_string()),
    ];
    write_key_value_sheet(
        &mut workbook,
        output_path,
        "Reconciliation_Proof",
        SheetHeaders {
            label: "Check",
            value: "Exact Amount",
        },
        &proof_rows,
        &header_format,
    )?;

    let rollup_rows: Vec<(&str, String)> = category_totals
        .iter()
        .map(|(category, total)| (category.as_str(), total.to_string()))
        .collect();
    write_key_value_sheet(
        &mut workbook,
        output_path,
        "Category_Rollup",
        SheetHeaders {
            label: "Category / Form Line",
            value: "Total",
        },
        &rollup_rows,
        &header_format,
    )?;

    write_lineage_sheet(
        &mut workbook,
        output_path,
        report,
        category_totals,
        &header_format,
    )?;

    workbook
        .save(output_path)
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    Ok(())
}

/// Writes a clean 5-column preparer-compatible `Tax_Summary.csv`.
///
/// Columns: `tax_year,category,total_amount,source_basis,note`.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if writing fails.
pub fn write_tax_summary_csv(
    output_path: &Path,
    tax_year: i32,
    category_totals: &BTreeMap<String, Decimal>,
    source_basis: &str,
) -> Result<()> {
    let mut csv_writer = csv::Writer::from_writer(Vec::new());
    csv_writer
        .write_record([
            "tax_year",
            "category",
            "total_amount",
            "source_basis",
            "note",
        ])
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    for (category, total) in category_totals {
        csv_writer
            .write_record([
                tax_year.to_string(),
                category.clone(),
                total.to_string(),
                source_basis.to_owned(),
                "Generated locally by Levi".to_owned(),
            ])
            .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    }
    let bytes = csv_writer
        .into_inner()
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    let utf8 = String::from_utf8(bytes)
        .map_err(|error| map_xlsx_error(output_path, &error.to_string()))?;
    validation::atomic_write_text(output_path, &utf8)
}
