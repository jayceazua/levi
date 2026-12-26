//! Integration tests for `core/src/audit_trail.rs`.

use levi_core::audit_trail::{self, AuditEvent, ReturnStatus, SignOffRole};
use levi_core::error::LeviError;

#[test]
fn enforces_reviewed_before_approved_and_invalidates_on_hash_change() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let log = temp_directory.path().join("audit_log.jsonl");
    let hash_v1 = audit_trail::sha256_hex(b"binder-inputs-v1");
    let hash_v2 = audit_trail::sha256_hex(b"binder-inputs-v2");

    // Skipping Reviewed -> Approved is rejected.
    let bad = AuditEvent {
        timestamp: "2026-04-01T12:00:00Z".into(),
        tax_year: 2025,
        actor: "Taxpayer".into(),
        role: SignOffRole::TaxpayerSelf,
        status: ReturnStatus::Approved,
        input_sha256: hash_v1.clone(),
        note: None,
    };
    assert!(matches!(
        audit_trail::record_sign_off(&log, &bad),
        Err(LeviError::AuditTrail(_))
    ));

    let reviewed = AuditEvent {
        status: ReturnStatus::Reviewed,
        role: SignOffRole::Preparer,
        note: Some("All receipts tied".into()),
        ..bad.clone()
    };
    audit_trail::record_sign_off(&log, &reviewed).expect("review");

    let approved = AuditEvent {
        status: ReturnStatus::Approved,
        role: SignOffRole::CpaEa,
        note: Some("Ready to file".into()),
        ..bad
    };
    let events = audit_trail::record_sign_off(&log, &approved).expect("approve");
    assert_eq!(events.len(), 2);
    assert_eq!(
        audit_trail::effective_status(&events, &hash_v1),
        ReturnStatus::Approved
    );
    // Changing any binder input invalidates approval back to Draft.
    assert_eq!(
        audit_trail::effective_status(&events, &hash_v2),
        ReturnStatus::Draft
    );
}

#[test]
fn rejects_non_hex_sha256_digests() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let log = temp_directory.path().join("audit_log.jsonl");
    let event = AuditEvent {
        timestamp: "2026-04-01T12:00:00Z".into(),
        tax_year: 2025,
        actor: "Taxpayer".into(),
        role: SignOffRole::TaxpayerSelf,
        status: ReturnStatus::Reviewed,
        input_sha256: "z".repeat(64),
        note: None,
    };
    assert!(matches!(
        audit_trail::record_sign_off(&log, &event),
        Err(LeviError::AuditTrail(_))
    ));
}
