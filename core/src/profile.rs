//! Zero-server user profile, lifestyle onboarding, and storage layout.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::validation;

const SOURCE_SUBDIRS: &[&str] = &["bank_statements", "income_forms", "prior_year", "receipts"];

/// Supported U.S. Federal filing statuses.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum FilingStatus {
    /// Unmarried individual filer.
    #[default]
    Single,
    /// Married couple filing a single joint return.
    MarriedFilingJointly,
    /// Married individual filing separately.
    MarriedFilingSeparately,
    /// Qualifying unmarried filer supporting a dependent.
    HeadOfHousehold,
    /// Qualifying surviving spouse (`IRC §2(a)` — two years after spouse's death).
    QualifyingSurvivingSpouse,
}

/// Taxpayer identification number class for credit eligibility gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TinKind {
    /// Social Security Number valid for employment.
    #[default]
    WorkValidSsn,
    /// Individual Taxpayer Identification Number (ineligible for CTC/EITC/TY26+ education credits).
    Itin,
    /// Adoption Taxpayer Identification Number.
    Atin,
    /// No valid identification number entered yet.
    None,
}

/// Per-dependent eligibility metadata for CTC, ACTC, ODC, EITC, QC/QR, and Form 8332/2120 checks.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct DependentProfile {
    /// Short non-PII nickname or slot label (e.g., `"Child 1"`).
    pub label: String,
    /// Relationship category (`"child"`, `"sibling"`, `"parent"`, `"unrelated"`, etc.).
    pub relationship: String,
    /// Age on December 31 of the tax year.
    pub age_at_year_end: u8,
    /// Full-time student status (`>= 5` calendar months).
    pub is_full_time_student: bool,
    /// Number of calendar months enrolled full-time during the tax year.
    pub student_calendar_months: u8,
    /// Permanently and totally disabled at any time during the tax year.
    pub is_permanently_disabled: bool,
    /// Dependent TIN class.
    pub tin_kind: TinKind,
    /// Nights lived with the taxpayer during the tax year (excluding temporary absences).
    pub nights_with_taxpayer: u16,
    /// Temporary absence nights counted as living with the taxpayer (school, illness, vacation).
    pub temporary_absence_nights: u16,
    /// Whether the dependent provided more than half of their own support (disqualifies QC).
    pub provided_over_half_own_support: bool,
    /// Whether the taxpayer provided more than half of total support (required for QR).
    pub taxpayer_provided_over_half_support: bool,
    /// Whether a signed Form 2120 multiple-support agreement designates this taxpayer.
    pub has_multiple_support_agreement_2120: bool,
    /// Taxable-only gross income of the dependent (excludes tax-exempt Social Security / gifts).
    pub taxable_gross_income_dollars: u64,
    /// Whether the dependent filed a joint return solely to claim a refund of withheld taxes.
    pub filed_joint_return_refund_only: bool,
    /// Whether the dependent filed a joint return not covered by the refund-only exception.
    pub filed_joint_return: bool,
    /// Whether a signed Form 8332 releases the exemption/CTC to the noncustodial parent.
    pub has_form_8332_release: bool,
    /// Whether this dependent satisfies the HOH qualifying-person test (`false` for unrelated partners).
    pub qualifies_as_hoh_person: bool,
}

/// Annual household upkeep costs used for the Head of Household Pub. 501 Worksheet 1 test.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeCostSummary {
    /// Whole dollars paid by taxpayer for qualifying upkeep (rent, mortgage interest, utilities, property tax, food in home).
    pub taxpayer_paid_dollars: u64,
    /// Whole dollars paid by others (or housing assistance) for qualifying upkeep.
    pub others_paid_dollars: u64,
    /// Excluded items tracked separately so they never inflate the numerator (clothing, education, medical, vacations, mortgage principal).
    pub excluded_personal_dollars: u64,
}

