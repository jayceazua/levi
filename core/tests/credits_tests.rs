//! Integration tests for Non-Pro credit evaluators, dependent tests, HOH home cost,
//! tie-breakers, and the inclusive $400 self-employment threshold.

use std::path::Path;

use levi_core::credits::{
    ChildTaxCreditInput, EducationCreditInput, EitcInput, TieBreakerClaimant,
    build_non_pro_credits_report, eitc_table_band, evaluate_child_tax_credit, evaluate_dependent,
    evaluate_education_credits, evaluate_eitc, evaluate_head_of_household_home_cost,
    nights_in_tax_year, requires_self_employment_filing, resolve_child_tie_breaker,
};
use levi_core::profile::{
    DependentProfile, FilingStatus, HomeCostSummary, PriorDisallowanceFlags, TinKind, UserProfile,
};
use levi_core::rules;
use rust_decimal::Decimal;

fn dec(value: &str) -> Decimal {
    value
        .parse::<Decimal>()
        .expect("valid decimal test literal")
}

#[test]
fn loads_ty_2025_and_2026_credit_and_dependent_rules() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2025 = rules::load_rule_pack(&rules_dir, 2025).expect("load 2025 rules");
    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026 rules");

    assert_eq!(
        rules_2025.standard_deduction[&FilingStatus::QualifyingSurvivingSpouse],
        rules_2025.standard_deduction[&FilingStatus::MarriedFilingJointly]
    );
    assert_eq!(
        rules_2026.standard_deduction[&FilingStatus::QualifyingSurvivingSpouse],
        dec("32200")
    );

    let credits_2025 = rules_2025.credits.as_ref().expect("2025 credits");
    let credits_2026 = rules_2026.credits.as_ref().expect("2026 credits");
    assert_eq!(credits_2025.eitc.investment_income_limit, dec("11950"));
    assert_eq!(credits_2026.eitc.investment_income_limit, dec("12200"));
    assert!(!credits_2025.eitc.schedule_3a_required);
    assert!(credits_2026.eitc.schedule_3a_required);
    assert!(!credits_2025.education.ssn_required);
    assert!(credits_2026.education.ssn_required);

    let dep_2025 = rules_2025
        .dependent_rules
        .as_ref()
        .expect("2025 dependents");
    let dep_2026 = rules_2026
        .dependent_rules
        .as_ref()
        .expect("2026 dependents");
    assert_eq!(dep_2025.qualifying_relative_gross_income_limit, dec("5200"));
    assert_eq!(dep_2026.qualifying_relative_gross_income_limit, dec("5300"));

    let diffs = rules::diff_rule_packs(&rules_2025, &rules_2026);
    assert!(diffs.iter().any(|change| change.field == "credits"));
    assert!(diffs.iter().any(|change| change.field == "dependent_rules"));
}

#[test]
fn ctc_phase_out_rounds_ceiling_per_thousand_and_computes_three_way_actc() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026 rules");
    let ctc_rules = &rules_2026
        .credits
        .as_ref()
        .expect("credits")
        .child_tax_credit;

    // $12,300 excess above $400,000 -> rounds up to $13,000 -> 13 * $50 = $650 reduction
    let phased = evaluate_child_tax_credit(
        ctc_rules,
        &ChildTaxCreditInput {
            filing_status: FilingStatus::MarriedFilingJointly,
            modified_agi: dec("412300"),
            earned_income: dec("412300"),
            tax_liability_before_credits: dec("40000"),
            qualifying_children_count: 2,
            other_dependents_count: 0,
            taxpayer_tin_kind: TinKind::WorkValidSsn,
            spouse_tin_kind: TinKind::WorkValidSsn,
            prior_ctc_disallowed: false,
        },
    );
    assert_eq!(phased.max_credit_before_phase_out, dec("4400"));
    assert_eq!(phased.phase_out_reduction, dec("650"));
    assert_eq!(phased.credit_after_phase_out, dec("3750"));
    assert_eq!(phased.refundable_additional_credit, dec("0"));

    // Lower earned income triggers 3-way min() for ACTC: (10000 - 2500) * 0.15 = 1125
    let actc = evaluate_child_tax_credit(
        ctc_rules,
        &ChildTaxCreditInput {
            filing_status: FilingStatus::Single,
            modified_agi: dec("10000"),
            earned_income: dec("10000"),
            tax_liability_before_credits: dec("0"),
            qualifying_children_count: 1,
            other_dependents_count: 0,
            taxpayer_tin_kind: TinKind::WorkValidSsn,
            spouse_tin_kind: TinKind::None,
            prior_ctc_disallowed: true,
        },
    );
    assert_eq!(actc.refundable_additional_credit, dec("1125.00"));
    assert!(actc.requires_form_8862);
}

