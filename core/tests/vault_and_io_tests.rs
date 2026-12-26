//! Integration tests for Wave 3 local storage artifacts: `network_log`,
//! `merchant_cache`, `pii_vault`, `workbook_export`, and IRS transcript parsing.

use std::collections::BTreeMap;
use std::str::FromStr;

use levi_core::ingest::ingest_and_reconcile;
use levi_core::merchant_cache::{
    CachedMerchantEntry, list_merchant_entries, lookup_merchant_entry, upsert_merchant_entry,
};
use levi_core::models::Transaction;
use levi_core::network_log::{NetworkLogEntry, append_network_log, summarize_network_log};
use levi_core::pii_vault::{
    PiiVaultData, decrypt_vault, decrypt_vault_with_key, derive_vault_key, encrypt_vault,
    load_encrypted_vault, save_encrypted_vault,
};
use levi_core::transcript::parse_irs_transcript_text;
use levi_core::workbook_export::{write_audit_workbook, write_tax_summary_csv};
use rust_decimal::Decimal;

fn temp_test_dir(label: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "levi_io_test_{label}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).expect("create temp dir");
    directory
}

#[test]
fn network_log_appends_and_summarizes_outbound_bytes() {
    let temporary_directory = temp_test_dir("netlog");
    let log_path = temporary_directory.join("network_log.jsonl");
    let empty_summary = summarize_network_log(&log_path).expect("missing log defaults to zero");
    assert_eq!(empty_summary.total_bytes_sent, 0);
    assert_eq!(empty_summary.request_count, 0);

    append_network_log(
        &log_path,
        &NetworkLogEntry {
            timestamp: "2026-12-22T00:00:00Z".into(),
            privacy_mode: "redacted_merchant_lookup".into(),
            provider: "ollama_local".into(),
            endpoint_host: "127.0.0.1".into(),
            bytes_sent: 128,
            payload_sha256: "abc123".into(),
        },
    )
    .expect("append entry 1");
    append_network_log(
        &log_path,
        &NetworkLogEntry {
            timestamp: "2026-12-22T00:01:00Z".into(),
            privacy_mode: "redacted_merchant_lookup".into(),
            provider: "ollama_local".into(),
            endpoint_host: "127.0.0.1".into(),
            bytes_sent: 256,
            payload_sha256: "def456".into(),
        },
    )
    .expect("append entry 2");

    let summary = summarize_network_log(&log_path).expect("summarize log");
    assert_eq!(summary.total_bytes_sent, 384);
    assert_eq!(summary.request_count, 2);
    assert_eq!(summary.recent_entries.len(), 2);
    let _ = std::fs::remove_dir_all(&temporary_directory);
}

#[test]
fn merchant_cache_upserts_normalizes_and_lists_entries() {
    let temporary_directory = temp_test_dir("mcache");
    let db_path = temporary_directory.join("merchant_cache.sqlite");
    assert!(
        lookup_merchant_entry(&db_path, "acme cloud")
            .expect("lookup missing")
            .is_none()
    );

    upsert_merchant_entry(
        &db_path,
        &CachedMerchantEntry {
            normalized_merchant: "  acme   cloud  ".into(),
            mcc: Some("7372".into()),
            category: "Schedule C Line 27a".into(),
            audit_tier: "conservative_tier_a".into(),
            source_layer: "user_override".into(),
            updated_at: "2026-12-22T00:00:00Z".into(),
        },
    )
    .expect("upsert merchant");

    let found = lookup_merchant_entry(&db_path, "ACME CLOUD")
        .expect("lookup existing")
        .expect("entry present");
    assert_eq!(found.normalized_merchant, "ACME CLOUD");
    assert_eq!(found.mcc.as_deref(), Some("7372"));
    assert_eq!(list_merchant_entries(&db_path, 10).expect("list").len(), 1);
    let _ = std::fs::remove_dir_all(&temporary_directory);
}