/// Prior IRS credit disallowance flags requiring Form 8862 to re-claim credits.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PriorDisallowanceFlags {
    /// Prior EITC reduction or disallowance.
    pub eitc_disallowed: bool,
    /// Prior CTC/ACTC/ODC reduction or disallowance.
    pub child_tax_credit_disallowed: bool,
    /// Prior AOTC reduction or disallowance.
    pub aotc_disallowed: bool,
}

/// Onboarding toggles driving the IRS form roadmap and inbox checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LifestyleItem {
    /// Employer W-2 wages.
    W2,
    /// Sole proprietorship, 1099-NEC, or single-member LLC.
    ScheduleC,
    /// S-Corp, C-Corp, or partnership entity (Audit Binder handoff).
    EntityCorpPartnership,
    /// Brokerage stocks, RSUs, or dividends (1099-B / 1099-DIV).
    StocksRsus,
    /// Digital assets (distinguishing non-taxable loans/transfers from sales).
    Crypto,
    /// Rental property or homeowner mortgage interest (Form 1098).
    RentalHomeowner,
    /// E-commerce or `SaaS` seller opting into local sales-tax nexus tracking.
    SalesTaxSeller,
}

/// Mailing address with `apt_unit` isolated to prevent rollover bugs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailingAddress {
    /// Street number and name only.
    pub street: String,
    /// Optional apartment or unit number kept separate from `street`.
    pub apt_unit: Option<String>,
    /// City or town name.
    pub city: String,
    /// Two-letter uppercase U.S. state code.
    pub state: String,
    /// ZIP or ZIP+4 postal code.
    pub postal_code: String,
}

fn validate_state_code(state: &str, field_label: &str) -> Result<String> {
    let normalized = state.trim().to_uppercase();
    if normalized.len() != 2
        || !normalized
            .chars()
            .all(|character| character.is_ascii_alphabetic())
    {
        return Err(LeviError::Profile(format!(
            "expected 2-letter state code for {field_label}, got '{normalized}'"
        )));
    }
    Ok(normalized)
}

impl MailingAddress {
    /// Validates and normalizes a mailing address.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Profile`] if street, city, or postal code is empty,
    /// or if `state` is not a 2-letter ASCII state code.
    pub fn new(
        street: impl Into<String>,
        city: impl Into<String>,
        state: impl Into<String>,
        postal_code: impl Into<String>,
        apt_unit: Option<String>,
    ) -> Result<Self> {
        let street = street.into().trim().to_owned();
        let city = city.into().trim().to_owned();
        let state_raw = state.into();
        let state = validate_state_code(&state_raw, "mailing address")?;
        let postal_code = postal_code.into().trim().to_owned();
        let apt_unit = apt_unit.and_then(|unit| {
            let trimmed = unit.trim().to_owned();
            (!trimmed.is_empty()).then_some(trimmed)
        });

        if street.is_empty() || city.is_empty() {
            return Err(LeviError::Profile(
                "street and city are required for mailing address".into(),
            ));
        }
        if postal_code.is_empty() {
            return Err(LeviError::Profile(
                "postal code is required for mailing address".into(),
            ));
        }

        Ok(Self {
            street,
            apt_unit,
            city,
            state,
            postal_code,
        })
    }
}

/// Optional Schedule C business metadata captured during guided onboarding.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct BusinessProfile {
    /// Display or DBA name (e.g., `"Wiflo"` or `"Design Studio"`).
    pub business_name: String,
    /// Principal business activity description.
    pub principal_activity: String,
    /// Optional 6-digit NAICS / IRS principal business code.
    pub naics_code: Option<String>,
    /// Accounting method (`"cash"` or `"accrual"`).
    pub accounting_method: String,
    /// Owner slot (`"primary"` or `"spouse"`).
    pub owner: String,
    /// Whether any non-exempt contractor was paid `$600` or more requiring Form 1099-NEC.
    pub paid_contractors_over_600: bool,
    /// Whether the business claims a dedicated home office (Form 8829 or simplified).
    pub uses_home_office: bool,
    /// Whether standard mileage rate is tracked for business driving.
    pub uses_vehicle_standard_mileage: bool,
}

