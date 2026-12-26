//! Exact [`Decimal`] evaluators for Non-Pro (self-filer) federal credits,
//! dependent tests (`IRC §152`), Head of Household home cost (Pub. 501 Worksheet 1),
//! tie-breakers, and the inclusive `$400` self-employment filing threshold (`IRC §1402(b)(2)`).

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::profile::{
    DependentProfile, FilingStatus, HomeCostSummary, PriorDisallowanceFlags, TinKind, UserProfile,
};
use crate::rules::{
    ChildTaxCreditRules, CreditRules, DependentRules, EducationCreditRules, EitcRules,
};

const PHASE_OUT_STEP_DOLLARS: i64 = 1_000;
const EITC_TABLE_BAND_DOLLARS: i64 = 50;
const SELF_EMPLOYMENT_FILING_THRESHOLD_DOLLARS: i64 = 400;
const COMMON_YEAR_DAYS: u16 = 365;
const LEAP_YEAR_DAYS: u16 = 366;
const HALF_DIVISOR: u16 = 2;

/// Returns `366` for leap years (`2024`, `2028`, ...) and `365` otherwise.
#[must_use]
pub fn nights_in_tax_year(tax_year: i32) -> u16 {
    let is_leap = NaiveDate::from_ymd_opt(tax_year, 2, 29).is_some();
    if is_leap {
        LEAP_YEAR_DAYS
    } else {
        COMMON_YEAR_DAYS
    }
}

/// Checks whether a TIN satisfies the work-valid SSN gate.
#[must_use]
pub fn is_work_valid_ssn(tin_kind: TinKind) -> bool {
    matches!(tin_kind, TinKind::WorkValidSsn)
}

/// Input bundle for evaluating CTC, ACTC, and ODC (`IRC §24` / Form 8812).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildTaxCreditInput {
    /// Taxpayer filing status.
    pub filing_status: FilingStatus,
    /// Modified Adjusted Gross Income (MAGI).
    pub modified_agi: Decimal,
    /// Earned income (W-2 wages plus net Schedule C minus deductible half of SE tax).
    pub earned_income: Decimal,
    /// Federal income tax liability available to absorb nonrefundable credits.
    pub tax_liability_before_credits: Decimal,
    /// Count of qualifying children under age 17 with work-valid SSNs.
    pub qualifying_children_count: u32,
    /// Count of other dependents eligible for ODC (`$500` nonrefundable).
    pub other_dependents_count: u32,
    /// Primary taxpayer TIN classification.
    pub taxpayer_tin_kind: TinKind,
    /// Joint spouse TIN classification (ignored unless MFJ).
    pub spouse_tin_kind: TinKind,
    /// Prior IRS credit disallowance flag requiring Form 8862.
    pub prior_ctc_disallowed: bool,
}

/// Deterministic output for CTC, ACTC, and ODC calculations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildTaxCreditResult {
    /// Maximum credit pool before phase-out.
    pub max_credit_before_phase_out: Decimal,
    /// Phase-out reduction computed using exact ceiling rounding per `$1,000`.
    pub phase_out_reduction: Decimal,
    /// Net credit pool after phase-out.
    pub credit_after_phase_out: Decimal,
    /// Nonrefundable CTC portion applied against tax liability.
    pub nonrefundable_child_tax_credit: Decimal,
    /// Nonrefundable ODC portion applied against tax liability.
    pub nonrefundable_other_dependent_credit: Decimal,
    /// Refundable Additional Child Tax Credit (3-way `min()`).
    pub refundable_additional_credit: Decimal,
    /// Whether Form 8862 must accompany the return.
    pub requires_form_8862: bool,
    /// Blocking issues preventing full credit claim.
    pub blockers: Vec<String>,
}