#[test]
fn pii_vault_encrypts_portably_and_rejects_wrong_passphrase() {
    let temporary_directory = temp_test_dir("vault");
    let vault_path = temporary_directory.join("pii_vault.enc");
    let payload = PiiVaultData {
        legal_name: Some("Alex Demo".into()),
        ssn_or_itin: Some("123-45-6789".into()),
        ein: None,
        street_address: Some("123 Main St".into()),
        apt_unit: Some("Apt 4B".into()),
        city_state_zip: Some("Austin, TX 78701".into()),
        routing_number: Some("111000025".into()),
        account_number: Some("000123456789".into()),
    };

    save_encrypted_vault(&vault_path, &payload, "correct-horse-battery-staple")
        .expect("save encrypted vault");
    let raw_disk = std::fs::read_to_string(&vault_path).expect("read disk envelope");
    assert!(!raw_disk.contains("123-45-6789"));
    assert!(!raw_disk.contains("Alex Demo"));

    let restored =
        load_encrypted_vault(&vault_path, "correct-horse-battery-staple").expect("decrypt vault");
    assert_eq!(restored, payload);
    assert!(load_encrypted_vault(&vault_path, "wrong-passphrase").is_err());

    let envelope = encrypt_vault(&payload, "device-key-test").expect("encrypt");
    let salt_bytes = {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD
            .decode(&envelope.salt_b64)
            .expect("decode salt")
    };
    let derived_key = derive_vault_key("device-key-test", &salt_bytes).expect("derive key");
    assert_eq!(
        decrypt_vault_with_key(&envelope, &derived_key).expect("pre-derived decrypt"),
        payload
    );
    assert!(decrypt_vault(&envelope, "nope").is_err());
    let _ = std::fs::remove_dir_all(&temporary_directory);
}

#[test]
fn workbook_export_writes_valid_xlsx_and_summary_csv() {
    let temporary_directory = temp_test_dir("xlsx");
    let report = ingest_and_reconcile(
        Decimal::from_str("1000.00").expect("dec"),
        Decimal::from_str("950.00").expect("dec"),
        vec![Transaction {
            posted_date: "2024-04-01".into(),
            raw_description: "CLOUD HOSTING".into(),
            amount: Decimal::from_str("-50.00").expect("dec"),
            source_file: "apr.csv".into(),
            source_page: None,
            source_line: Some(2),
            mcc: Some("7372".into()),
        }],
    );
    let categories = BTreeMap::from([(
        "Schedule C Line 27a".to_owned(),
        Decimal::from_str("50.00").expect("dec"),
    )]);

    let xlsx_path = temporary_directory.join("Books_Workbook.xlsx");
    write_audit_workbook(&xlsx_path, 2024, &report, &categories).expect("write xlsx");
    let bytes = std::fs::read(&xlsx_path).expect("read xlsx");
    assert!(bytes.starts_with(b"PK"));

    let csv_path = temporary_directory.join("Tax_Summary.csv");
    write_tax_summary_csv(&csv_path, 2024, &categories, "verified_ledger").expect("write csv");
    let csv_text = std::fs::read_to_string(&csv_path).expect("read csv");
    assert!(csv_text.contains("tax_year,category,total_amount,source_basis,note"));
    assert!(csv_text.contains("Schedule C Line 27a,50.00"));
    let _ = std::fs::remove_dir_all(&temporary_directory);
}

#[test]
fn irs_transcript_parser_extracts_summary_and_year_snapshot() {
    let sample_transcript = "\
Form 1040 Return Transcript
Tax Period Ending: Dec. 31, 2023
Filing Status: Married Filing Jointly
Adjusted Gross Income: $142,500.00
Taxable Income: $114,800.00
Total Tax: $15,612.00
Total Payments: $18,400.00
150 Tax return filed 15,612.00
806 W-2 or 1099 withholding -18,400.00
846 Refund issued 2,788.00
";
    let parsed = parse_irs_transcript_text(sample_transcript).expect("parse transcript");
    assert_eq!(parsed.tax_year, 2023);
    assert_eq!(
        parsed.filing_status.as_deref(),
        Some("Married Filing Jointly")
    );
    assert_eq!(
        parsed.adjusted_gross_income,
        Some(Decimal::from_str("142500.00").expect("dec"))
    );
    assert_eq!(parsed.transaction_codes.len(), 3);
    let snapshot = parsed.to_year_snapshot();
    assert_eq!(snapshot.tax_year, 2023);
    assert!(snapshot.income_forms.contains("IRS_TC806_WITHHOLDING"));
}
