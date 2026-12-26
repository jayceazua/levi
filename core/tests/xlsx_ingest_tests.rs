//! Integration tests for pure-Rust Excel bookkeeping ingestion.

use std::collections::BTreeMap;

use levi_core::ingest::IngestReport;
use levi_core::models::{ReconciliationResult, Transaction};
use levi_core::workbook_export::write_audit_workbook;
use levi_core::xlsx_ingest::parse_xlsx_workbook;
use rust_decimal::Decimal;
use tempfile::tempdir;

#[test]
fn parses_exported_xlsx_bookkeeping_workbook_with_exact_decimals() {
    let temp = tempdir().expect("create tempdir");
    let workbook_path = temp.path().join("2024_Books.xlsx");
    let report = IngestReport {
        transactions: vec![
            Transaction {
                posted_date: "2024-03-15".to_owned(),
                raw_description: "AWS Cloud Services".to_owned(),
                amount: Decimal::new(-145_635, 2),
                source_file: "bank.pdf".to_owned(),
                source_page: Some(39),
                source_line: Some(12),
                mcc: Some("7372".to_owned()),
            },
            Transaction {
                posted_date: "2024-04-01".to_owned(),
                raw_description: "Stripe Payout".to_owned(),
                amount: Decimal::new(59_879, 2),
                source_file: "bank.pdf".to_owned(),
                source_page: Some(41),
                source_line: Some(4),
                mcc: None,
            },
        ],
        duplicates_removed: 0,
        reconciliation: ReconciliationResult {
            beginning_balance: Decimal::new(100_000, 2),
            total_inflows: Decimal::new(59_879, 2),
            total_outflows: Decimal::new(145_635, 2),
            expected_ending_balance: Decimal::new(14_244, 2),
            statement_ending_balance: Decimal::new(14_244, 2),
            delta: Decimal::ZERO,
        },
    };
    write_audit_workbook(&workbook_path, 2024, &report, &BTreeMap::new()).expect("export workbook");

    let parsed = parse_xlsx_workbook(&workbook_path).expect("parse xlsx");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].posted_date, "2024-03-15");
    assert_eq!(parsed[0].raw_description, "AWS Cloud Services");
    assert_eq!(parsed[0].amount, Decimal::new(-145_635, 2));
    assert_eq!(parsed[0].source_file, "2024_Books.xlsx#Verified_Ledger");
    assert_eq!(parsed[0].source_line, Some(2));
    assert_eq!(parsed[1].amount, Decimal::new(59_879, 2));
}

#[test]
fn parses_monthly_matrix_bookkeeping_workbook() {
    use rust_xlsxwriter::Workbook;

    let temp = tempdir().expect("create tempdir");
    let workbook_path = temp.path().join("BUS_EXPENSE_AND_INCOME_2025.xlsx");
    let mut wb = Workbook::new();
    let income = wb.add_worksheet().set_name("Income").expect("income sheet");
    income.write_string(0, 0, "Job").expect("h0");
    income.write_string(0, 1, "JANUARY").expect("h1");
    income.write_string(0, 2, "FEBRUARY").expect("h2");
    income.write_string(1, 0, "Client Retainer").expect("j1");
    income.write_number(1, 1, 2500.0).expect("v1");
    income.write_number(1, 2, 3000.5).expect("v2");
    income.write_string(2, 0, "Total").expect("tot");
    income.write_number(2, 1, 2500.0).expect("tv1");

    let expenses = wb
        .add_worksheet()
        .set_name("Expenses")
        .expect("expenses sheet");
    expenses.write_string(0, 0, "CATEGORY").expect("e0");
    expenses.write_string(0, 1, "VENDOR").expect("e1");
    expenses.write_string(0, 2, "Jan").expect("e2");
    expenses.write_string(1, 0, "Software").expect("ec1");
    expenses.write_string(1, 1, "Figma").expect("ev1");
    expenses.write_number(1, 2, 45.0).expect("ea1");
    wb.save(&workbook_path).expect("save matrix workbook");

    let parsed = parse_xlsx_workbook(&workbook_path).expect("parse matrix xlsx");
    assert_eq!(parsed.len(), 3);
    assert!(
        parsed
            .iter()
            .any(|t| t.posted_date == "2025-01-01" && t.amount == Decimal::new(250_000, 2))
    );
    assert!(
        parsed
            .iter()
            .any(|t| t.posted_date == "2025-02-01" && t.amount == Decimal::new(300_050, 2))
    );
    assert!(
        parsed
            .iter()
            .any(|t| t.posted_date == "2025-01-01" && t.amount == Decimal::new(-4_500, 2))
    );
}