/// Evaluates Child Tax Credit, Additional Child Tax Credit, and Other Dependent Credit.
#[must_use]
pub fn evaluate_child_tax_credit(
    rules: &ChildTaxCreditRules,
    input: &ChildTaxCreditInput,
) -> ChildTaxCreditResult {
    let mut blockers = Vec::new();
    if rules.taxpayer_ssn_required && !is_work_valid_ssn(input.taxpayer_tin_kind) {
        blockers.push("Taxpayer must have a work-valid SSN to claim CTC/ACTC (IRC §24).".into());
    }
    if rules.second_spouse_tin_required
        && input.filing_status == FilingStatus::MarriedFilingJointly
        && matches!(input.spouse_tin_kind, TinKind::None)
    {
        blockers
            .push("Joint spouse must have a valid TIN on MFJ returns claiming CTC/ACTC.".into());
    }

    let qualifying_children = Decimal::from(input.qualifying_children_count);
    let other_dependents = Decimal::from(input.other_dependents_count);
    let gross_ctc = qualifying_children * rules.max_per_qualifying_child;
    let gross_odc = other_dependents * rules.other_dependent_credit;
    let max_credit_before_phase_out = gross_ctc + gross_odc;

    let phase_out_threshold = if matches!(
        input.filing_status,
        FilingStatus::MarriedFilingJointly | FilingStatus::QualifyingSurvivingSpouse
    ) {
        rules.phase_out_married_joint
    } else {
        rules.phase_out_single
    };

    let excess = (input.modified_agi - phase_out_threshold).max(Decimal::ZERO);
    let phase_out_steps = if excess > Decimal::ZERO {
        (excess / Decimal::from(PHASE_OUT_STEP_DOLLARS)).ceil()
    } else {
        Decimal::ZERO
    };
    let phase_out_reduction = phase_out_steps * rules.phase_out_reduction_per_thousand;
    let credit_after_phase_out =
        (max_credit_before_phase_out - phase_out_reduction).max(Decimal::ZERO);

    if !blockers.is_empty() {
        return ChildTaxCreditResult {
            max_credit_before_phase_out,
            phase_out_reduction,
            credit_after_phase_out,
            nonrefundable_child_tax_credit: Decimal::ZERO,
            nonrefundable_other_dependent_credit: Decimal::ZERO,
            refundable_additional_credit: Decimal::ZERO,
            requires_form_8862: input.prior_ctc_disallowed,
            blockers,
        };
    }

    let remaining_liability = input.tax_liability_before_credits.max(Decimal::ZERO);
    let nonrefundable_total = credit_after_phase_out.min(remaining_liability);
    let ctc_after_phase_out = (gross_ctc - phase_out_reduction).max(Decimal::ZERO);
    let nonrefundable_child_tax_credit = ctc_after_phase_out.min(nonrefundable_total);
    let nonrefundable_other_dependent_credit =
        (nonrefundable_total - nonrefundable_child_tax_credit).max(Decimal::ZERO);

    let unclaimed_ctc = (credit_after_phase_out - nonrefundable_total).max(Decimal::ZERO);
    let earned_income_formula = ((input.earned_income - rules.earned_income_threshold)
        .max(Decimal::ZERO)
        * rules.additional_credit_rate)
        .round_dp(2);
    let per_child_refundable_cap = qualifying_children * rules.additional_credit_refundable_cap;
    let refundable_additional_credit = unclaimed_ctc
        .min(earned_income_formula)
        .min(per_child_refundable_cap);

    ChildTaxCreditResult {
        max_credit_before_phase_out,
        phase_out_reduction,
        credit_after_phase_out,
        nonrefundable_child_tax_credit,
        nonrefundable_other_dependent_credit,
        refundable_additional_credit,
        requires_form_8862: input.prior_ctc_disallowed,
        blockers,
    }
}

/// Computes the exact EITC `$50` lookup band `[low, low + 50)` for a dollar amount.
#[must_use]
pub fn eitc_table_band(income: Decimal) -> (Decimal, Decimal) {
    let non_negative = income.max(Decimal::ZERO);
    let band_size = Decimal::from(EITC_TABLE_BAND_DOLLARS);
    let low = (non_negative / band_size).floor() * band_size;
    (low, low + band_size)
}