#[test]
fn eitc_preserves_unrounded_se_half_and_checks_50_dollar_band() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026 rules");
    let eitc_rules = &rules_2026.credits.as_ref().expect("credits").eitc;

    // 10000 * 0.9235 * 0.153 = 1412.955 unrounded -> half = 706.4775 -> earned income = 9293.5225
    let unrounded_se_tax = dec("10000") * dec("0.9235") * dec("0.153");
    let result = evaluate_eitc(
        eitc_rules,
        &EitcInput {
            filing_status: FilingStatus::HeadOfHousehold,
            qualifying_children_count: 1,
            taxpayer_age: 34,
            w2_wages: dec("0"),
            net_schedule_c: dec("10000"),
            unrounded_base_self_employment_tax: unrounded_se_tax,
            adjusted_gross_income: dec("9294"),
            investment_income: dec("500"),
            has_valid_ssn: true,
            prior_eitc_disallowed: false,
        },
    );
    assert!(result.eligible);
    assert!(result.requires_schedule_3a);
    assert_eq!(result.earned_income_exact, dec("9293.5225"));
    assert_eq!(result.lookup_band_low, dec("9250"));
    assert_eq!(result.lookup_band_high, dec("9300"));
    assert_eq!(eitc_table_band(dec("9300")), (dec("9300"), dec("9350")));

    // Investment income cliff blocks TY 2026 when > $12,200
    let cliff_blocked = evaluate_eitc(
        eitc_rules,
        &EitcInput {
            filing_status: FilingStatus::Single,
            qualifying_children_count: 0,
            taxpayer_age: 30,
            w2_wages: dec("12000"),
            net_schedule_c: dec("0"),
            unrounded_base_self_employment_tax: dec("0"),
            adjusted_gross_income: dec("24201"),
            investment_income: dec("12201"),
            has_valid_ssn: true,
            prior_eitc_disallowed: false,
        },
    );
    assert!(!cliff_blocked.eligible);
}

#[test]
fn education_credits_enforce_ty2026_ssn_and_aotc_only_drug_rule() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2025 = rules::load_rule_pack(&rules_dir, 2025).expect("load 2025");
    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026");

    // Felony drug conviction disqualifies AOTC ONLY, still allowing LLC.
    let drug_case = evaluate_education_credits(
        &rules_2025.credits.as_ref().expect("credits").education,
        &EducationCreditInput {
            qualified_expenses: dec("4000"),
            prior_aotc_years_claimed: 0,
            has_felony_drug_conviction: true,
            has_school_ein: true,
            claimant_and_student_have_ssn: false,
            prior_aotc_disallowed: false,
        },
    );
    assert!(!drug_case.aotc_eligible);
    assert!(drug_case.llc_eligible);
    assert_eq!(drug_case.llc_estimated_credit, dec("800.00"));

    // TY 2026 blocks both AOTC and LLC without work-valid SSNs.
    let ssn_blocked = evaluate_education_credits(
        &rules_2026.credits.as_ref().expect("credits").education,
        &EducationCreditInput {
            qualified_expenses: dec("4000"),
            prior_aotc_years_claimed: 0,
            has_felony_drug_conviction: false,
            has_school_ein: true,
            claimant_and_student_have_ssn: false,
            prior_aotc_disallowed: true,
        },
    );
    assert!(!ssn_blocked.aotc_eligible);
    assert!(!ssn_blocked.llc_eligible);
    assert!(ssn_blocked.requires_form_8862);
}

