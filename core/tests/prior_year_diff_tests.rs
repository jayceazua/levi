//! Integration tests for `core/src/prior_year_diff.rs` (`FR-8`).

mod common;

use std::collections::{BTreeMap, BTreeSet};

use levi_core::error::LeviError;
use levi_core::prior_year_diff::{self, DiffThresholds, DriftKind, DriftSeverity, YearSnapshot};
use levi_core::profile::MailingAddress;

fn base_snapshot(year: i32) -> YearSnapshot {
    YearSnapshot {
        tax_year: year,
        mailing_address: Some(MailingAddress {
            street: "742 Evergreen Terrace".into(),
            apt_unit: None,
            city: "Springfield".into(),
            state: "OR".into(),
            postal_code: "97401".into(),
        }),
        domicile_state: Some("OR".into()),
        residence_state: Some("OR".into()),
        routing_last4: Some("1234".into()),
        account_last4: Some("9876".into()),
        income_forms: BTreeSet::from(["W-2:acme-corp".into(), "1099-INT:first-bank".into()]),
        category_totals: BTreeMap::from([
            ("Sch C · Hosting".into(), common::dec("1000.00")),
            ("Sch C · Supplies".into(), common::dec("400.00")),
        ]),
        merchant_totals: BTreeMap::from([("Acme Cloud Hosting".into(), common::dec("1000.00"))]),
        schedule_l_ending: Some(common::dec("50000.00")),
        schedule_l_beginning: Some(common::dec("45000.00")),
        carryforwards_in: BTreeMap::new(),
        carryforwards_out: BTreeMap::from([("qbi_loss".into(), common::dec("-3200.00"))]),
    }
}

#[test]
fn detects_rollover_address_apt_bank_and_continuity_breaks() {
    let prior = base_snapshot(2023);
    let mut current = base_snapshot(2024);
    current.mailing_address = Some(MailingAddress {
        street: "742 Evergreen Terrace".into(),
        apt_unit: Some("4B".into()),
        city: "Springfield".into(),
        state: "OR".into(),
        postal_code: "97401".into(),
    });
    current.account_last4 = Some("4321".into());
    current.schedule_l_beginning = Some(common::dec("49500.00"));
    current.carryforwards_in = BTreeMap::new(); // dropped qbi_loss

    let report =
        prior_year_diff::compare_years(&prior, &current, DiffThresholds::default()).expect("diff");
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::AptUnitChanged && finding.severity == DriftSeverity::Critical
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::BankAccountChanged && finding.severity == DriftSeverity::Critical
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::ScheduleLBeginningMismatch
            && finding.delta == Some(common::dec("-500.00"))
    }));
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == DriftKind::CarryforwardMismatch)
    );
}

#[test]
fn detects_missing_forms_and_material_category_and_merchant_drift() {
    let prior = base_snapshot(2023);
    let mut current = base_snapshot(2024);
    current.income_forms = BTreeSet::from(["W-2:acme-corp".into(), "1099-NEC:client-z".into()]);
    current.category_totals = BTreeMap::from([
        ("Sch C · Hosting".into(), common::dec("1500.00")), // +$500, +50% -> flagged
        ("Sch C · Supplies".into(), common::dec("450.00")), // +$50 -> below $250
    ]);
    current.merchant_totals = BTreeMap::from([
        ("Acme Cloud Hosting".into(), common::dec("1000.00")),
        ("Harbor Legal Counsel".into(), common::dec("1250.00")),
    ]);
    current.schedule_l_beginning = Some(common::dec("50000.00"));
    current.carryforwards_in = BTreeMap::from([("qbi_loss".into(), common::dec("-3200.00"))]);

    let report =
        prior_year_diff::compare_years(&prior, &current, DiffThresholds::default()).expect("diff");
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::MissingIncomeForm && finding.key == "1099-INT:first-bank"
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::NewIncomeForm && finding.key == "1099-NEC:client-z"
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::CategoryVariance
            && finding.key == "Sch C · Hosting"
            && finding.delta == Some(common::dec("500.00"))
    }));
    assert!(
        !report
            .findings
            .iter()
            .any(|finding| finding.key == "Sch C · Supplies")
    );
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::NewMerchant && finding.key == "Harbor Legal Counsel"
    }));
}

#[test]
fn rejects_inverted_years_and_negative_thresholds() {
    let p24 = base_snapshot(2024);
    let p23 = base_snapshot(2023);
    assert!(matches!(
        prior_year_diff::compare_years(&p24, &p23, DiffThresholds::default()),
        Err(LeviError::PriorYearDiff(_))
    ));
    let bad = DiffThresholds {
        min_dollar_delta: common::dec("-1"),
        min_pct_delta: common::dec("0.25"),
    };
    assert!(matches!(
        prior_year_diff::compare_years(&p23, &p24, bad),
        Err(LeviError::PriorYearDiff(_))
    ));
}

#[test]
fn residency_override_and_change_detected_without_mailing_address() {
    let mut prior = base_snapshot(2023);
    prior.mailing_address = None;
    prior.domicile_state = Some("CA".into());
    prior.residence_state = Some("CA".into());

    let mut current = base_snapshot(2024);
    current.mailing_address = None;
    current.domicile_state = Some("TX".into());
    current.residence_state = Some("WA".into());

    let report =
        prior_year_diff::compare_years(&prior, &current, DiffThresholds::default()).expect("diff");
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::StateOverrideActive && finding.severity == DriftSeverity::Warning
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.kind == DriftKind::ResidenceStateChanged
            && finding.severity == DriftSeverity::Critical
    }));
}