/// Input bundle for evaluating Earned Income Tax Credit (`IRC §32`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EitcInput {
    /// Taxpayer filing status.
    pub filing_status: FilingStatus,
    /// Qualifying child count (values above 3 map to the 3+ tier).
    pub qualifying_children_count: usize,
    /// Primary taxpayer age at year end.
    pub taxpayer_age: u8,
    /// W-2 wages included in earned income.
    pub w2_wages: Decimal,
    /// Net Schedule C profit (or negative loss).
    pub net_schedule_c: Decimal,
    /// **Unrounded** base self-employment tax (`net_earnings * 0.153`) prior to halving.
    pub unrounded_base_self_employment_tax: Decimal,
    /// Adjusted Gross Income (AGI).
    pub adjusted_gross_income: Decimal,
    /// Disqualifying investment income (interest, dividends, capital gains, passive rent).
    pub investment_income: Decimal,
    /// Whether primary taxpayer (and joint spouse / children) hold work-valid SSNs.
    pub has_valid_ssn: bool,
    /// Prior IRS EITC disallowance flag requiring Form 8862.
    pub prior_eitc_disallowed: bool,
}

/// Deterministic eligibility and earned-income basis result for EITC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EitcResult {
    /// Whether the taxpayer passes statutory screening gates.
    pub eligible: bool,
    /// Unrounded earned income (`w2 + schedule_c - unrounded_se_tax / 2`).
    pub earned_income_exact: Decimal,
    /// Lower inclusive bound of the IRS `$50` EITC table band.
    pub lookup_band_low: Decimal,
    /// Upper exclusive bound of the IRS `$50` EITC table band (`[low, low+50)`).
    pub lookup_band_high: Decimal,
    /// Applicable maximum credit ceiling for the child tier.
    pub max_credit_for_tier: Decimal,
    /// Applicable AGI ceiling for the filing status and child tier.
    pub agi_limit_for_tier: Decimal,
    /// Whether Form 1040 Schedule 3-A is required (TY 2026+).
    pub requires_schedule_3a: bool,
    /// Whether Form 8862 must accompany the return.
    pub requires_form_8862: bool,
    /// Reasons explaining ineligibility, if any.
    pub blockers: Vec<String>,
}

/// Evaluates EITC eligibility keeping intermediate SE-tax halving unrounded.
#[must_use]
pub fn evaluate_eitc(rules: &EitcRules, input: &EitcInput) -> EitcResult {
    let tier_index = input.qualifying_children_count.min(3);
    let max_credit_for_tier = rules.max_credit_by_children[tier_index];
    let agi_limit_for_tier = if input.filing_status == FilingStatus::MarriedFilingJointly {
        rules.agi_limits_married_joint[tier_index]
    } else {
        rules.agi_limits_single[tier_index]
    };

    let deductible_half_exact =
        input.unrounded_base_self_employment_tax / Decimal::from(HALF_DIVISOR);
    let earned_income_exact =
        (input.w2_wages + input.net_schedule_c - deductible_half_exact).max(Decimal::ZERO);
    let (lookup_band_low, lookup_band_high) = eitc_table_band(earned_income_exact);

    let mut blockers = Vec::new();
    if !input.has_valid_ssn {
        blockers.push("Work-valid SSN is required for EITC.".into());
    }
    if input.filing_status == FilingStatus::MarriedFilingSeparately {
        blockers.push(
            "Married Filing Separately cannot claim EITC unless meeting the IRC §32(d) separation rule."
                .into(),
        );
    }
    if input.investment_income > rules.investment_income_limit {
        blockers.push(format!(
            "Investment income (${}) exceeds the ${} cliff.",
            input.investment_income, rules.investment_income_limit
        ));
    }
    if input.adjusted_gross_income >= agi_limit_for_tier {
        blockers.push(format!(
            "AGI (${}) meets or exceeds the ${} limit for {} qualifying child(ren).",
            input.adjusted_gross_income, agi_limit_for_tier, tier_index
        ));
    }
    if tier_index == 0
        && (input.taxpayer_age < rules.childless_min_age
            || input.taxpayer_age > rules.childless_max_age)
    {
        blockers.push(format!(
            "Childless EITC requires age {}-{} at year end.",
            rules.childless_min_age, rules.childless_max_age
        ));
    }
    if earned_income_exact <= Decimal::ZERO {
        blockers.push("Earned income must be positive to claim EITC.".into());
    }

    EitcResult {
        eligible: blockers.is_empty(),
        earned_income_exact,
        lookup_band_low,
        lookup_band_high,
        max_credit_for_tier,
        agi_limit_for_tier,
        requires_schedule_3a: rules.schedule_3a_required,
        requires_form_8862: input.prior_eitc_disallowed,
        blockers,
    }
}

