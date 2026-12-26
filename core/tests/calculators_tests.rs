//! Integration tests for `core/src/calculators.rs`.

mod common;

use std::path::Path;

use levi_core::calculators;
use levi_core::error::LeviError;
use levi_core::profile::FilingStatus;
use levi_core::rules;

#[test]
fn computes_income_tax_paycheck_w4_se_and_deadlines() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2024 = rules::load_rule_pack(&rules_dir, 2024).expect("load 2024");

    let income = calculators::estimate_income_tax(
        &rules_2024,
        FilingStatus::MarriedFilingJointly,
        common::dec("150000"),
        common::dec("20000"),
        common::dec("15000"),
    )
    .expect("income est");
    assert_eq!(income.standard_deduction, common::dec("29200"));
    assert_eq!(income.taxable_income, common::dec("100800.00"));
    assert!(income.federal_tax > common::dec("0"));

    // Social Security cap honored when YTD already exceeds wage base.
    let capped = calculators::estimate_paycheck(
        &rules_2024,
        FilingStatus::Single,
        common::dec("260000"),
        common::dec("170000"),
        26,
        common::dec("500"),
    )
    .expect("capped paycheck");
    assert_eq!(capped.social_security, common::dec("0.00"));

    let extra_w4 = calculators::recommend_w4_extra_per_paycheck(
        common::dec("20000"),
        common::dec("10000"),
        common::dec("8000"),
        10,
    )
    .expect("w4 extra");
    assert_eq!(extra_w4, common::dec("200.00"));

    let self_employment = calculators::estimate_self_employment(
        &rules_2024,
        FilingStatus::Single,
        common::dec("40000"),
        common::dec("0"),
        common::dec("4000"),
    )
    .expect("self-employment estimate");
    assert_eq!(self_employment.taxable_se_earnings, common::dec("36940.00"));
    assert_eq!(self_employment.additional_medicare_tax, common::dec("0.00"));
    assert_eq!(
        self_employment.deductible_half * common::dec("2"),
        self_employment.total_se_tax
    );

    let deadlines = calculators::federal_deadlines(2025);
    assert_eq!(deadlines.len(), 9);
    // 2025-03-15 is a Saturday -> shifts to Monday 2025-03-17 under IRC §7503.
    assert_eq!(deadlines[0].due_date, "2025-03-17");
    let ty_2026_deadlines = calculators::federal_deadlines(2026);
    assert!(
        ty_2026_deadlines
            .iter()
            .any(|deadline| deadline.due_date == "2027-02-01"
                && deadline.form_ref == "Forms W-2 / 1099-NEC")
    );
    assert!(
        ty_2026_deadlines.iter().any(
            |deadline| deadline.due_date == "2027-02-15" && deadline.form_ref == "IRC §6402(m)"
        )
    );

    assert!(matches!(
        calculators::recommend_w4_extra_per_paycheck(
            common::dec("1000"),
            common::dec("0"),
            common::dec("0"),
            0
        ),
        Err(LeviError::Calculator(_))
    ));
}

#[test]
fn applies_additional_medicare_surtax_above_filing_status_threshold() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    let rules_2025 = rules::load_rule_pack(&rules_dir, 2025).expect("load 2025");

    // Single threshold = $200,000. W-2 wages $190,000 + taxable SE $36,940 = $226,940.
    // Excess subject to 0.9% Additional Medicare Tax = $26,940 -> $242.46.
    let single_self_employment = calculators::estimate_self_employment(
        &rules_2025,
        FilingStatus::Single,
        common::dec("40000"),
        common::dec("190000"),
        common::dec("0"),
    )
    .expect("single self-employment");
    assert_eq!(
        single_self_employment.taxable_se_earnings,
        common::dec("36940.00")
    );
    assert_eq!(
        single_self_employment.additional_medicare_tax,
        common::dec("242.46")
    );
    // Deductible half excludes the 0.9% surtax per IRC §164(f).
    assert_eq!(
        single_self_employment.deductible_half * common::dec("2"),
        single_self_employment.social_security_tax + single_self_employment.medicare_tax
    );
    assert_eq!(
        single_self_employment.total_se_tax,
        single_self_employment.social_security_tax
            + single_self_employment.medicare_tax
            + single_self_employment.additional_medicare_tax
    );

    // Same income as MFJ ($250,000 threshold) triggers $0.00 Additional Medicare Tax.
    let joint_self_employment = calculators::estimate_self_employment(
        &rules_2025,
        FilingStatus::MarriedFilingJointly,
        common::dec("40000"),
        common::dec("190000"),
        common::dec("0"),
    )
    .expect("joint self-employment");
    assert_eq!(
        joint_self_employment.additional_medicare_tax,
        common::dec("0.00")
    );

    // MFS ($125,000 threshold) applies 0.9% to the entire taxable SE earnings ($36,940 -> $332.46).
    let separate_self_employment = calculators::estimate_self_employment(
        &rules_2025,
        FilingStatus::MarriedFilingSeparately,
        common::dec("40000"),
        common::dec("190000"),
        common::dec("0"),
    )
    .expect("separate self-employment");
    assert_eq!(
        separate_self_employment.additional_medicare_tax,
        common::dec("332.46")
    );
}