/// User-owned onboarding answers persisted only inside `_levi/profile.json`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct UserProfile {
    /// Schema revision integer for future migrations.
    pub schema_version: u32,
    /// Selected U.S. Federal filing status.
    pub filing_status: FilingStatus,
    /// Whether the household claims dependents.
    pub has_dependents: bool,
    /// Selected income, business, and asset categories.
    pub lifestyle_items: BTreeSet<LifestyleItem>,
    /// Optional mailing address for local PDF pre-fill.
    pub mailing_address: Option<MailingAddress>,
    /// Current 2-letter state of domicile (may differ from prior tax-year residence).
    #[serde(default)]
    pub domicile_state: Option<String>,
    /// Optional override for prior tax-year state of residence when different from current domicile.
    #[serde(default)]
    pub prior_year_residence_state: Option<String>,
    /// Optional note explaining a prior-year residence override (e.g., moved mid-year).
    #[serde(default)]
    pub prior_year_residence_override_note: Option<String>,
    /// Optional ISO date (`YYYY-MM-DD`) when the taxpayer moved to `domicile_state`.
    #[serde(default)]
    pub move_date: Option<String>,
    /// Whether standard mileage rate is claimed instead of actual fuel costs.
    pub vehicle_standard_mileage: bool,
    /// Optional per-dependent details for credit and QC/QR eligibility checks.
    #[serde(default)]
    pub dependents: Vec<DependentProfile>,
    /// Optional household upkeep summary for Head of Household verification.
    #[serde(default)]
    pub home_costs: Option<HomeCostSummary>,
    /// Whether taxpayer has an IRS Identity Protection PIN (IP PIN) for this filing season.
    #[serde(default)]
    pub has_ip_pin: bool,
    /// Whether the taxpayer entered their current-year 6-digit IP PIN locally.
    #[serde(default)]
    pub ip_pin_entered: bool,
    /// Whether the household has Form 1098-T qualified education expenses.
    #[serde(default)]
    pub has_education_expenses: bool,
    /// Primary taxpayer TIN classification.
    #[serde(default)]
    pub taxpayer_tin_kind: TinKind,
    /// Spouse TIN classification when filing jointly.
    #[serde(default)]
    pub spouse_tin_kind: TinKind,
    /// Prior IRS disallowance flags triggering Form 8862.
    #[serde(default)]
    pub prior_disallowance: PriorDisallowanceFlags,
    /// Whether primary taxpayer was age 65 or older at year-end (additional standard deduction).
    #[serde(default)]
    pub taxpayer_age_65_or_older: bool,
    /// Whether spouse was age 65 or older at year-end (additional standard deduction).
    #[serde(default)]
    pub spouse_age_65_or_older: bool,
    /// Whether primary taxpayer was legally blind at year-end.
    #[serde(default)]
    pub taxpayer_blind: bool,
    /// Whether spouse was legally blind at year-end.
    #[serde(default)]
    pub spouse_blind: bool,
    /// Whether someone else can claim the taxpayer as a dependent.
    #[serde(default)]
    pub can_be_claimed_as_dependent: bool,
    /// Explicit Form 1040 Page 1 Digital Assets answer (`Some(true)` = Yes, `Some(false)` = No).
    #[serde(default)]
    pub digital_assets_disposed: Option<bool>,
    /// Whether the household had Health Savings Account activity (Form 5498-SA / 1099-SA / 8889).
    #[serde(default)]
    pub has_hsa: bool,
    /// Whether anyone in the household had Marketplace health coverage (Form 1095-A / Form 8962).
    #[serde(default)]
    pub has_marketplace_1095a: bool,
    /// Whether student loan interest was paid (Form 1098-E).
    #[serde(default)]
    pub has_student_loan_interest: bool,
    /// Whether IRA, SEP, SIMPLE, or Solo 401(k) contributions were made.
    #[serde(default)]
    pub has_retirement_contributions: bool,
    /// Whether quarterly estimated federal payments (Form 1040-ES) were paid.
    #[serde(default)]
    pub has_estimated_tax_payments: bool,
    /// Whether child or dependent care expenses were paid so taxpayer/spouse could work (Form 2441).
    #[serde(default)]
    pub has_dependent_care_expenses: bool,
    /// Schedule C business details captured during onboarding.
    #[serde(default)]
    pub business_profiles: Vec<BusinessProfile>,
}