/// Input bundle for evaluating AOTC and LLC (`IRC §25A` / Form 8863).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct EducationCreditInput {
    /// Qualified tuition and fees paid (after tax-free scholarships).
    pub qualified_expenses: Decimal,
    /// Number of prior tax years AOTC was claimed for this student.
    pub prior_aotc_years_claimed: u8,
    /// Whether student has a felony drug conviction on or before year end (bars AOTC only).
    pub has_felony_drug_conviction: bool,
    /// Whether the educational institution EIN from Form 1098-T is available.
    pub has_school_ein: bool,
    /// Whether both claimant and student hold work-valid SSNs (required TY 2026+).
    pub claimant_and_student_have_ssn: bool,
    /// Prior IRS AOTC disallowance flag requiring Form 8862.
    pub prior_aotc_disallowed: bool,
}

/// Deterministic comparison of AOTC vs. LLC eligibility for one student.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct EducationCreditResult {
    /// Whether student is eligible for AOTC.
    pub aotc_eligible: bool,
    /// Maximum computed AOTC credit (`$2,500` cap: `100%` of first `$2,000` + `25%` of next `$2,000`).
    pub aotc_estimated_credit: Decimal,
    /// Refundable portion of AOTC (`40%`, capped at `$1,000`).
    pub aotc_refundable_portion: Decimal,
    /// Whether student is eligible for LLC.
    pub llc_eligible: bool,
    /// Computed LLC credit (`20%` of first `$10,000`, capped at `$2,000`).
    pub llc_estimated_credit: Decimal,
    /// Reminder that AOTC and LLC cannot both be claimed for the same student in one year.
    pub mutual_exclusion_applies: bool,
    /// Whether Form 8862 must accompany an AOTC claim.
    pub requires_form_8862: bool,
    /// Blocking reasons for AOTC.
    pub aotc_blockers: Vec<String>,
    /// Blocking reasons for LLC.
    pub llc_blockers: Vec<String>,
}

/// Evaluates AOTC and LLC side by side enforcing TY 2026 SSN rules and AOTC-only drug rule.
#[must_use]
pub fn evaluate_education_credits(
    rules: &EducationCreditRules,
    input: &EducationCreditInput,
) -> EducationCreditResult {
    let mut aotc_blockers = Vec::new();
    let mut llc_blockers = Vec::new();

    if rules.ssn_required && !input.claimant_and_student_have_ssn {
        let message = "Work-valid SSNs are required for both claimant and student starting TY 2026 (IRC §25A).";
        aotc_blockers.push(message.into());
        llc_blockers.push(message.into());
    }
    if !input.has_school_ein {
        let message = "School EIN from Form 1098-T is required to claim Form 8863 credits.";
        aotc_blockers.push(message.into());
        llc_blockers.push(message.into());
    }
    if input.prior_aotc_years_claimed >= rules.aotc_max_years {
        aotc_blockers.push(format!(
            "AOTC lifetime limit reached ({} of {} years claimed).",
            input.prior_aotc_years_claimed, rules.aotc_max_years
        ));
    }
    if input.has_felony_drug_conviction {
        aotc_blockers.push(
            "Felony drug conviction disqualifies AOTC only (Form 8863); LLC may still be eligible."
                .into(),
        );
    }

    let first_tier = input
        .qualified_expenses
        .max(Decimal::ZERO)
        .min(Decimal::from(2_000));
    let second_tier = (input.qualified_expenses - Decimal::from(2_000))
        .max(Decimal::ZERO)
        .min(Decimal::from(2_000));
    let raw_aotc = (first_tier + (second_tier * Decimal::new(25, 2))).min(rules.aotc_max_credit);
    let aotc_eligible = aotc_blockers.is_empty();
    let aotc_estimated_credit = if aotc_eligible {
        raw_aotc.round_dp(2)
    } else {
        Decimal::ZERO
    };
    let aotc_refundable_portion = if aotc_eligible {
        (aotc_estimated_credit * rules.aotc_refundable_fraction)
            .min(rules.aotc_refundable_cap)
            .round_dp(2)
    } else {
        Decimal::ZERO
    };

    let llc_eligible = llc_blockers.is_empty();
    let llc_expenses = input
        .qualified_expenses
        .max(Decimal::ZERO)
        .min(rules.llc_max_expenses);
    let llc_estimated_credit = if llc_eligible {
        (llc_expenses * rules.llc_rate)
            .min(rules.llc_max_credit)
            .round_dp(2)
    } else {
        Decimal::ZERO
    };

    EducationCreditResult {
        aotc_eligible,
        aotc_estimated_credit,
        aotc_refundable_portion,
        llc_eligible,
        llc_estimated_credit,
        mutual_exclusion_applies: true,
        requires_form_8862: input.prior_aotc_disallowed,
        aotc_blockers,
        llc_blockers,
    }
}