#[test]
fn uses_verified_per_year_brackets_for_2018_to_2026_and_rejects_unloaded_years() {
    let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");

    // 2018 Single: taxable = 50,000 -> 10% on 9,525 (952.50) + 12% on 29,175 (3,501.00) + 22% on 11,300 (2,486.00) = 6,939.50
    let rules_2018 = rules::load_rule_pack(&rules_dir, 2018).expect("load 2018");
    let single_2018 = calculators::estimate_income_tax(
        &rules_2018,
        FilingStatus::Single,
        common::dec("62000"),
        common::dec("0"),
        common::dec("0"),
    )
    .expect("2018 Single");
    assert_eq!(single_2018.taxable_income, common::dec("50000.00"));
    assert_eq!(single_2018.federal_tax, common::dec("6939.50"));
    assert_eq!(single_2018.marginal_rate, common::dec("0.22"));

    // 2019 HoH: taxable = 180,000 -> crosses $160,700 (24%) into 32%.
    let rules_2019 = rules::load_rule_pack(&rules_dir, 2019).expect("load 2019");
    let hoh_2019 = calculators::estimate_income_tax(
        &rules_2019,
        FilingStatus::HeadOfHousehold,
        common::dec("198350"),
        common::dec("0"),
        common::dec("0"),
    )
    .expect("2019 HoH");
    assert_eq!(hoh_2019.taxable_income, common::dec("180000.00"));
    assert_eq!(hoh_2019.marginal_rate, common::dec("0.32"));

    // 2020, 2021, 2022, 2023 all succeed with verified brackets.
    for year in [2020, 2021, 2022, 2023] {
        let pack = rules::load_rule_pack(&rules_dir, year).expect("load historical pack");
        let estimate = calculators::estimate_income_tax(
            &pack,
            FilingStatus::Single,
            common::dec("100000"),
            common::dec("0"),
            common::dec("0"),
        )
        .expect("historical estimate");
        assert!(estimate.federal_tax > common::dec("0"));
    }

    // 2023 Single: taxable = 86,150 -> 10% on 11,000 (1,100) + 12% on 33,725 (4,047) + 22% on 41,425 (9,113.50) = 14,260.50
    let rules_2023 = rules::load_rule_pack(&rules_dir, 2023).expect("load 2023");
    let single_2023 = calculators::estimate_income_tax(
        &rules_2023,
        FilingStatus::Single,
        common::dec("100000"),
        common::dec("0"),
        common::dec("0"),
    )
    .expect("2023 Single");
    assert_eq!(single_2023.taxable_income, common::dec("86150.00"));
    assert_eq!(single_2023.federal_tax, common::dec("14260.50"));

    // 2025 MFJ: taxable = 800_000 -> crosses $751,600 (35%) into 37% marginal bracket.
    let rules_2025 = rules::load_rule_pack(&rules_dir, 2025).expect("load 2025");
    let mfj_2025 = calculators::estimate_income_tax(
        &rules_2025,
        FilingStatus::MarriedFilingJointly,
        common::dec("831500"),
        common::dec("0"),
        common::dec("0"),
    )
    .expect("2025 MFJ");
    assert_eq!(mfj_2025.taxable_income, common::dec("800000.00"));
    assert_eq!(mfj_2025.marginal_rate, common::dec("0.37"));

    let rules_2026 = rules::load_rule_pack(&rules_dir, 2026).expect("load 2026");
    let hoh_2026 = calculators::estimate_income_tax(
        &rules_2026,
        FilingStatus::HeadOfHousehold,
        common::dec("100000"),
        common::dec("0"),
        common::dec("0"),
    )
    .expect("2026 HoH");
    assert_eq!(hoh_2026.taxable_income, common::dec("75850.00"));
    // 10% on 17,700 (1,770) + 12% on 49,750 (5,970) + 22% on 8,400 (1,848) = 9,588.00
    assert_eq!(hoh_2026.federal_tax, common::dec("9588.00"));

    let mut incomplete_rules = rules_2026;
    incomplete_rules.ordinary_brackets.clear();
    assert!(matches!(
        calculators::estimate_income_tax(
            &incomplete_rules,
            FilingStatus::Single,
            common::dec("100000"),
            common::dec("0"),
            common::dec("0"),
        ),
        Err(LeviError::Calculator(_))
    ));
}

#[test]
fn shifts_federal_deadlines_for_weekends_emancipation_day_and_mlk_day() {
    let find_filing_date = |tax_year: i32| -> String {
        calculators::federal_deadlines(tax_year)
            .into_iter()
            .find(|deadline| deadline.form_ref == "Form 1040 / 4868")
            .expect("individual filing deadline")
            .due_date
    };

    // TY 2021: filing date 2022-04-15 was Fri (DC Emancipation Day observed for Sat Apr 16) -> Mon 2022-04-18.
    assert_eq!(find_filing_date(2021), "2022-04-18");

    // TY 2022: 2023-04-15 Sat -> Sun -> Mon 2023-04-17 (DC Emancipation Day observed) -> Tue 2023-04-18.
    assert_eq!(find_filing_date(2022), "2023-04-18");

    // TY 2023: Q4 2024-01-15 was MLK Jr. Day (3rd Monday) -> Tue 2024-01-16.
    let ty_2023 = calculators::federal_deadlines(2023);
    assert_eq!(ty_2023[4].due_date, "2024-01-16");
    // 2024-04-15 was Monday (not a holiday) -> stays 2024-04-15.
    assert_eq!(find_filing_date(2023), "2024-04-15");

    // TY 2025: 2025-03-15 Sat -> 2025-03-17, 2025-06-15 Sun -> 2025-06-16, 2026-04-15 Wed stays.
    let ty_2025 = calculators::federal_deadlines(2025);
    assert_eq!(ty_2025[0].due_date, "2025-03-17");
    assert_eq!(ty_2025[2].due_date, "2025-06-16");
    assert_eq!(find_filing_date(2025), "2026-04-15");

    // TY 2027: 2028-04-15 Sat -> Mon 2028-04-17 (DC Emancipation Day observed) -> Tue 2028-04-18.
    assert_eq!(find_filing_date(2027), "2028-04-18");
}
