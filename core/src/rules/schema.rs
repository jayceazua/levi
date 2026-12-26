//! Typed data structures for federal tax-year rule packs, source locks, and diffs.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::profile::FilingStatus;

pub(super) const EITC_CHILD_TIERS: usize = 4;

pub(super) const FILING_STATUS_KEYS: &[(FilingStatus, &str)] = &[
    (FilingStatus::Single, "single"),
    (FilingStatus::MarriedFilingJointly, "married_filing_jointly"),
    (
        FilingStatus::MarriedFilingSeparately,
        "married_filing_separately",
    ),
    (FilingStatus::HeadOfHousehold, "head_of_household"),
];

/// Exact [`Decimal`] self-employment tax parameters for one tax year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfEmploymentRules {
    /// Net-earnings multiplier (e.g., `0.9235`).
    pub net_earnings_factor: Decimal,
    /// Social Security tax rate (e.g., `0.124`).
    pub social_security_rate: Decimal,
    /// Medicare tax rate (e.g., `0.029`).
    pub medicare_rate: Decimal,
    /// Annual Social Security wage-base cap.
    pub social_security_wage_base: Decimal,
}

/// Exact [`Decimal`] employee FICA and Form 8959 Additional Medicare Tax parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayrollFicaRules {
    /// Employee Social Security withholding rate (e.g., `0.062`).
    pub employee_social_security_rate: Decimal,
    /// Employee Medicare base withholding rate (e.g., `0.0145`).
    pub employee_medicare_rate: Decimal,
    /// Form 8959 Additional Medicare Tax surtax rate (e.g., `0.009`).
    pub additional_medicare_rate: Decimal,
    /// Annual Additional Medicare Tax threshold keyed by [`FilingStatus`].
    pub additional_medicare_thresholds: BTreeMap<FilingStatus, Decimal>,
    /// Employer Form W-4 / Notice 1036 withholding trigger regardless of filing status.
    pub employer_withholding_threshold: Decimal,
}

/// Exact [`Decimal`] Child Tax Credit, Additional Child Tax Credit, and Other Dependent Credit rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildTaxCreditRules {
    /// Maximum credit per qualifying child (`IRC §24`).
    pub max_per_qualifying_child: Decimal,
    /// Maximum refundable ACTC per qualifying child.
    pub additional_credit_refundable_cap: Decimal,
    /// ACTC earned-income phase-in rate (e.g., `0.15`).
    pub additional_credit_rate: Decimal,
    /// Earned-income floor before ACTC begins (e.g., `2500`).
    pub earned_income_threshold: Decimal,
    /// MAGI phase-out threshold for Single, HOH, and MFS.
    pub phase_out_single: Decimal,
    /// MAGI phase-out threshold for Married Filing Jointly and QSS.
    pub phase_out_married_joint: Decimal,
    /// Credit reduction per `$1,000` (or fraction) above phase-out threshold.
    pub phase_out_reduction_per_thousand: Decimal,
    /// Nonrefundable Credit for Other Dependents per eligible dependent.
    pub other_dependent_credit: Decimal,
    /// Whether taxpayer work-valid SSN is required.
    pub taxpayer_ssn_required: bool,
    /// Whether a joint spouse must hold a valid TIN.
    pub second_spouse_tin_required: bool,
}

/// Exact [`Decimal`] Earned Income Tax Credit parameters keyed by qualifying children count (`0..=3+`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EitcRules {
    /// Maximum credit for 0, 1, 2, and 3+ qualifying children.
    pub max_credit_by_children: [Decimal; EITC_CHILD_TIERS],
    /// Phase-in rates for 0, 1, 2, and 3+ qualifying children.
    pub phase_in_rates_by_children: [Decimal; EITC_CHILD_TIERS],
    /// Disqualifying investment income cliff.
    pub investment_income_limit: Decimal,
    /// Completed phase-out AGI ceiling for Single, HOH, and QSS.
    pub agi_limits_single: [Decimal; EITC_CHILD_TIERS],
    /// Completed phase-out AGI ceiling for Married Filing Jointly.
    pub agi_limits_married_joint: [Decimal; EITC_CHILD_TIERS],
    /// Minimum age for childless EITC.
    pub childless_min_age: u8,
    /// Maximum age for childless EITC (strictly under 65 means `64`).
    pub childless_max_age: u8,
    /// Whether Form 1040 Schedule 3-A is required (TY 2026+).
    pub schedule_3a_required: bool,
}