/// Dependent classification outcome (`IRC §152`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct DependentEvaluation {
    /// Non-PII label from input.
    pub label: String,
    /// Satisfies Qualifying Child rules.
    pub qualifies_as_qualifying_child: bool,
    /// Satisfies Qualifying Relative rules.
    pub qualifies_as_qualifying_relative: bool,
    /// Eligible for Child Tax Credit (`age < 17`, QC, work-valid SSN).
    pub eligible_for_ctc: bool,
    /// Eligible for `$500` Credit for Other Dependents (when not CTC-eligible).
    pub eligible_for_odc: bool,
    /// Notes explaining passed exceptions or disqualifications.
    pub notes: Vec<String>,
}

/// Evaluates one dependent against Qualifying Child (`<= 50%` self-support) and Qualifying Relative (`> 50%` taxpayer support or Form 2120) tests.
#[must_use]
pub fn evaluate_dependent(
    rules: &DependentRules,
    dependent: &DependentProfile,
    tax_year: i32,
) -> DependentEvaluation {
    let mut notes = Vec::new();
    let joint_return_blocked =
        dependent.filed_joint_return && !dependent.filed_joint_return_refund_only;
    if joint_return_blocked {
        notes.push("Joint return filed (not refund-only exception under IRC §152(b)(2)).".into());
    } else if dependent.filed_joint_return && dependent.filed_joint_return_refund_only {
        notes.push("Passed joint-return refund-only exception (IRC §152(b)(2)).".into());
    }

    let meets_student_test = dependent.is_full_time_student
        && dependent.student_calendar_months >= rules.student_min_calendar_months;
    let meets_age_test = dependent.is_permanently_disabled
        || dependent.age_at_year_end < rules.qualifying_child_max_age
        || (meets_student_test
            && dependent.age_at_year_end < rules.qualifying_child_student_max_age);

    let total_nights = dependent
        .nights_with_taxpayer
        .saturating_add(dependent.temporary_absence_nights);
    let required_nights = nights_in_tax_year(tax_year) / HALF_DIVISOR;
    let meets_residency_test = total_nights > required_nights;
    let is_unrelated = dependent.relationship.eq_ignore_ascii_case("unrelated");
    let qualifies_as_qualifying_child = !is_unrelated
        && !joint_return_blocked
        && meets_age_test
        && meets_residency_test
        && !dependent.provided_over_half_own_support;

    if !qualifies_as_qualifying_child && dependent.provided_over_half_own_support {
        notes.push("QC failed: dependent provided > 50% of own support.".into());
    }
    if !qualifies_as_qualifying_child && !meets_residency_test {
        notes.push(format!(
            "QC failed: {total_nights} countable nights (including temporary absences) did not exceed half of {tax_year} ({required_nights})."
        ));
    }

    let gross_income_ok = Decimal::from(dependent.taxable_gross_income_dollars)
        < rules.qualifying_relative_gross_income_limit;
    let support_ok = dependent.taxpayer_provided_over_half_support
        || dependent.has_multiple_support_agreement_2120;
    let qualifies_as_qualifying_relative =
        !qualifies_as_qualifying_child && !joint_return_blocked && gross_income_ok && support_ok;

    if !gross_income_ok {
        notes.push(format!(
            "QR failed: taxable gross income (${}) must be under ${}.",
            dependent.taxable_gross_income_dollars, rules.qualifying_relative_gross_income_limit
        ));
    }
    if dependent.has_multiple_support_agreement_2120 {
        notes.push("QR support test met via signed Form 2120 multiple-support agreement.".into());
    }
    if dependent.has_form_8332_release {
        notes.push("Form 8332 release transfers CTC/exemption only (not EITC/HOH).".into());
    }

    let eligible_for_ctc = qualifies_as_qualifying_child
        && dependent.age_at_year_end < 17
        && is_work_valid_ssn(dependent.tin_kind);
    let eligible_for_odc = !eligible_for_ctc
        && (qualifies_as_qualifying_child || qualifies_as_qualifying_relative)
        && !matches!(dependent.tin_kind, TinKind::None);

    DependentEvaluation {
        label: dependent.label.clone(),
        qualifies_as_qualifying_child,
        qualifies_as_qualifying_relative,
        eligible_for_ctc,
        eligible_for_odc,
        notes,
    }
}

