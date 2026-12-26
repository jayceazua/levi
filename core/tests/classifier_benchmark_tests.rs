//! Scored document classifier confusion-matrix benchmark, Consolidated 1099
//! multi-form extraction tests, magic-byte file sniffer tests, and QIF / MT940 /
//! CAMT.053 statement parser tests.

use std::collections::BTreeMap;

use rust_decimal::Decimal;

use levi_core::file_sniff::{SniffedFormat, sniff_file_format};
use levi_core::first_pass::{
    DroppedDocumentInput, FirstPassConfig, organize_and_prepare_first_pass,
};
use levi_core::pdf_intake::{DocumentKind, classify_document_text};
use levi_core::statement_formats::parse_any_statement_bytes;

#[test]
fn classifier_benchmark_achieves_100_percent_on_hard_case_corpus() {
    let corpus: Vec<(&str, &str, DocumentKind)> = vec![
        (
            "scan_001.pdf",
            "Form W-2 Wage and Tax Statement 2025\nBox 1 Wages: $92,000.00",
            DocumentKind::W2,
        ),
        (
            "contractor_2025.pdf",
            "Form 1099-NEC Nonemployee Compensation 2025\nBox 1: $18,400.00",
            DocumentKind::Form1099Nec,
        ),
        (
            "fidelity_consolidated_2025.pdf",
            "Consolidated 1099 Tax Reporting Statement 2025\n1099-INT Taxable interest: $620.00\n1099-DIV Ordinary dividends: $3,140.00\n1099-B Net capital gain: $4,250.00",
            DocumentKind::Form1099Broker,
        ),
        (
            "partner_k1.pdf",
            "Schedule K-1 (Form 1065) 2025\nBox 1 Ordinary business income: $22,000.00",
            DocumentKind::ScheduleK1,
        ),
        (
            "scorp_k1.pdf",
            "Schedule K-1 (Form 1120-S) 2025\nBox 1 Ordinary business income: $48,000.00",
            DocumentKind::ScheduleK1,
        ),
        (
            "mortgage_stmt.pdf",
            "Form 1098 Mortgage Interest Statement 2025\nBox 1 Mortgage interest received: $16,800.00",
            DocumentKind::Form1098,
        ),
        (
            "chase_q1.pdf",
            "Account Summary\nStatement Period: 01/01/2025 - 01/31/2025\nBeginning Balance: $5,000.00\nEnding Balance: $6,200.00",
            DocumentKind::BankStatement,
        ),
        (
            "office_depot_04.pdf",
            "Receipt\nSubtotal: $142.00\nTotal Paid: $153.72",
            DocumentKind::Receipt,
        ),
        (
            "irs_2024_transcript.pdf",
            "IRS Tax Return Transcript\nTax Period Ending: Dec. 31, 2024",
            DocumentKind::PriorYearOrTranscript,
        ),
        (
            "2024_filed_return.pdf",
            "Form 1040 U.S. Individual Income Tax Return 2024",
            DocumentKind::FiledReturn,
        ),
        ("2025_books.xlsx", "", DocumentKind::BookkeepingWorkbook),
        ("blurry_phone_photo.pdf", "   ", DocumentKind::Unknown),
    ];

    let mut confusion: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut correct = 0usize;
    for (filename, text, expected) in &corpus {
        let (predicted, _confidence) = classify_document_text(filename, text);
        *confusion
            .entry((format!("{expected:?}"), format!("{predicted:?}")))
            .or_insert(0) += 1;
        if predicted == *expected {
            correct += 1;
        }
    }
    assert_eq!(
        correct,
        corpus.len(),
        "classifier benchmark missed cases; confusion matrix: {confusion:?}"
    );
}

#[test]
fn consolidated_brokerage_1099_populates_interest_dividends_and_capital_gains_from_one_file() {
    let consolidated = DroppedDocumentInput {
        filename: String::from("Fidelity_Consolidated_1099_2025.pdf"),
        text: String::from(
            "Consolidated 1099 Tax Reporting Statement 2025\nPayer: Fidelity Brokerage\nForm 1099-INT Box 1 Taxable interest: $620.00\nForm 1099-DIV Box 1a Total ordinary dividends: $3,140.00\nBox 1b Qualified dividends: $2,500.00\nForm 1099-B Net capital gain: $4,250.00",
        ),
    };
    let config = FirstPassConfig {
        tax_year: 2025,
        standard_deduction: Decimal::from(15_000),
        has_dependents_in_profile: false,
    };

    let summary = organize_and_prepare_first_pass(&[consolidated], &config);
    assert_eq!(summary.unique_files, 1);
    assert_eq!(
        summary.organized_documents[0].form_label,
        "Consolidated 1099"
    );
    assert_eq!(summary.interest_total, Decimal::from(620));
    assert_eq!(summary.dividends_total, Decimal::from(3_140));
    assert_eq!(summary.qualified_dividends_total, Decimal::from(2_500));
    assert_eq!(summary.capital_gains_total, Decimal::from(4_250));
    assert_eq!(summary.total_income, Decimal::from(8_010));
    assert!(summary.prepared_lines.iter().any(|l| l.line_code == "2b"));
    assert!(summary.prepared_lines.iter().any(|l| l.line_code == "3b"));
    assert!(summary.prepared_lines.iter().any(|l| l.line_code == "7"));
}

#[test]
fn magic_bytes_sniff_misnamed_files_and_parse_qif_mt940_camt053() {
    assert_eq!(
        sniff_file_format("renamed_download.dat", b"%PDF-1.7\n..."),
        SniffedFormat::Pdf
    );
    assert_eq!(
        sniff_file_format("books_export.bin", &[0x50, 0x4B, 0x03, 0x04, 0x14, 0x00]),
        SniffedFormat::XlsxZip
    );

    let qif = b"!Type:Bank\nD03/15/2025\nT1250.00\nPClient Retainer\n^\nD03/18/2025\nT-89.50\nPCloud Hosting\n^\n";
    let qif_txns = parse_any_statement_bytes("bank_export.dat", qif).expect("parse QIF");
    assert_eq!(qif_txns.len(), 2);
    assert_eq!(qif_txns[0].amount, Decimal::new(125_000, 2));
    assert_eq!(qif_txns[1].amount, Decimal::new(-8_950, 2));

    let mt940 = b":20:STMT2025\n:60F:C250301USD1000,00\n:61:2503050305C500,00NTRFNONREF\n:86:CLIENT WIRE\n:61:2503080308D120,25NTRFNONREF\n:86:OFFICE SUPPLIES\n";
    let mt940_txns = parse_any_statement_bytes("swift_stmt.txt", mt940).expect("parse MT940");
    assert_eq!(mt940_txns.len(), 2);
    assert_eq!(mt940_txns[0].raw_description, "CLIENT WIRE");
    assert_eq!(mt940_txns[1].amount, Decimal::new(-12_025, 2));

    let camt = br#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02"><BkToCstmrStmt><Stmt><Ntry><Amt Ccy="USD">900.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2025-04-01</Dt></BookgDt><NtryDtls><TxDtls><RmtInf><Ustrd>DESIGN INVOICE</Ustrd></RmtInf></TxDtls></NtryDtls></Ntry></Stmt></BkToCstmrStmt></Document>"#;
    let camt_txns = parse_any_statement_bytes("iso_statement.dat", camt).expect("parse CAMT.053");
    assert_eq!(camt_txns.len(), 1);
    assert_eq!(camt_txns[0].raw_description, "DESIGN INVOICE");
    assert_eq!(camt_txns[0].amount, Decimal::new(90_000, 2));
}