fn push_unique(target: &mut Vec<&'static str>, item: &'static str) {
    if !target.contains(&item) {
        target.push(item);
    }
}

impl UserProfile {
    /// Validates optional 2-letter domicile and prior-year residence state codes.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Profile`] if a supplied state code is not two ASCII letters.
    pub fn validate_residency_states(&mut self) -> Result<()> {
        if let Some(domicile) = self.domicile_state.as_deref() {
            let trimmed = domicile.trim();
            self.domicile_state = if trimmed.is_empty() {
                None
            } else {
                Some(validate_state_code(trimmed, "state of domicile")?)
            };
        }
        if let Some(prior_residence) = self.prior_year_residence_state.as_deref() {
            let trimmed = prior_residence.trim();
            self.prior_year_residence_state = if trimmed.is_empty() {
                None
            } else {
                Some(validate_state_code(
                    trimmed,
                    "prior-year state of residence",
                )?)
            };
        }
        Ok(())
    }

    /// Returns the effective 2-letter state of residence for `tax_year`, honoring
    /// any explicit prior-year override before falling back to `domicile_state`
    /// or `mailing_address.state`.
    #[must_use]
    pub fn effective_residence_state_for_year(
        &self,
        tax_year: i32,
        current_filing_year: i32,
    ) -> Option<&str> {
        if tax_year < current_filing_year
            && let Some(override_state) = self.prior_year_residence_state.as_deref()
            && !override_state.trim().is_empty()
        {
            return Some(override_state);
        }
        self.domicile_state
            .as_deref()
            .filter(|state| !state.trim().is_empty())
            .or_else(|| {
                self.mailing_address
                    .as_ref()
                    .map(|address| address.state.as_str())
            })
    }