/// Output of Head of Household Pub. 501 Worksheet 1 home-cost evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadOfHouseholdResult {
    /// Whether taxpayer passes both the `> 50%` upkeep test and qualifying-person test.
    pub qualifies: bool,
    /// Total qualifying upkeep dollars (excluding personal items such as clothing or vacations).
    pub qualifying_total_dollars: u64,
    /// Percentage of qualifying upkeep paid by taxpayer (`0..=100`).
    pub taxpayer_share_percent: Decimal,
    /// Explanation of exclusions or blockers.
    pub notes: Vec<String>,
}

/// Evaluates Head of Household home-cost test strictly `> 50%` excluding personal expenses.
#[must_use]
pub fn evaluate_head_of_household_home_cost(
    home_costs: &HomeCostSummary,
    has_qualifying_hoh_person: bool,
) -> HeadOfHouseholdResult {
    let mut notes = Vec::new();
    let qualifying_total_dollars = home_costs
        .taxpayer_paid_dollars
        .saturating_add(home_costs.others_paid_dollars);
    let paid_over_half = qualifying_total_dollars > 0
        && home_costs.taxpayer_paid_dollars.saturating_mul(2) > qualifying_total_dollars;
    let taxpayer_share_percent = if qualifying_total_dollars > 0 {
        (Decimal::from(home_costs.taxpayer_paid_dollars) * Decimal::from(100)
            / Decimal::from(qualifying_total_dollars))
        .round_dp(2)
    } else {
        Decimal::ZERO
    };

    if home_costs.excluded_personal_dollars > 0 {
        notes.push(format!(
            "Excluded ${} of non-qualifying personal costs (Pub. 501 Worksheet 1).",
            home_costs.excluded_personal_dollars
        ));
    }
    if !paid_over_half {
        notes.push(
            "Taxpayer must pay strictly more than 50% of qualifying household upkeep.".into(),
        );
    }
    if !has_qualifying_hoh_person {
        notes.push(
            "Unrelated household members cannot serve as a Head of Household qualifying person."
                .into(),
        );
    }

    HeadOfHouseholdResult {
        qualifies: paid_over_half && has_qualifying_hoh_person,
        qualifying_total_dollars,
        taxpayer_share_percent,
        notes,
    }
}

/// Claimant competing under the `IRC §152(c)(4)` qualifying-child tie-breaker rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TieBreakerClaimant {
    /// Non-PII claimant label (e.g., `"Parent A"`, `"Grandparent"`).
    pub label: String,
    /// Whether this claimant is the child's parent.
    pub is_parent: bool,
    /// Countable nights lived with the child during the tax year.
    pub nights_with_child: u16,
    /// Adjusted Gross Income for tie-breaking.
    pub adjusted_gross_income: Decimal,
}

/// Resolves the `IRC §152(c)(4)` tie-breaker winner among competing claimants.
#[must_use]
pub fn resolve_child_tie_breaker(
    claimants: &[TieBreakerClaimant],
    tax_year: i32,
) -> Option<String> {
    let max_nights = nights_in_tax_year(tax_year);
    claimants
        .iter()
        .max_by(|left, right| {
            left.is_parent.cmp(&right.is_parent).then_with(|| {
                if left.is_parent && right.is_parent {
                    left.nights_with_child
                        .min(max_nights)
                        .cmp(&right.nights_with_child.min(max_nights))
                        .then_with(|| left.adjusted_gross_income.cmp(&right.adjusted_gross_income))
                } else {
                    left.adjusted_gross_income.cmp(&right.adjusted_gross_income)
                }
            })
        })
        .map(|winner| winner.label.clone())
}