#[test]
fn dependent_hoh_tie_breaker_and_se_threshold_boundaries() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026");
    let dep_rules = rules_2026.dependent_rules.as_ref().expect("dep rules");

    // Student with 5 calendar months + temporary absence meets QC even with refund-only joint return.
    let student = evaluate_dependent(
        dep_rules,
        &DependentProfile {
            label: "Student 1".into(),
            relationship: "child".into(),
            age_at_year_end: 21,
            is_full_time_student: true,
            student_calendar_months: 5,
            tin_kind: TinKind::WorkValidSsn,
            nights_with_taxpayer: 120,
            temporary_absence_nights: 80,
            filed_joint_return: true,
            filed_joint_return_refund_only: true,
            qualifies_as_hoh_person: true,
            ..DependentProfile::default()
        },
        2026,
    );
    assert!(student.qualifies_as_qualifying_child);
    assert!(student.eligible_for_odc);
    assert!(!student.eligible_for_ctc);

    // QR fails when taxable gross income equals $5,300 (must be strictly less than $5,300).
    let qr_at_cap = evaluate_dependent(
        dep_rules,
        &DependentProfile {
            label: "Parent".into(),
            relationship: "parent".into(),
            age_at_year_end: 70,
            tin_kind: TinKind::WorkValidSsn,
            taxpayer_provided_over_half_support: true,
            taxable_gross_income_dollars: 5300,
            ..DependentProfile::default()
        },
        2026,
    );
    assert!(!qr_at_cap.qualifies_as_qualifying_relative);

    // Form 2120 allows QR under $5,300.
    let qr_2120 = evaluate_dependent(
        dep_rules,
        &DependentProfile {
            label: "Aunt".into(),
            relationship: "aunt".into(),
            age_at_year_end: 68,
            tin_kind: TinKind::WorkValidSsn,
            has_multiple_support_agreement_2120: true,
            taxable_gross_income_dollars: 4900,
            ..DependentProfile::default()
        },
        2026,
    );
    assert!(qr_2120.qualifies_as_qualifying_relative);
}

#[test]
fn hoh_tie_breaker_se_threshold_and_report_aggregation() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026");

    // HOH excludes personal costs and blocks unrelated partner.
    let hoh = evaluate_head_of_household_home_cost(
        &HomeCostSummary {
            taxpayer_paid_dollars: 12000,
            others_paid_dollars: 12000,
            excluded_personal_dollars: 5000,
        },
        false,
    );
    assert!(!hoh.qualifies);
    assert_eq!(hoh.qualifying_total_dollars, 24000);

    // Leap year nights check & non-parent AGI tie-breaker.
    assert_eq!(nights_in_tax_year(2024), 366);
    assert_eq!(nights_in_tax_year(2026), 365);
    let winner = resolve_child_tie_breaker(
        &[
            TieBreakerClaimant {
                label: "Grandparent A".into(),
                is_parent: false,
                nights_with_child: 365,
                adjusted_gross_income: dec("40000"),
            },
            TieBreakerClaimant {
                label: "Grandparent B".into(),
                is_parent: false,
                nights_with_child: 200,
                adjusted_gross_income: dec("55000"),
            },
        ],
        2026,
    );
    assert_eq!(winner.as_deref(), Some("Grandparent B"));

    // Inclusive >= $400 SE filing threshold.
    assert!(!requires_self_employment_filing(dec("399.99")));
    assert!(requires_self_employment_filing(dec("400.00")));

    // Report aggregation check.
    let profile = UserProfile {
        has_ip_pin: true,
        ip_pin_entered: false,
        has_education_expenses: true,
        prior_disallowance: PriorDisallowanceFlags {
            eitc_disallowed: true,
            ..PriorDisallowanceFlags::default()
        },
        ..UserProfile::default()
    };
    let report = build_non_pro_credits_report(
        2026,
        &profile,
        rules_2026.credits.as_ref(),
        rules_2026.dependent_rules.as_ref(),
    );
    assert!(report.schedule_3a_required);
    assert!(report.requires_form_8862);
    assert!(report.alerts.len() >= 3);
}
