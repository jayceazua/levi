//! Integration tests for editable local classifier memory.

use std::collections::BTreeSet;

use levi_core::classifier_memory;
use levi_core::privacy::PrivacyMode;
use levi_core::profile::{FilingStatus, LifestyleItem, UserProfile};
use tempfile::tempdir;

fn sample_profile() -> UserProfile {
    UserProfile {
        schema_version: 1,
        filing_status: FilingStatus::Single,
        has_dependents: false,
        lifestyle_items: BTreeSet::from([LifestyleItem::Crypto]),
        mailing_address: None,
        vehicle_standard_mileage: true,
        ..UserProfile::default()
    }
}

#[test]
fn ensure_memory_preserves_existing_user_edits() {
    let temp_directory = tempdir().expect("tempdir");
    let memory_path = temp_directory.path().join("classifier_data.md");
    let profile = sample_profile();

    classifier_memory::ensure_classifier_memory(&memory_path, &profile).expect("create template");
    let generated = std::fs::read_to_string(&memory_path).expect("read template");
    assert!(generated.contains("Standard mileage rate"));
    assert!(generated.contains("own-wallet transfers"));

    let custom = "# Custom\n- Keep my rule.\n";
    std::fs::write(&memory_path, custom).expect("write custom");
    classifier_memory::ensure_classifier_memory(&memory_path, &profile).expect("preserve custom");
    assert_eq!(std::fs::read_to_string(&memory_path).expect("read"), custom);
}

#[test]
fn memory_context_scrubs_redacted_mode_and_suppresses_aggregates() {
    let temp_directory = tempdir().expect("tempdir");
    let memory_path = temp_directory.path().join("classifier_data.md");
    std::fs::write(
        &memory_path,
        "- Bill bob@example.com or 123-45-6789\n- Exclude fuel when standard mileage applies\n",
    )
    .expect("write sample");

    let redacted = classifier_memory::build_memory_context(
        &memory_path,
        PrivacyMode::RedactedMerchantLookup,
        2000,
    )
    .expect("redacted context");
    assert!(!redacted.contains("bob@example.com"));
    assert!(!redacted.contains("123-45-6789"));
    assert!(redacted.contains("[REDACTED_EMAIL]"));

    let aggregates_context = classifier_memory::build_memory_context(
        &memory_path,
        PrivacyMode::AggregatesOnlyStrategy,
        2000,
    )
    .expect("aggregates context");
    assert_eq!(aggregates_context, "");
}