/// Checks whether Schedule SE must be filed under the inclusive `>= $400` rule (`IRC §1402(b)(2)`).
#[must_use]
pub fn requires_self_employment_filing(net_earnings_from_self_employment: Decimal) -> bool {
    net_earnings_from_self_employment >= Decimal::from(SELF_EMPLOYMENT_FILING_THRESHOLD_DOLLARS)
}

/// Aggregated Non-Pro credits & dependent report returned by Tauri IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonProCreditsReport {
    /// Tax year evaluated.
    pub tax_year: i32,
    /// Evaluated dependents.
    pub dependents: Vec<DependentEvaluation>,
    /// Head of Household home-cost outcome when `home_costs` supplied.
    pub head_of_household: Option<HeadOfHouseholdResult>,
    /// Whether TY 2026+ Schedule 3-A is required for EITC.
    pub schedule_3a_required: bool,
    /// Whether TY 2026+ work-valid SSNs are required for AOTC/LLC.
    pub education_ssn_required: bool,
    /// Current year Qualifying Relative taxable gross income limit.
    pub qualifying_relative_limit: Option<Decimal>,
    /// Whether Form 8862 is triggered by prior disallowance flags.
    pub requires_form_8862: bool,
    /// Pre-filing alerts (IP PIN, Form 8862, Schedule 3-A, missing SSNs).
    pub alerts: Vec<String>,
    /// Estimated filing-season days in this tax year (`365` or `366`).
    pub nights_in_year: u16,
    /// Helper conversion for UI count display.
    pub qualifying_children_count: usize,
    /// Prior disallowance flags echoed back.
    pub prior_disallowance: PriorDisallowanceFlags,
}

/// Builds a concise Non-Pro credits & dependents compliance report for UI display.
#[must_use]
pub fn build_non_pro_credits_report(
    tax_year: i32,
    profile: &UserProfile,
    credit_rules: Option<&CreditRules>,
    dependent_rules: Option<&DependentRules>,
) -> NonProCreditsReport {
    let mut alerts = Vec::new();
    let dependents: Vec<DependentEvaluation> = dependent_rules.map_or_else(Vec::new, |rules| {
        profile
            .dependents
            .iter()
            .map(|dependent| evaluate_dependent(rules, dependent, tax_year))
            .collect()
    });
    let has_qualifying_hoh_person = profile
        .dependents
        .iter()
        .any(|dependent| dependent.qualifies_as_hoh_person);
    let head_of_household = profile
        .home_costs
        .as_ref()
        .map(|costs| evaluate_head_of_household_home_cost(costs, has_qualifying_hoh_person));

    let schedule_3a_required = credit_rules.is_some_and(|rules| rules.eitc.schedule_3a_required);
    let education_ssn_required = credit_rules.is_some_and(|rules| rules.education.ssn_required);
    let requires_form_8862 = profile.prior_disallowance.eitc_disallowed
        || profile.prior_disallowance.child_tax_credit_disallowed
        || profile.prior_disallowance.aotc_disallowed;

    if profile.has_ip_pin && !profile.ip_pin_entered {
        alerts.push("Enter your current-year 6-digit IRS IP PIN before filing.".into());
    }
    if schedule_3a_required {
        alerts.push("TY 2026+ EITC claims require Form 1040 Schedule 3-A.".into());
    }
    if education_ssn_required && profile.has_education_expenses {
        alerts.push(
            "TY 2026+ Form 8863 (AOTC/LLC) requires work-valid SSNs for both claimant and student."
                .into(),
        );
    }
    if requires_form_8862 {
        alerts.push("Attach Form 8862 to re-claim previously disallowed credits.".into());
    }
    let qualifying_children_count = dependents
        .iter()
        .filter(|evaluation| evaluation.qualifies_as_qualifying_child)
        .count();

    NonProCreditsReport {
        tax_year,
        dependents,
        head_of_household,
        schedule_3a_required,
        education_ssn_required,
        qualifying_relative_limit: dependent_rules
            .map(|rules| rules.qualifying_relative_gross_income_limit),
        requires_form_8862,
        alerts,
        nights_in_year: nights_in_tax_year(tax_year),
        qualifying_children_count,
        prior_disallowance: profile.prior_disallowance.clone(),
    }
}
