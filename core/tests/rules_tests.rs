//! Integration tests for annual IRS rule packs, single-hop `common/` inheritance,
//! canonical SHA-256 digests, IRC provision catalog, filing gates, and rule diffs.

mod common;

use std::path::Path;

use levi_core::error::LeviError;
use levi_core::profile::FilingStatus;
use levi_core::rules::{self, SourceCheckStatus, SourceLockEntry, SourcesLock};

#[test]
fn load_2018_through_2026_rule_packs_resolve_baseline_and_split_mileage() {
    let rules_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");

    for (year, joint_deduction, wage_base) in [
        (2018, "24000", "128400"),
        (2019, "24400", "132900"),
        (2020, "24800", "137700"),
        (2021, "25100", "142800"),
        (2022, "25900", "147000"),
        (2023, "27700", "160200"),
    ] {
        let pack = rules::load_rule_pack(&rules_directory, year).expect("load historical pack");
        assert_eq!(pack.tax_year, year);
        assert_eq!(pack.extends.as_deref(), Some("common/federal_baseline"));
        assert_eq!(
            pack.standard_deduction
                .get(&FilingStatus::MarriedFilingJointly)
                .copied(),
            Some(common::dec(joint_deduction))
        );
        assert_eq!(
            pack.self_employment.social_security_wage_base,
            common::dec(wage_base)
        );
        assert_eq!(
            pack.self_employment.net_earnings_factor,
            common::dec("0.9235")
        );
        assert_eq!(pack.schedule_c_lines.len(), 17);
        assert!(pack.payroll_fica.is_some());
        assert_eq!(pack.ordinary_brackets.len(), 5);
        assert!(levi_core::validation::is_valid_sha256_hex(
            &pack.resolved_sha256
        ));
    }

    // 2022 mid-year mileage rate split (Notice 2022-03 / Announcement 2022-13).
    let rules_2022 = rules::load_rule_pack(&rules_directory, 2022).expect("load 2022.json");
    assert_eq!(
        rules_2022
            .mileage_rate_for_date("2022-06-30")
            .expect("first half 2022"),
        common::dec("0.585")
    );
    assert_eq!(
        rules_2022
            .mileage_rate_for_date("2022-07-01")
            .expect("second half 2022"),
        common::dec("0.625")
    );
}

#[test]
fn load_2024_through_2026_rule_packs_and_split_mileage() {
    let rules_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2024 = rules::load_rule_pack(&rules_directory, 2024).expect("load 2024.json");
    assert_eq!(
        rules_2024.standard_mileage_rate_business,
        common::dec("0.67")
    );
    assert_eq!(
        rules_2024
            .standard_deduction
            .get(&FilingStatus::MarriedFilingJointly)
            .copied(),
        Some(common::dec("29200"))
    );

    let rules_2025 = rules::load_rule_pack(&rules_directory, 2025).expect("load 2025.json");
    assert_eq!(
        rules_2025.standard_mileage_rate_business,
        common::dec("0.70")
    );
    assert_eq!(
        rules_2025
            .standard_deduction
            .get(&FilingStatus::MarriedFilingJointly)
            .copied(),
        Some(common::dec("31500"))
    );
    assert_eq!(
        rules_2025.self_employment.social_security_wage_base,
        common::dec("176100")
    );

    let rules_2026 = rules::load_rule_pack(&rules_directory, 2026).expect("load 2026.json");
    assert_eq!(
        rules_2026
            .standard_deduction
            .get(&FilingStatus::MarriedFilingJointly)
            .copied(),
        Some(common::dec("32200"))
    );
    assert_eq!(
        rules_2026.self_employment.social_security_wage_base,
        common::dec("184500")
    );
    // 2026 mid-year mileage rate split (Notice 2026-10 / Announcement 2026-11).
    assert_eq!(
        rules_2026
            .mileage_rate_for_date("2026-06-30")
            .expect("first half 2026"),
        common::dec("0.725")
    );
    assert_eq!(
        rules_2026
            .mileage_rate_for_date("2026-07-01")
            .expect("second half 2026"),
        common::dec("0.76")
    );
    assert!(matches!(
        rules_2026.mileage_rate_for_date("2025-12-31"),
        Err(LeviError::RulePack(_))
    ));
}

