//! Integration tests for the PII privacy firewall and allowlists.

mod common;

use std::collections::BTreeMap;

use levi_core::error::LeviError;
use levi_core::privacy::{self, PrivacyMode};

#[test]
fn scrub_text_redacts_adversarial_pii_patterns() {
    let cases = [
        ("SSN dashed 123-45-6789", "123-45-6789"),
        ("SSN spaced 123 45 6789 vendor", "123 45 6789"),
        ("EIN 12-3456789 debit", "12-3456789"),
        ("Email user@example.org", "user@example.org"),
        ("Phone (555) 234-5678", "234-5678"),
        ("Card 4111 2222 3333 4444", "4111 2222 3333 4444"),
        ("Routing 123456789 acct 987654321098", "987654321098"),
        ("Street 742 Evergreen Terrace Apt 12", "742 Evergreen"),
    ];
    for (raw, secret) in cases {
        let scrubbed = privacy::scrub_text(raw, None);
        assert!(!scrubbed.contains(secret), "leaked {secret} in {scrubbed}");
    }
}

#[test]
fn merchant_lookup_blocked_in_air_gapped_and_aggregates_modes() {
    assert!(matches!(
        privacy::build_merchant_lookup_payload("TEST", PrivacyMode::AirGappedLocal, None),
        Err(LeviError::PrivacyViolation(_))
    ));
    assert!(matches!(
        privacy::build_merchant_lookup_payload("TEST", PrivacyMode::AggregatesOnlyStrategy, None),
        Err(LeviError::PrivacyViolation(_))
    ));
}

#[test]
fn aggregates_payload_blocks_air_gapped_and_validates_totals() {
    let mut totals = BTreeMap::new();
    totals.insert("Meals".into(), common::dec("6000.00"));
    assert!(matches!(
        privacy::build_aggregates_payload(2024, &totals, PrivacyMode::AirGappedLocal),
        Err(LeviError::PrivacyViolation(_))
    ));
    let payload =
        privacy::build_aggregates_payload(2024, &totals, PrivacyMode::AggregatesOnlyStrategy)
            .expect("valid aggregates payload");
    assert_eq!(
        payload.category_totals.get("Meals").map(String::as_str),
        Some("6000.00")
    );
}
