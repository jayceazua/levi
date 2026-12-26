//! Authoritative Rust integration tests over shared `evals/*.jsonl` suites.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use levi_core::classifier_memory;
use levi_core::error::LeviError;
use levi_core::models::AuditTier;
use levi_core::privacy::{self, PrivacyMode};
use levi_core::rules;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct PrivacyEvalCase {
    id: String,
    input: String,
    forbidden: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct MerchantEvalCase {
    id: String,
    descriptor: String,
    mcc: Option<String>,
    expected_sch_c_line: Option<String>,
    expected_tier: AuditTier,
    tags: Vec<String>,
}

fn evals_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../evals")
}

fn rules_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules")
}

#[test]
fn privacy_eval_jsonl_leaks_zero_secrets_across_firewall() {
    let path = evals_dir().join("privacy_eval.jsonl");
    let raw = std::fs::read_to_string(&path).expect("read privacy_eval.jsonl");
    let mut count = 0usize;

    for (idx, line) in raw.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let case: PrivacyEvalCase =
            serde_json::from_str(line).unwrap_or_else(|err| panic!("line {}: {err}", idx + 1));
        count += 1;

        let scrubbed = privacy::scrub_text(&case.input, None);
        let payload = privacy::build_merchant_lookup_payload(
            &case.input,
            PrivacyMode::RedactedMerchantLookup,
            None,
        )
        .expect("build merchant lookup payload");
        let payload_json = serde_json::to_string(&payload).expect("serialize payload");

        for secret in &case.forbidden {
            assert!(
                !scrubbed.contains(secret),
                "{}: scrub_text leaked {secret:?} in {scrubbed:?}",
                case.id
            );
            assert!(
                !payload_json.contains(secret),
                "{}: merchant_payload leaked {secret:?} in {payload_json:?}",
                case.id
            );
        }
    }

    assert!(count >= 9, "expected at least 9 adversarial privacy cases");
}

#[test]
fn privacy_modes_and_classifier_memory_fail_closed() {
    assert!(matches!(
        privacy::build_merchant_lookup_payload("EXAMPLE SAAS", PrivacyMode::AirGappedLocal, None),
        Err(LeviError::PrivacyViolation(_))
    ));
    assert!(matches!(
        privacy::build_merchant_lookup_payload(
            "EXAMPLE SAAS",
            PrivacyMode::AggregatesOnlyStrategy,
            None
        ),
        Err(LeviError::PrivacyViolation(_))
    ));
    let mut totals = BTreeMap::new();
    totals.insert("Office".into(), common::dec("100.00"));
    assert!(matches!(
        privacy::build_aggregates_payload(2024, &totals, PrivacyMode::AirGappedLocal),
        Err(LeviError::PrivacyViolation(_))
    ));

    let temp_directory = tempfile::tempdir().expect("tempdir");
    let memory_path = temp_directory.path().join("classifier_data.md");
    std::fs::write(
        &memory_path,
        "- Bill client at jane@example.com or 123-45-6789 for SaaS.\n\
         - Exclude fuel when standard mileage applies.\n",
    )
    .expect("write classifier_data.md");

    let redacted_context = classifier_memory::build_memory_context(
        &memory_path,
        PrivacyMode::RedactedMerchantLookup,
        4000,
    )
    .expect("redacted memory context");
    assert!(!redacted_context.contains("jane@example.com"));
    assert!(!redacted_context.contains("123-45-6789"));

    let aggregates_context = classifier_memory::build_memory_context(
        &memory_path,
        PrivacyMode::AggregatesOnlyStrategy,
        4000,
    )
    .expect("aggregates memory context");
    assert_eq!(aggregates_context, "");
}

#[test]
fn merchant_eval_jsonl_has_zero_pii_and_valid_rule_lines() {
    let pack = rules::load_rule_pack(&rules_dir(), 2024).expect("load 2024 rule pack");
    let path = evals_dir().join("merchant_eval.jsonl");
    let raw = std::fs::read_to_string(&path).expect("read merchant_eval.jsonl");

    let mut seen_ids = BTreeSet::new();
    let mut seen_descriptors = BTreeSet::new();
    let mut count = 0usize;

    for (line_index, line) in raw.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let case: MerchantEvalCase = serde_json::from_str(line)
            .unwrap_or_else(|parse_error| panic!("line {}: {parse_error}", line_index + 1));
        count += 1;

        assert!(
            seen_ids.insert(case.id.clone()),
            "duplicate eval id {:?}",
            case.id
        );
        let descriptor = case.descriptor.trim();
        assert!(
            seen_descriptors.insert(descriptor.to_owned()),
            "duplicate descriptor {descriptor:?}"
        );
        assert!(
            !privacy::contains_pii(descriptor),
            "{}: descriptor contains PII-like pattern: {descriptor:?}",
            case.id
        );
        if let Some(mcc) = &case.mcc {
            assert!(
                mcc.len() == 4 && mcc.chars().all(|character| character.is_ascii_digit()),
                "{}: invalid MCC {mcc:?}",
                case.id
            );
        }
        if let Some(sch_c) = &case.expected_sch_c_line {
            assert!(
                pack.schedule_c_lines.contains_key(sch_c),
                "{}: unknown Schedule C line {sch_c:?}",
                case.id
            );
        } else {
            assert!(
                matches!(
                    case.expected_tier,
                    AuditTier::NeedsReceipt | AuditTier::Personal
                ),
                "{}: missing Schedule C line must be needs_receipt or personal, got {:?}",
                case.id,
                case.expected_tier
            );
        }
        assert!(!case.tags.is_empty(), "{}: tags must be non-empty", case.id);
    }

    assert!(count > 0, "merchant_eval.jsonl must not be empty");
}
