//! Integration tests for user profiles and atomic workspace IO.

use std::collections::BTreeSet;

use levi_core::error::LeviError;
use levi_core::profile::{
    self, FilingStatus, LifestyleItem, MailingAddress, UserProfile, WorkspaceLayout,
};
use tempfile::tempdir;

#[test]
fn mailing_address_normalizes_state_and_isolates_apt_unit() {
    let addr = MailingAddress::new(
        "100 Market St",
        "Denver",
        "co",
        "80202",
        Some(" 4B ".into()),
    )
    .expect("valid address");
    assert_eq!(addr.state, "CO");
    assert_eq!(addr.apt_unit.as_deref(), Some("4B"));

    let invalid = MailingAddress::new("1 Main St", "Austin", "Texas", "78701", None);
    assert!(matches!(invalid, Err(LeviError::Profile(_))));
}

#[test]
fn profile_roundtrip_atomic_write_and_scope_warnings() {
    let temp_directory = tempdir().expect("tempdir");
    let layout = WorkspaceLayout::new(temp_directory.path().join("my_taxes"));
    layout.ensure_dirs(2024).expect("ensure_dirs");

    let addr = MailingAddress::new("100 Market St", "Denver", "CO", "80202", Some("4B".into()))
        .expect("valid address");
    let user_profile = UserProfile {
        schema_version: 1,
        filing_status: FilingStatus::MarriedFilingJointly,
        has_dependents: true,
        lifestyle_items: BTreeSet::from([
            LifestyleItem::ScheduleC,
            LifestyleItem::Crypto,
            LifestyleItem::EntityCorpPartnership,
        ]),
        mailing_address: Some(addr),
        vehicle_standard_mileage: true,
        ..UserProfile::default()
    };

    profile::save_profile(&layout, &user_profile).expect("save_profile");
    assert_eq!(
        profile::load_profile(&layout).expect("load_profile"),
        user_profile
    );
    assert_eq!(user_profile.scope_warnings().len(), 2);
}

#[test]
fn residency_override_validates_and_separates_prior_year_state() {
    let mut profile = UserProfile {
        domicile_state: Some("wa".into()),
        prior_year_residence_state: Some("ca".into()),
        prior_year_residence_override_note: Some("Moved from CA to WA in 2024".into()),
        move_date: Some("2024-06-01".into()),
        ..UserProfile::default()
    };
    profile
        .validate_residency_states()
        .expect("valid state codes");
    assert_eq!(profile.domicile_state.as_deref(), Some("WA"));
    assert_eq!(profile.prior_year_residence_state.as_deref(), Some("CA"));
    assert_eq!(
        profile.effective_residence_state_for_year(2023, 2024),
        Some("CA")
    );
    assert_eq!(
        profile.effective_residence_state_for_year(2024, 2024),
        Some("WA")
    );

    let mut invalid = UserProfile {
        prior_year_residence_state: Some("California".into()),
        ..UserProfile::default()
    };
    assert!(matches!(
        invalid.validate_residency_states(),
        Err(LeviError::Profile(_))
    ));
}
