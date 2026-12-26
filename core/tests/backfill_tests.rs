//! Integration tests for anytime multi-year backfill planning, read-only commit, and live vault scanning.

use std::fs;

use levi_core::backfill::{
    ConfirmedBackfillItem, VaultCoverageStatus, commit_backfill_import, plan_backfill_import,
    scan_vault_years,
};
use levi_core::pdf_intake::{DocumentKind, detect_document_tax_year};
use levi_core::profile::WorkspaceLayout;
use tempfile::tempdir;

#[test]
fn backfill_plans_commits_dedupes_and_scans_only_uploaded_years() {
    let vault_temp = tempdir().expect("vault tempdir");
    let drop_temp = tempdir().expect("drop tempdir");
    let layout = WorkspaceLayout::new(vault_temp.path());

    // Brand-new vault has zero dummy years.
    assert_eq!(scan_vault_years(&layout).expect("scan empty").len(), 0);

    let filed_2022 = drop_temp.path().join("2022_Form_1040_Filed.txt");
    fs::write(
        &filed_2022,
        "Form 1040 (2022) U.S. Individual Income Tax Return\nSchedule C Profit or Loss From Business",
    )
    .expect("write 2022 1040");

    let transcript_2023 = drop_temp.path().join("IRS_Account_Transcript_2023.txt");
    fs::write(
        &transcript_2023,
        "IRS Account Transcript\nTax Period Ending: Dec. 31, 2023\nADJUSTED GROSS INCOME: 142500.00\nTAXABLE INCOME: 114800.00\n150 Tax return filed 19200.00\n806 W-2 or 1099 withholding -22100.00\n",
    )
    .expect("write 2023 transcript");

    let books_2023 = drop_temp.path().join("2023_Books_Expenses.csv");
    fs::write(
        &books_2023,
        "Date,Merchant,Category,deductible_amount\n2023-05-01,AWS,Hosting,-120.00\n",
    )
    .expect("write 2023 books");

    let plan =
        plan_backfill_import(&layout, &[drop_temp.path().to_path_buf()]).expect("plan backfill");
    assert_eq!(plan.len(), 3);

    let filed_item = plan
        .iter()
        .find(|item| item.filename == "2022_Form_1040_Filed.txt")
        .expect("filed item");
    assert_eq!(filed_item.kind, DocumentKind::FiledReturn);
    assert_eq!(filed_item.detected_tax_year, Some(2022));

    let transcript_item = plan
        .iter()
        .find(|item| item.filename == "IRS_Account_Transcript_2023.txt")
        .expect("transcript item");
    assert_eq!(transcript_item.kind, DocumentKind::PriorYearOrTranscript);
    assert_eq!(transcript_item.detected_tax_year, Some(2023));

    let books_item = plan
        .iter()
        .find(|item| item.filename == "2023_Books_Expenses.csv")
        .expect("books item");
    assert_eq!(books_item.kind, DocumentKind::BookkeepingWorkbook);
    assert_eq!(books_item.detected_tax_year, Some(2023));

    let confirmed: Vec<ConfirmedBackfillItem> = plan
        .iter()
        .map(|item| ConfirmedBackfillItem {
            source_path: item.source_path.clone(),
            tax_year: item.detected_tax_year.expect("detected year"),
            kind: item.kind,
        })
        .collect();

    let summary = commit_backfill_import(&layout, &confirmed).expect("commit backfill");
    assert_eq!(summary.files_copied, 3);
    assert_eq!(summary.duplicates_skipped, 0);
    assert_eq!(summary.transcripts_parsed, 1);
    assert_eq!(summary.years_touched, vec![2022, 2023]);

    // Originals remain untouched (read-only copy semantics).
    assert!(filed_2022.is_file());
    assert!(transcript_2023.is_file());

    // Second commit of exact same files skips all 3 as duplicates.
    let second = commit_backfill_import(&layout, &confirmed).expect("second commit");
    assert_eq!(second.files_copied, 0);
    assert_eq!(second.duplicates_skipped, 3);

    // Live scan returns ONLY uploaded years (2022 and 2023), never fabricated years.
    let vault_records = scan_vault_years(&layout).expect("scan populated");
    assert_eq!(vault_records.len(), 2);
    assert_eq!(vault_records[0].year, 2022);
    assert_eq!(
        vault_records[0].return_status,
        VaultCoverageStatus::Complete
    );
    assert_eq!(vault_records[1].year, 2023);
    assert_eq!(vault_records[1].books_status, VaultCoverageStatus::Complete);
    assert_eq!(
        vault_records[1].transcript_status,
        VaultCoverageStatus::Complete
    );
}

#[test]
fn detects_ambiguous_years_as_none_instead_of_guessing() {
    assert_eq!(
        detect_document_tax_year("notes.txt", "Compared 2022 and 2023 expenses"),
        None
    );
    assert_eq!(
        detect_document_tax_year("W2_2024.pdf", "Wage and Tax Statement"),
        Some(2024)
    );
    assert_eq!(
        detect_document_tax_year("2012_Form_1040.pdf", "Form 1040 (2012) Individual Return"),
        Some(2012)
    );
}

#[test]
fn supports_historical_pre_2018_tax_years_in_vault_and_backfill() {
    let vault_temp = tempdir().expect("vault tempdir");
    let drop_temp = tempdir().expect("drop tempdir");
    let layout = WorkspaceLayout::new(vault_temp.path());

    let filed_2011 = drop_temp.path().join("2011_Form_1040_Filed.txt");
    fs::write(
        &filed_2011,
        "Form 1040 (2011) U.S. Individual Income Tax Return",
    )
    .expect("write 2011 1040");

    let plan = plan_backfill_import(&layout, &[drop_temp.path().to_path_buf()]).expect("plan 2011");
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].detected_tax_year, Some(2011));

    let summary = commit_backfill_import(
        &layout,
        &[ConfirmedBackfillItem {
            source_path: plan[0].source_path.clone(),
            tax_year: 2011,
            kind: plan[0].kind,
        }],
    )
    .expect("commit 2011");
    assert_eq!(summary.years_touched, vec![2011]);

    let scanned = scan_vault_years(&layout).expect("scan 2011");
    assert_eq!(scanned.len(), 1);
    assert_eq!(scanned[0].year, 2011);
}
