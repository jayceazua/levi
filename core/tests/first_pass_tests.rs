//! Integration tests for messy-upload organizing, box extraction, and first-pass Form 1040 assembly.

use rust_decimal::Decimal;
use tempfile::tempdir;

use levi_core::first_pass::{
    DroppedDocumentInput, FirstPassConfig, organize_and_prepare_first_pass,
    prepare_first_pass_from_paths,
};
use levi_core::profile::WorkspaceLayout;

#[test]
fn organizes_messy_upload_pile_extracts_exact_boxes_and_flags_judgment_calls() {
    let messy_pile = vec![
        DroppedDocumentInput {
            filename: String::from("scan_W2_2025.txt"),
            text: String::from(
                "Form W-2 Wage and Tax Statement 2025\nEmployer: Northwind Co.\nBox 1 Wages, tips, other compensation: $84,200.00\nBox 2 Federal income tax withheld: $12,450.00",
            ),
        },
        DroppedDocumentInput {
            filename: String::from("first_bank_int.txt"),
            text: String::from(
                "Form 1099-INT 2025\nPayer: First Bank\nBox 1 Interest income: $1,180.00",
            ),
        },
        DroppedDocumentInput {
            filename: String::from("vanguard_div.txt"),
            text: String::from(
                "Form 1099-DIV 2025\nPayer: Vanguard\nBox 1a Total ordinary dividends: $2,410.00",
            ),
        },
        DroppedDocumentInput {
            filename: String::from("ridge_llc_k1.txt"),
            text: String::from(
                "Schedule K-1 (Form 1065) 2025\nPartnership: Ridge LLC\nBox 1 Ordinary business income: $6,950.00",
            ),
        },
        DroppedDocumentInput {
            filename: String::from("mortgage_1098.txt"),
            text: String::from(
                "Form 1098 Mortgage Interest Statement 2025\nLender: Civic Home Lending\nBox 1 Mortgage interest received: $14,200.00",
            ),
        },
        DroppedDocumentInput {
            filename: String::from("fiber_internet_receipt.txt"),
            text: String::from(
                "Receipt 2025\nVendor: Sonic Fiber Home Office Internet\nTotal paid: $960.00",
            ),
        },
        // Exact duplicate of the W-2 must be skipped cleanly and never double-counted.
        DroppedDocumentInput {
            filename: String::from("scan_W2_2025_copy.txt"),
            text: String::from(
                "Form W-2 Wage and Tax Statement 2025\nEmployer: Northwind Co.\nBox 1 Wages, tips, other compensation: $84,200.00\nBox 2 Federal income tax withheld: $12,450.00",
            ),
        },
    ];

    let config = FirstPassConfig {
        tax_year: 2025,
        standard_deduction: Decimal::new(30_000, 0),
        has_dependents_in_profile: true,
    };
    let summary = organize_and_prepare_first_pass(&messy_pile, &config);

    assert_eq!(summary.files_received, 7);
    assert_eq!(summary.unique_files, 6);
    assert_eq!(summary.duplicates_skipped, 1);
    assert_eq!(summary.needs_review_count, 0);
    assert_eq!(summary.wages_total, Decimal::new(84_200, 0));
    assert_eq!(summary.interest_total, Decimal::new(1_180, 0));
    assert_eq!(summary.dividends_total, Decimal::new(2_410, 0));
    assert_eq!(summary.other_income_total, Decimal::new(6_950, 0));
    assert_eq!(summary.total_income, Decimal::new(94_740, 0));
    assert_eq!(summary.taxable_income, Decimal::new(64_740, 0));
    assert_eq!(summary.withholding_total, Decimal::new(12_450, 0));
    assert_eq!(summary.mortgage_interest_total, Decimal::new(14_200, 0));

    let line_1a = summary
        .prepared_lines
        .iter()
        .find(|line| line.line_code == "1a")
        .expect("Line 1a Wages present");
    assert_eq!(line_1a.source_badge.as_deref(), Some("W-2 · Northwind Co."));
    let line_8 = summary
        .prepared_lines
        .iter()
        .find(|line| line.line_code == "8")
        .expect("Line 8 Other income present");
    assert_eq!(
        line_8.source_badge.as_deref(),
        Some("Schedule 1 · K-1 Ridge LLC")
    );

    assert!(
        summary
            .judgment_calls
            .iter()
            .any(|call| call.id == "call-dependent-eligibility")
    );
    assert!(
        summary
            .judgment_calls
            .iter()
            .any(|call| call.id == "call-home-office")
    );
    assert!(
        summary
            .judgment_calls
            .iter()
            .any(|call| call.id == "call-standard-vs-itemized")
    );
}

#[test]
fn flags_unreadable_or_unclassified_files_without_guessing_and_writes_vault_folders() {
    let dir = tempdir().expect("tempdir");
    let drop_dir = dir.path().join("messy_drop");
    let vault_dir = dir.path().join("vault");
    std::fs::create_dir_all(&drop_dir).expect("create drop dir");

    let w2_path = drop_dir.join("employer_w2.txt");
    std::fs::write(
        &w2_path,
        "Form W-2 2025\nEmployer: Acme Corp\nBox 1 Wages: $50,000.00",
    )
    .expect("write w2");
    let blank_scan = drop_dir.join("blurry_scan.txt");
    std::fs::write(&blank_scan, "   ").expect("write blank scan");

    let layout = WorkspaceLayout::new(&vault_dir);
    let config = FirstPassConfig {
        tax_year: 2025,
        standard_deduction: Decimal::new(15_000, 0),
        has_dependents_in_profile: false,
    };

    let summary = prepare_first_pass_from_paths(&layout, &[w2_path, blank_scan], &config)
        .expect("prepare first pass");

    assert_eq!(summary.needs_review_count, 1);
    assert_eq!(summary.wages_total, Decimal::new(50_000, 0));
    assert!(
        summary
            .judgment_calls
            .iter()
            .any(|call| call.id == "call-manual-doc-review")
    );
    assert!(
        vault_dir
            .join("2025/02_source_docs/income_forms/employer_w2.txt")
            .exists()
    );
    assert!(
        vault_dir
            .join("2025/02_source_docs/unclassified/blurry_scan.txt")
            .exists()
    );
    assert!(
        vault_dir
            .join("2025/03_working/first_pass_return.json")
            .exists()
    );
}