#[test]
fn single_hop_extends_rejects_nested_chains_traversal_and_tracks_baseline_hash() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let common_directory = temp_directory.path().join("common");
    std::fs::create_dir_all(&common_directory).expect("create common dir");

    let base_v1 = serde_json::json!({
        "self_employment": {
            "net_earnings_factor": "0.9235",
            "social_security_rate": "0.124",
            "medicare_rate": "0.029"
        },
        "schedule_c_lines": { "27a": "Other expenses" },
        "sources": ["IRC §1401"]
    });
    let base_path = common_directory.join("federal_baseline.json");
    std::fs::write(
        &base_path,
        serde_json::to_string_pretty(&base_v1).expect("serialize base_v1"),
    )
    .expect("write base_v1");

    let year_pack = serde_json::json!({
        "extends": "common/federal_baseline",
        "tax_year": 2026,
        "status": "draft",
        "sources": ["IRS Rev. Proc. 2025-32"],
        "standard_deduction": {
            "single": "16100",
            "married_filing_jointly": "32200",
            "married_filing_separately": "16100",
            "head_of_household": "24150"
        },
        "standard_mileage_rate_business": "0.725",
        "self_employment": { "social_security_wage_base": "184500" }
    });
    std::fs::write(
        temp_directory.path().join("2026.json"),
        serde_json::to_string_pretty(&year_pack).expect("serialize year"),
    )
    .expect("write year");

    let resolved_v1 = rules::load_rule_pack(temp_directory.path(), 2026).expect("load v1");

    // Mutating common baseline changes the dependent year's canonical SHA-256 digest.
    let mut base_v2 = base_v1;
    base_v2["schedule_c_lines"]["18"] = serde_json::Value::String("Office expense".into());
    std::fs::write(
        &base_path,
        serde_json::to_string_pretty(&base_v2).expect("serialize base_v2"),
    )
    .expect("write base_v2");
    let resolved_v2 = rules::load_rule_pack(temp_directory.path(), 2026).expect("load v2");
    assert_ne!(resolved_v1.resolved_sha256, resolved_v2.resolved_sha256);

    // Nested extends must be rejected.
    let nested_base = serde_json::json!({ "extends": "common/other" });
    std::fs::write(
        common_directory.join("nested.json"),
        serde_json::to_string_pretty(&nested_base).expect("serialize nested"),
    )
    .expect("write nested");
    let mut nested_year = year_pack.clone();
    nested_year["extends"] = serde_json::Value::String("common/nested".into());
    std::fs::write(
        temp_directory.path().join("2027.json"),
        serde_json::to_string_pretty(&nested_year).expect("serialize nested year"),
    )
    .expect("write nested year");
    assert!(matches!(
        rules::load_rule_pack(temp_directory.path(), 2027),
        Err(LeviError::RulePack(_))
    ));

    // Path traversal extends must be rejected.
    let mut escaping_year = year_pack;
    escaping_year["extends"] = serde_json::Value::String("../escape".into());
    std::fs::write(
        temp_directory.path().join("2028.json"),
        serde_json::to_string_pretty(&escaping_year).expect("serialize escaping year"),
    )
    .expect("write escaping year");
    assert!(matches!(
        rules::load_rule_pack(temp_directory.path(), 2028),
        Err(LeviError::RulePack(_))
    ));
}

#[test]
fn diff_rule_packs_reports_only_changed_fields_and_irc_catalog_filters_by_year() {
    let rules_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2025 = rules::load_rule_pack(&rules_directory, 2025).expect("load 2025");
    let rules_2026 = rules::load_rule_pack(&rules_directory, 2026).expect("load 2026");

    let changes = rules::diff_rule_packs(&rules_2025, &rules_2026);
    assert!(
        changes
            .iter()
            .any(|change| change.field == "standard_deduction.married_filing_jointly")
    );
    assert!(
        changes
            .iter()
            .any(|change| change.field == "self_employment.social_security_wage_base")
    );
    assert!(
        changes
            .iter()
            .any(|change| change.field == "mileage_rate_periods")
    );
    assert!(
        !changes
            .iter()
            .any(|change| change.field == "self_employment.net_earnings_factor")
    );
    assert!(
        !changes
            .iter()
            .any(|change| change.field.starts_with("schedule_c_lines."))
    );

    // IRC §274(n)(2)(D) temporary 100% restaurant meals applies to 2021–2022 only.
    let provisions_2022 = rules::load_irc_provisions(&rules_directory, 2022).expect("2022 IRC");
    assert!(
        provisions_2022
            .iter()
            .any(|provision| provision.citation == "IRC §274(n)(2)(D)")
    );
    let provisions_2026 = rules::load_irc_provisions(&rules_directory, 2026).expect("2026 IRC");
    assert!(
        !provisions_2026
            .iter()
            .any(|provision| provision.citation == "IRC §274(n)(2)(D)")
    );
    assert!(
        provisions_2026
            .iter()
            .any(|provision| provision.citation == "IRC §162(a)")
    );
}