    /// Returns ordered, deduplicated IRS forms activated by this profile (backward-compatible).
    #[must_use]
    pub fn active_forms(&self) -> Vec<&'static str> {
        self.active_forms_for_year(0)
    }

    /// Returns ordered, deduplicated IRS forms activated by this profile for `tax_year`.
    ///
    /// Includes year-scoped forms such as TY 2026+ `Schedule 3-A` when dependents or credits apply,
    /// plus `Form 8863`, `Form 8862`, `Form 2120`, and `Form 8332` when flagged.
    #[must_use]
    pub fn active_forms_for_year(&self, tax_year: i32) -> Vec<&'static str> {
        let mut forms = vec!["Form 1040"];
        for item in &self.lifestyle_items {
            let mapped: &[&str] = match item {
                LifestyleItem::W2 => &["Form 1040"],
                LifestyleItem::ScheduleC => &["Schedule C", "Schedule SE", "Form 8995"],
                LifestyleItem::EntityCorpPartnership => &["Schedule E (K-1)"],
                LifestyleItem::StocksRsus => &["Form 8949", "Schedule D", "Schedule B"],
                LifestyleItem::Crypto => &["Digital Assets Question", "Form 8949 (if disposed)"],
                LifestyleItem::RentalHomeowner => &["Schedule E / Schedule A"],
                LifestyleItem::SalesTaxSeller => &["Sales Tax Nexus Worksheet"],
            };
            for form in mapped {
                push_unique(&mut forms, form);
            }
        }
        if self.has_dependents || !self.dependents.is_empty() {
            push_unique(&mut forms, "Form 8812 (Child Tax Credit)");
        }
        if self.has_education_expenses {
            push_unique(&mut forms, "Form 8863 (Education Credits)");
        }
        if self.has_hsa {
            push_unique(&mut forms, "Form 8889 (HSA)");
        }
        if self.has_marketplace_1095a {
            push_unique(&mut forms, "Form 8962 (Marketplace 1095-A)");
        }
        if self.has_student_loan_interest {
            push_unique(&mut forms, "Schedule 1 (1098-E Student Loan)");
        }
        if self.has_dependent_care_expenses {
            push_unique(&mut forms, "Form 2441 (Dependent Care)");
        }
        if self
            .dependents
            .iter()
            .any(|dependent| dependent.has_form_8332_release)
        {
            push_unique(&mut forms, "Form 8332 (Release of Claim)");
        }
        if self
            .dependents
            .iter()
            .any(|dependent| dependent.has_multiple_support_agreement_2120)
        {
            push_unique(&mut forms, "Form 2120 (Multiple Support)");
        }
        if self.prior_disallowance.eitc_disallowed
            || self.prior_disallowance.child_tax_credit_disallowed
            || self.prior_disallowance.aotc_disallowed
        {
            push_unique(&mut forms, "Form 8862 (Credit Re-Claim)");
        }
        if tax_year >= 2026 {
            push_unique(&mut forms, "Schedule 3-A (TY 2026 EITC Check)");
        }
        forms
    }

    /// Returns non-fatal guidance notices for complex or out-of-scope items.
    #[must_use]
    pub fn scope_warnings(&self) -> Vec<&'static str> {
        let mut warnings = Vec::new();
        if self
            .lifestyle_items
            .contains(&LifestyleItem::EntityCorpPartnership)
        {
            warnings.push(
                "Corporate/partnership returns (1120-S, 1120, 1065) are out of scope for v1 auto-calculation; Levi will still organize an Audit Binder for CPA/EA handoff.",
            );
        }
        if self.lifestyle_items.contains(&LifestyleItem::Crypto) {
            warnings.push(
                "Own-wallet transfers and loan proceeds are not taxable sales; classify them separately before answering the Form 1040 Digital Assets question.",
            );
        }
        if self.has_marketplace_1095a {
            warnings.push(
                "Marketplace health insurance (Form 1095-A) requires Form 8962 reconciliation; omitting it causes automatic IRS processing delays.",
            );
        }
        if self.has_ip_pin && !self.ip_pin_entered {
            warnings.push(
                "An IRS IP PIN is flagged for this return; enter the current-year 6-digit PIN before filing to prevent immediate rejection.",
            );
        }
        warnings
    }
}

/// Pure path resolver for a user-selected Levi storage root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceLayout {
    /// Root folder chosen by the user (local drive or synced cloud folder).
    pub root: PathBuf,
}

impl WorkspaceLayout {
    /// Creates a new layout rooted at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the `_levi/` metadata directory path.
    #[must_use]
    pub fn meta_dir(&self) -> PathBuf {
        self.root.join("_levi")
    }

    /// Returns the `_levi/profile.json` file path.
    #[must_use]
    pub fn profile_path(&self) -> PathBuf {
        self.meta_dir().join("profile.json")
    }

    /// Returns the `_levi/classifier_data.md` file path.
    #[must_use]
    pub fn classifier_memory_path(&self) -> PathBuf {
        self.meta_dir().join("classifier_data.md")
    }

    /// Returns the `_levi/knowledge/` local Markdown knowledge-graph directory path.
    #[must_use]
    pub fn knowledge_dir(&self) -> PathBuf {
        self.meta_dir().join("knowledge")
    }

    /// Returns the `_levi/pii_vault.enc` encrypted personal-info vault path.
    #[must_use]
    pub fn pii_vault_path(&self) -> PathBuf {
        self.meta_dir().join("pii_vault.enc")
    }

    /// Returns the `_levi/merchant_cache.sqlite` local merchant lookup cache path.
    #[must_use]
    pub fn merchant_cache_path(&self) -> PathBuf {
        self.meta_dir().join("merchant_cache.sqlite")
    }

