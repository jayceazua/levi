//! Integration tests for CSV/OFX ingestion, deduplication, and `$0.00` gate.

mod common;

use levi_core::error::LeviError;
use levi_core::ingest;

#[test]
fn parse_signed_csv_handles_currency_parens_and_dates() {
    let csv = "\
Date,Description,Amount,MCC
01/05/2024,CLIENT DEPOSIT,\"$2,500.00\",
01/10/24,CLOUD HOSTING,(125.45),7372
2024-01-15,OFFICE SUPPLIES,-$74.55,5943
";
    let transactions = ingest::parse_csv_str(csv, "jan.csv", None).expect("parse csv");
    assert_eq!(transactions.len(), 3);
    assert_eq!(transactions[0].posted_date, "2024-01-05");
    assert_eq!(transactions[0].amount, common::dec("2500.00"));
    assert_eq!(transactions[1].posted_date, "2024-01-10");
    assert_eq!(transactions[1].amount, common::dec("-125.45"));
    assert_eq!(transactions[1].mcc.as_deref(), Some("7372"));
    assert_eq!(transactions[2].amount, common::dec("-74.55"));

    let report =
        ingest::ingest_and_reconcile(common::dec("1000.00"), common::dec("3300.00"), transactions);
    assert!(report.reconciliation.is_reconciled());
    assert_eq!(report.duplicates_removed, 0);
}

#[test]
fn parse_dual_column_debit_credit_csv() {
    let csv = "\
Posting Date,Merchant,Debit,Credit
02/01/2024,CORNER CAFE,12.50,
02/02/2024,INVOICE PAID,,500.00
";
    let transactions = ingest::parse_csv_str(csv, "feb.csv", None).expect("parse dual csv");
    assert_eq!(transactions.len(), 2);
    assert_eq!(transactions[0].amount, common::dec("-12.50"));
    assert_eq!(transactions[1].amount, common::dec("500.00"));
}

#[test]
fn parse_ofx_sgml_extracts_transactions_and_ledger_balance() {
    let ofx = "\
<OFX>
<BANKMSGSRSV1>
<STMTTRNRS>
<STMTRS>
<BANKTRANLIST>
<STMTTRN>
<TRNTYPE>DEBIT
<DTPOSTED>20240304120000
<TRNAMT>-49.99
<NAME>CLOUDHOST
</STMTTRN>
<STMTTRN>
<TRNTYPE>CREDIT
<DTPOSTED>20240305
<TRNAMT>1000.00
<MEMO>CLIENT ACH
</STMTTRN>
</BANKTRANLIST>
<LEDGERBAL>
<BALAMT>1950.01
</LEDGERBAL>
</STMTRS>
</STMTTRNRS>
</BANKMSGSRSV1>
</OFX>
";
    let statement = ingest::parse_ofx_str(ofx, "march.ofx").expect("parse ofx");
    assert_eq!(statement.transactions.len(), 2);
    assert_eq!(statement.transactions[0].posted_date, "2024-03-04");
    assert_eq!(statement.transactions[0].amount, common::dec("-49.99"));
    assert_eq!(statement.transactions[1].raw_description, "CLIENT ACH");
    assert_eq!(statement.ledger_balance, Some(common::dec("1950.01")));
}

#[test]
fn deduplicate_preserves_same_day_charges_in_same_file_and_drops_overlaps() {
    let q1_csv = "\
Date,Description,Amount
2024-01-05,COFFEE SHOP,-5.00
2024-01-05,COFFEE SHOP,-5.00
2024-01-06,HOSTING,-20.00
";
    let full_csv = "\
Date,Description,Amount
2024-01-05,COFFEE SHOP,-5.00
2024-01-05,COFFEE SHOP,-5.00
2024-01-06,HOSTING,-20.00
2024-02-01,DOMAIN,-15.00
";
    let mut combined = ingest::parse_csv_str(q1_csv, "q1.csv", None).expect("parse q1");
    combined.extend(ingest::parse_csv_str(full_csv, "full.csv", None).expect("parse full"));

    let report = ingest::deduplicate_transactions(combined);
    assert_eq!(report.unique.len(), 4);
    assert_eq!(report.duplicates_removed, 3);
}