/// Exact [`Decimal`] Form 8863 education credit parameters (AOTC & LLC).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EducationCreditRules {
    /// Maximum annual American Opportunity Tax Credit per eligible student.
    pub aotc_max_credit: Decimal,
    /// Refundable fraction of AOTC (e.g., `0.40`).
    pub aotc_refundable_fraction: Decimal,
    /// Maximum refundable AOTC dollars (e.g., `1000`).
    pub aotc_refundable_cap: Decimal,
    /// Lifetime years of AOTC eligibility per student (e.g., `4`).
    pub aotc_max_years: u8,
    /// Lifetime Learning Credit rate on qualified expenses (e.g., `0.20`).
    pub llc_rate: Decimal,
    /// Maximum annual qualified expenses eligible for LLC (e.g., `10000`).
    pub llc_max_expenses: Decimal,
    /// Maximum annual Lifetime Learning Credit (e.g., `2000`).
    pub llc_max_credit: Decimal,
    /// Whether work-valid SSNs are required for claimant and student (TY 2026+).
    pub ssn_required: bool,
}

/// Bundled credit rule parameters for a single tax year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditRules {
    /// Child Tax Credit / ACTC / ODC rules.
    pub child_tax_credit: ChildTaxCreditRules,
    /// Earned Income Tax Credit rules.
    pub eitc: EitcRules,
    /// Education credit rules (AOTC & LLC).
    pub education: EducationCreditRules,
}

/// Dependent eligibility thresholds (`IRC §152`) for a single tax year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependentRules {
    /// Maximum taxable gross income for a Qualifying Relative.
    pub qualifying_relative_gross_income_limit: Decimal,
    /// Qualifying child must be strictly under this age if not a full-time student.
    pub qualifying_child_max_age: u8,
    /// Qualifying child must be strictly under this age if a full-time student.
    pub qualifying_child_student_max_age: u8,
    /// Minimum calendar months enrolled full-time for student status.
    pub student_min_calendar_months: u8,
}

/// Single progressive ordinary-income tax bracket tier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxBracket {
    /// Inclusive upper bound in exact dollars, or `None` for the top open-ended bracket.
    pub upper_bound: Option<Decimal>,
    /// Marginal percentage rate expressed as a decimal fraction (e.g., `0.22`).
    pub rate: Decimal,
}

/// Date-bounded business standard mileage rate for split-rate tax years (e.g., 2022, 2026).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MileageRatePeriod {
    /// Inclusive ISO-8601 start date (`YYYY-MM-DD`).
    pub start_date: String,
    /// Inclusive ISO-8601 end date (`YYYY-MM-DD`).
    pub end_date: String,
    /// IRS business standard mileage rate in effect for this period.
    pub rate: Decimal,
    /// Official IRS notice or announcement citing this rate.
    pub source: String,
}

/// Year-specific note linking a tax year pack to an IRC statutory provision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionOverride {
    /// Official statutory citation (e.g., `"IRC §274(n)(2)(D)"`).
    pub citation: String,
    /// Concise summary of how the provision applies in this tax year.
    pub note: String,
}

/// Durable federal statutory provision stored in `rules/common/irc_provisions.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IrcProvision {
    /// Official statutory citation (e.g., `"IRC §162(a)"`).
    pub citation: String,
    /// Short human-readable title.
    pub title: String,
    /// Authority class (`"statute"`, `"regulation"`, `"admin"`, `"case"`).
    pub kind: String,
    /// Inclusive effective-date window (`YYYY-MM-DD..YYYY-MM-DD`).
    pub effective_window: String,
    /// Lifecycle status (`"enacted"`, `"superseded"`, etc.).
    pub status: String,
    /// Plain-English explanation of the statutory rule.
    pub summary: String,
    /// Optional key pointing to a local lockfile source entry.
    pub source_lock_key: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct IrcProvisionsCatalog {
    pub(super) provisions: Vec<IrcProvision>,
}

/// Validated, immutable IRS constants for a single federal tax year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxYearRules {
    /// Four-digit federal tax year.
    pub tax_year: i32,
    /// Optional single-hop baseline identifier this year extended (e.g., `"common/federal_baseline"`).
    pub extends: Option<String>,
    /// Rule-pack verification status (`"draft"` vs. `"final"`).
    pub status: String,
    /// Official IRS/SSA publication and notice citations (baseline + year merged).
    pub sources: Vec<String>,
    /// Standard deduction keyed by [`FilingStatus`].
    pub standard_deduction: BTreeMap<FilingStatus, Decimal>,
    /// Default (or Jan 1) IRS business standard mileage rate per mile.
    pub standard_mileage_rate_business: Decimal,
    /// Optional effective-date overrides for mid-year mileage rate changes.
    pub mileage_rate_periods: Vec<MileageRatePeriod>,
    /// Self-employment tax parameters.
    pub self_employment: SelfEmploymentRules,
    /// Optional employee FICA and Additional Medicare Tax parameters loaded from rule packs.
    pub payroll_fica: Option<PayrollFicaRules>,
    /// Ordinary-income tax bracket schedules keyed by [`FilingStatus`].
    pub ordinary_brackets: BTreeMap<FilingStatus, Vec<TaxBracket>>,
    /// Mapping of Schedule C line code to description.
    pub schedule_c_lines: BTreeMap<String, String>,
    /// Optional year-specific statutory notes/exceptions.
    pub provision_overrides: Vec<ProvisionOverride>,
    /// Optional CTC/ACTC/ODC, EITC, and education credit parameters.
    pub credits: Option<CreditRules>,
    /// Optional dependent eligibility thresholds (`IRC §152`).
    pub dependent_rules: Option<DependentRules>,
    /// Canonical lowercase hex SHA-256 digest of the merged rule-pack JSON object.
    pub resolved_sha256: String,
}