#[test]
fn filing_gate_blocks_draft_and_allows_final_rule_packs() {
    let rules_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    assert!(matches!(
        rules::load_rule_pack_for_filing(&rules_directory, 2024),
        Err(LeviError::RulePack(_))
    ));
    assert!(matches!(
        rules::load_rule_pack_for_filing(&rules_directory, 2026),
        Err(LeviError::RulePack(_))
    ));

    let temp_directory = tempfile::tempdir().expect("tempdir");
    let final_pack = serde_json::json!({
        "tax_year": 2025,
        "status": "final",
        "sources": ["IRS Notice 2025-5"],
        "standard_deduction": {
            "single": "15750",
            "married_filing_jointly": "31500",
            "married_filing_separately": "15750",
            "head_of_household": "23625"
        },
        "standard_mileage_rate_business": "0.70",
        "self_employment": {
            "net_earnings_factor": "0.9235",
            "social_security_rate": "0.124",
            "medicare_rate": "0.029",
            "social_security_wage_base": "176100"
        },
        "schedule_c_lines": {"27a": "Other expenses"}
    });
    std::fs::write(
        temp_directory.path().join("2025.json"),
        serde_json::to_string_pretty(&final_pack).expect("serialize"),
    )
    .expect("write");

    let loaded =
        rules::load_rule_pack_for_filing(temp_directory.path(), 2025).expect("final allowed");
    assert!(loaded.is_final());
}

#[test]
fn verify_sources_lock_detects_verified_unpinned_missing_and_mismatch() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let content = b"IRS official excerpt";
    std::fs::write(temp_directory.path().join("doc.txt"), content).expect("write doc");
    let actual_hex = levi_core::validation::sha256_hex(content);

    let lock = SourcesLock {
        tax_year: 2026,
        scope: None,
        extends_lock: None,
        resolved_pack_sha256: None,
        sources: vec![
            SourceLockEntry {
                name: "verified".into(),
                url: "https://www.irs.gov/example-1".into(),
                revision_date: "2026-01-01".into(),
                sha256: Some(actual_hex),
                local_path: Some("doc.txt".into()),
            },
            SourceLockEntry {
                name: "unpinned".into(),
                url: "https://www.irs.gov/example-2".into(),
                revision_date: "2026-01-01".into(),
                sha256: None,
                local_path: None,
            },
            SourceLockEntry {
                name: "missing".into(),
                url: "https://www.irs.gov/example-3".into(),
                revision_date: "2026-01-01".into(),
                sha256: Some("0000".repeat(16)),
                local_path: Some("absent.pdf".into()),
            },
            SourceLockEntry {
                name: "mismatch".into(),
                url: "https://www.irs.gov/example-4".into(),
                revision_date: "2026-01-01".into(),
                sha256: Some("ffff".repeat(16)),
                local_path: Some("doc.txt".into()),
            },
        ],
    };

    let checked = rules::verify_sources_lock(&lock, temp_directory.path()).expect("verify lock");
    assert_eq!(checked[0].status, SourceCheckStatus::Verified);
    assert_eq!(checked[1].status, SourceCheckStatus::Unpinned);
    assert_eq!(checked[2].status, SourceCheckStatus::MissingLocal);
    assert!(matches!(
        checked[3].status,
        SourceCheckStatus::HashMismatch { .. }
    ));

    let rules_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let common_lock = rules::load_sources_lock_at(&rules_directory, "common/sources.lock.json")
        .expect("load common lock");
    assert!(
        common_lock
            .sources
            .iter()
            .all(|entry| entry.sha256.is_none())
    );

    for year in 2018..=2026 {
        let repo_lock =
            rules::load_sources_lock(&rules_directory, year).expect("load sources lock");
        assert_eq!(repo_lock.tax_year, year);
        assert_eq!(
            repo_lock.extends_lock.as_deref(),
            Some("common/sources.lock.json")
        );
        assert!(
            repo_lock.sources.len() >= 3,
            "expected at least 3 authoritative sources for {year}"
        );
        assert!(
            repo_lock.sources.iter().all(|entry| entry.sha256.is_none()),
            "lockfile {year} must keep sha256 null until archived locally"
        );
    }
}

#[test]
fn validate_rule_pack_rejects_binary_floats() {
    let bad_json = serde_json::json!({
        "tax_year": 2024,
        "status": "draft",
        "sources": ["IRS Notice 2024-08"],
        "standard_deduction": {
            "single": "14600",
            "married_filing_jointly": "29200",
            "married_filing_separately": "14600",
            "head_of_household": "21900"
        },
        "standard_mileage_rate_business": 0.67,
        "self_employment": {
            "net_earnings_factor": "0.9235",
            "social_security_rate": "0.124",
            "medicare_rate": "0.029",
            "social_security_wage_base": "168600"
        },
        "schedule_c_lines": {"27a": "Other expenses"}
    });
    let validation_result = rules::validate_rule_pack(bad_json.as_object().expect("object"));
    assert!(matches!(validation_result, Err(LeviError::RulePack(_))));
}