#[test]
fn parse_csv_rejects_missing_amount_columns() {
    let bad = "Date,Description\n2024-01-01,TEST\n";
    let error = ingest::parse_csv_str(bad, "bad.csv", None);
    assert!(matches!(error, Err(LeviError::Ingest(_))));
}

#[test]
fn normalize_date_rejects_invalid_iso_date() {
    let error = ingest::normalize_date("2024-13-40", "test:1");
    assert!(matches!(error, Err(LeviError::Ingest(_))));
}

#[test]
fn parse_statement_str_dispatches_csv_ofx_and_rejects_unknown() {
    let (csv_txns, csv_bal) = ingest::parse_statement_str(
        "Date,Description,Amount\n2024-05-01,TOOL,-19.00\n",
        "may.csv",
    )
    .expect("dispatch csv");
    assert_eq!(csv_txns.len(), 1);
    assert_eq!(csv_bal, None);

    let ofx = "<STMTTRN><DTPOSTED>20240502<TRNAMT>100.00<NAME>ACH</STMTTRN><LEDGERBAL><BALAMT>81.00</LEDGERBAL>";
    let (ofx_txns, ofx_bal) = ingest::parse_statement_str(ofx, "may.qfx").expect("dispatch qfx");
    assert_eq!(ofx_txns.len(), 1);
    assert_eq!(ofx_bal, Some(common::dec("81.00")));

    let error = ingest::parse_statement_str("hello", "notes.txt");
    assert!(matches!(error, Err(LeviError::Ingest(_))));
}

#[test]
fn normalize_date_rejects_impossible_calendar_dates_and_allows_leap_day() {
    assert_eq!(
        ingest::normalize_date("2024-02-29", "leap").expect("leap day"),
        "2024-02-29"
    );
    assert!(matches!(
        ingest::normalize_date("2024-02-31", "feb31"),
        Err(LeviError::Ingest(_))
    ));
    assert!(matches!(
        ingest::normalize_date("2023-02-29", "non_leap"),
        Err(LeviError::Ingest(_))
    ));
    assert!(matches!(
        ingest::normalize_date("2024-04-31", "apr31"),
        Err(LeviError::Ingest(_))
    ));
}

#[test]
fn parse_categorized_csv_keeps_gross_and_deductible_columns() {
    let categorized_csv = "\
date,description,orig_amount,deductible_pct,deductible_amount,schedule_c_line,mcc,verification_status
2024-03-01,FIBER INTERNET,100.00,0.50,50.00,Line 27a_Internet_50pct,4814,VERIFIED_WEB
2024-03-02,CLOUD HOSTING,25.00,1.00,25.00,Line 27a_CoreTech,7372,VERIFIED_BANK_MCC
";
    let rows =
        ingest::parse_categorized_csv_str(categorized_csv, "tier_a.csv").expect("categorized csv");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].transaction.amount, common::dec("100.00"));
    assert_eq!(rows[0].deductible_amount, Some(common::dec("50.00")));
    assert_eq!(
        rows[0].schedule_c_line.as_deref(),
        Some("Line 27a_Internet_50pct")
    );
    assert_eq!(rows[0].verification_status.as_deref(), Some("VERIFIED_WEB"));
    assert_eq!(rows[1].deductible_amount, Some(common::dec("25.00")));
}

#[test]
fn deduplicate_with_collapse_strategy_removes_repeated_same_file_entries() {
    let csv = "\
date,description,amount
2024-01-05,HOSTING,20.00
2024-01-05,HOSTING,20.00
2024-01-06,DOMAIN,15.00
";
    let transactions = ingest::parse_csv_str(csv, "same.csv", None).expect("parse csv");
    let distinct = ingest::deduplicate_with_strategy(
        transactions.clone(),
        ingest::DedupeStrategy::AcrossDistinctFiles,
    );
    assert_eq!(distinct.unique.len(), 3);
    assert_eq!(distinct.duplicates_removed, 0);

    let collapsed = ingest::deduplicate_with_strategy(
        transactions,
        ingest::DedupeStrategy::CollapseDuplicateInputPaths,
    );
    assert_eq!(collapsed.unique.len(), 2);
    assert_eq!(collapsed.duplicates_removed, 1);
}