impl TaxYearRules {
    /// Returns `true` only when this pack is explicitly marked `"final"`.
    #[must_use]
    pub fn is_final(&self) -> bool {
        self.status.eq_ignore_ascii_case("final")
    }

    /// Returns the business standard mileage rate applicable on `iso_date` (`YYYY-MM-DD`).
    ///
    /// Uses `mileage_rate_periods` when present (handling mid-year IRS changes
    /// such as 2022 and 2026), falling back to `standard_mileage_rate_business`
    /// when no period ranges are declared.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::RulePack`] if `mileage_rate_periods` is non-empty
    /// and `iso_date` does not fall inside any declared period.
    pub fn mileage_rate_for_date(&self, iso_date: &str) -> Result<Decimal> {
        if self.mileage_rate_periods.is_empty() {
            return Ok(self.standard_mileage_rate_business);
        }
        self.mileage_rate_periods
            .iter()
            .find(|period| {
                iso_date >= period.start_date.as_str() && iso_date <= period.end_date.as_str()
            })
            .map(|period| period.rate)
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "no mileage rate period covers '{iso_date}' in tax year {}",
                    self.tax_year
                ))
            })
    }
}

/// Authoritative IRS/SSA source entry tracked in `<year>.sources.lock.json` or `common/sources.lock.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceLockEntry {
    /// Human-readable document title.
    pub name: String,
    /// Official public URL (e.g., `https://www.irs.gov/...`).
    pub url: String,
    /// Published revision or release date (`YYYY-MM-DD`).
    pub revision_date: String,
    /// Expected lowercase hex SHA-256 digest of the archived source, if pinned.
    pub sha256: Option<String>,
    /// Optional relative path to an archived local copy under the sources folder.
    pub local_path: Option<String>,
}

/// Local, offline-verifiable lockfile of authoritative documents for one tax year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourcesLock {
    /// Four-digit federal tax year covered by these documents (`0` for `common`).
    pub tax_year: i32,
    /// Optional scope tag (e.g., `"common"`).
    #[serde(default)]
    pub scope: Option<String>,
    /// Optional relative lockfile path for a shared baseline (e.g., `"common/sources.lock.json"`).
    #[serde(default)]
    pub extends_lock: Option<String>,
    /// Optional pinned canonical SHA-256 digest of the merged rule pack.
    #[serde(default)]
    pub resolved_pack_sha256: Option<String>,
    /// Official IRS/SSA documents supporting the corresponding rule pack.
    pub sources: Vec<SourceLockEntry>,
}

/// Verification result for a single [`SourceLockEntry`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SourceCheckStatus {
    /// Local file exists and matches the pinned SHA-256 digest.
    Verified,
    /// No SHA-256 digest has been pinned yet.
    Unpinned,
    /// Expected digest is pinned, but no local archived file was found.
    MissingLocal,
    /// Local file digest differed from the pinned SHA-256 digest.
    HashMismatch {
        /// Actual lowercase hex SHA-256 digest computed from disk.
        actual: String,
    },
}

/// Output entry produced by [`verify_sources_lock`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCheckEntry {
    /// Document title from the lockfile.
    pub name: String,
    /// Official public URL from the lockfile.
    pub url: String,
    /// Pinned SHA-256 digest, if present.
    pub expected_sha256: Option<String>,
    /// Verification outcome for this document.
    pub status: SourceCheckStatus,
}

/// Classification of a difference reported by [`diff_rule_packs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleChangeKind {
    /// Field existed in both years with different values.
    Changed,
    /// Field or override was introduced in the target year.
    Added,
    /// Field or override was present in the prior year only.
    Removed,
}

/// Single deterministic parameter or statutory difference between two tax years.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleChange {
    /// Dotted field identifier (e.g., `"standard_deduction.married_filing_jointly"`).
    pub field: String,
    /// Whether the field was added, removed, or changed.
    pub change_kind: RuleChangeKind,
    /// Formatted prior-year value, if present.
    pub prior_value: Option<String>,
    /// Formatted target-year value, if present.
    pub current_value: Option<String>,
}