    /// Returns the `_levi/network_log.jsonl` outbound-byte audit log path.
    #[must_use]
    pub fn network_log_path(&self) -> PathBuf {
        self.meta_dir().join("network_log.jsonl")
    }

    /// Returns the `_levi/carryforwards.json` multi-year carryforward ledger path.
    #[must_use]
    pub fn carryforward_path(&self) -> PathBuf {
        self.meta_dir().join("carryforwards.json")
    }

    /// Returns the `<YYYY>/04_audit_binder/Books_Workbook.xlsx` deliverable path.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Profile`] if `tax_year` is outside `2000..=2100`.
    pub fn audit_workbook_path(&self, tax_year: i32) -> Result<PathBuf> {
        Ok(self
            .year_dir(tax_year)?
            .join("04_audit_binder")
            .join("Books_Workbook.xlsx"))
    }

    /// Returns the `<YYYY>/04_audit_binder/Tax_Summary.csv` preparer export path.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Profile`] if `tax_year` is outside `2000..=2100`.
    pub fn tax_summary_csv_path(&self, tax_year: i32) -> Result<PathBuf> {
        Ok(self
            .year_dir(tax_year)?
            .join("04_audit_binder")
            .join("Tax_Summary.csv"))
    }

    /// Returns the directory path for `tax_year`.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Profile`] if `tax_year` is outside `2000..=2100`.
    pub fn year_dir(&self, tax_year: i32) -> Result<PathBuf> {
        let valid = validation::validate_tax_year(
            tax_year,
            validation::DEFAULT_MIN_YEAR,
            validation::DEFAULT_MAX_YEAR,
            LeviError::Profile,
        )?;
        Ok(self.root.join(valid.to_string()))
    }

    /// Creates the clean `_levi/` and `<YYYY>/` folder hierarchy.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Profile`] for an invalid `tax_year` or
    /// [`LeviError::Io`] if directory creation fails.
    pub fn ensure_dirs(&self, tax_year: i32) -> Result<()> {
        let year = self.year_dir(tax_year)?;
        let mut directories = vec![
            self.meta_dir(),
            year.join("01_inbox"),
            year.join("03_working"),
            year.join("04_audit_binder"),
        ];
        for subdirectory in SOURCE_SUBDIRS {
            directories.push(year.join("02_source_docs").join(subdirectory));
        }
        for directory in directories {
            std::fs::create_dir_all(&directory).map_err(|source| LeviError::Io {
                path: directory,
                source,
            })?;
        }
        Ok(())
    }
}

/// Atomically persists `profile.json` inside the user's chosen `_levi/` folder.
///
/// # Errors
///
/// Returns [`LeviError::JsonParse`] if serialization fails or [`LeviError::Io`]
/// if the atomic write fails.
pub fn save_profile(layout: &WorkspaceLayout, profile: &UserProfile) -> Result<PathBuf> {
    let mut json =
        serde_json::to_string_pretty(profile).map_err(|source| LeviError::JsonParse {
            path: layout.profile_path(),
            source,
        })?;
    json.push('\n');
    let path = layout.profile_path();
    validation::atomic_write_text(&path, &json)?;
    Ok(path)
}

/// Loads and validates `profile.json` from the user's chosen `_levi/` folder.
///
/// # Errors
///
/// Returns [`LeviError::Io`], [`LeviError::JsonParse`], or
/// [`LeviError::Profile`] if the file cannot be read, decoded, or validated.
pub fn load_profile(layout: &WorkspaceLayout) -> Result<UserProfile> {
    let path = layout.profile_path();
    let map = validation::read_json_object(&path, LeviError::Profile)?;
    serde_json::from_value(serde_json::Value::Object(map)).map_err(|error| {
        LeviError::Profile(format!("invalid profile '{}': {error}", path.display()))
    })
}

/// Returns `true` when `profile.json` exists inside `root`.
#[must_use]
pub fn has_profile(root: &Path) -> bool {
    WorkspaceLayout::new(root).profile_path().is_file()
}
