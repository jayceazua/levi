//! Deterministic prior-year diff and filing-drift engine (`FR-8`).
//!
//! Compares two exact-decimal [`YearSnapshot`]s (`prior_year` vs. `current_year`)
//! to catch silent rollover errors before filing:
//! - mailing address and isolated `apt_unit` mismatches,
//! - bank routing/account changes,
//! - missing or newly added income forms (`W-2`, `1099-*`, `K-1`),
//! - category and merchant spending variance exceeding configurable thresholds,
//! - `Schedule L` beginning-vs-prior-ending balance-sheet breaks, and
//! - dropped or altered carryforwards (`QBI`, capital loss, NOL, basis).

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::profile::MailingAddress;

/// Serializable annual summary snapshot used as input to [`compare_years`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearSnapshot {
    /// Tax year represented by this snapshot.
    pub tax_year: i32,
    /// Optional structured mailing address with isolated `apt_unit`.
    #[serde(default)]
    pub mailing_address: Option<MailingAddress>,
    /// Current 2-letter state of domicile for this snapshot (independent of mailing state).
    #[serde(default)]
    pub domicile_state: Option<String>,
    /// Effective 2-letter state of residence for this tax year (supports prior-year override).
    #[serde(default)]
    pub residence_state: Option<String>,
    /// Last 4 digits of direct-deposit routing number, if present.
    #[serde(default)]
    pub routing_last4: Option<String>,
    /// Last 4 digits of direct-deposit account number, if present.
    #[serde(default)]
    pub account_last4: Option<String>,
    /// Normalized income form identifiers (e.g., `"W-2:acme-corp"`).
    #[serde(default)]
    pub income_forms: BTreeSet<String>,
    /// Exact category totals keyed by line or category label.
    #[serde(default)]
    pub category_totals: BTreeMap<String, Decimal>,
    /// Exact merchant totals keyed by normalized merchant name.
    #[serde(default)]
    pub merchant_totals: BTreeMap<String, Decimal>,
    /// Ending `Schedule L` total assets/equity for this year (when applicable).
    #[serde(default)]
    pub schedule_l_ending: Option<Decimal>,
    /// Beginning `Schedule L` total assets/equity for this year (when applicable).
    #[serde(default)]
    pub schedule_l_beginning: Option<Decimal>,
    /// Carryforward balances entering this year (e.g., `"qbi_loss"`).
    #[serde(default)]
    pub carryforwards_in: BTreeMap<String, Decimal>,
    /// Carryforward balances exiting this year into the following year.
    #[serde(default)]
    pub carryforwards_out: BTreeMap<String, Decimal>,
}

/// Materiality thresholds for category and merchant variance alerts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffThresholds {
    /// Minimum absolute dollar delta required to flag a variance.
    pub min_dollar_delta: Decimal,
    /// Minimum fractional delta required (e.g., `0.25` = 25%).
    pub min_pct_delta: Decimal,
}

impl Default for DiffThresholds {
    fn default() -> Self {
        Self {
            min_dollar_delta: Decimal::from(250),
            min_pct_delta: Decimal::new(25, 2),
        }
    }
}

/// Severity assigned to a year-over-year drift finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriftSeverity {
    /// Informational change (e.g., newly added vendor or income form).
    Info,
    /// Requires review before filing (e.g., missing form, material variance).
    Warning,
    /// High-risk rollover or balance-sheet break (address, bank, Schedule L).
    Critical,
}

/// Category of drift detected between two tax years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriftKind {
    /// Street, city, state, or postal code changed.
    AddressChanged,
    /// Apartment/unit number added, removed, or modified.
    AptUnitChanged,
    /// Prior-year state of residence differs from current-year residence or domicile.
    ResidenceStateChanged,
    /// Explicit override separates prior-year state of residence from current domicile.
    StateOverrideActive,
    /// Direct-deposit routing or account last-4 changed.
    BankAccountChanged,
    /// Form reported in prior year is missing in current year.
    MissingIncomeForm,
    /// New income form appeared in current year.
    NewIncomeForm,
    /// Category total moved beyond materiality thresholds.
    CategoryVariance,
    /// Recurring/material merchant present in current year only.
    NewMerchant,
    /// Material merchant from prior year disappeared in current year.
    DroppedMerchant,
    /// Prior ending `Schedule L` does not equal current beginning `Schedule L`.
    ScheduleLBeginningMismatch,
    /// Prior outgoing carryforward does not equal current incoming carryforward.
    CarryforwardMismatch,
}

/// Single deterministic finding produced by [`compare_years`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriftFinding {
    /// Severity level for sorting and UI filtering.
    pub severity: DriftSeverity,
    /// Specific drift classification.
    pub kind: DriftKind,
    /// Subject identifier (e.g., `"Sch C · Hosting"`, `"W-2:acme-corp"`).
    pub key: String,
    /// Formatted prior-year value, when applicable.
    pub prior_value: Option<String>,
    /// Formatted current-year value, when applicable.
    pub current_value: Option<String>,
    /// Exact dollar delta (`current - prior`), when numeric.
    pub delta: Option<Decimal>,
    /// Exact fractional change (`(current - prior) / |prior|`), rounded to 4 decimals.
    pub pct_delta: Option<Decimal>,
    /// Plain-English explanation safe for direct display in UI and audit binders.
    pub message: String,
}

/// Aggregate result returned by [`compare_years`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearDiffReport {
    /// Prior (baseline) tax year.
    pub prior_year: i32,
    /// Current (draft) tax year.
    pub current_year: i32,
    /// Ordered findings (Critical first, then Warning, then Info).
    pub findings: Vec<DriftFinding>,
    /// Count of `Critical` findings.
    pub critical_count: usize,
    /// Count of `Warning` findings.
    pub warning_count: usize,
    /// Count of `Info` findings.
    pub info_count: usize,
}

fn format_street_line(addr: &MailingAddress) -> String {
    format!(
        "{}, {}, {} {}",
        addr.street, addr.city, addr.state, addr.postal_code
    )
}

fn check_address(prior: &YearSnapshot, current: &YearSnapshot, findings: &mut Vec<DriftFinding>) {
    let (Some(prior_addr), Some(current_addr)) = (&prior.mailing_address, &current.mailing_address)
    else {
        return;
    };
    let prior_line = format_street_line(prior_addr);
    let current_line = format_street_line(current_addr);
    if !prior_line.eq_ignore_ascii_case(&current_line) {
        findings.push(DriftFinding {
            severity: DriftSeverity::Critical,
            kind: DriftKind::AddressChanged,
            key: "mailing_address".into(),
            prior_value: Some(prior_line.clone()),
            current_value: Some(current_line.clone()),
            delta: None,
            pct_delta: None,
            message: format!(
                "Mailing address changed from '{prior_line}' to '{current_line}'. Confirm IRS address records (Form 8822) to avoid verification delays."
            ),
        });
    }
    if prior_addr.apt_unit != current_addr.apt_unit {
        let prior_apt = prior_addr.apt_unit.clone().unwrap_or_else(|| "none".into());
        let current_apt = current_addr
            .apt_unit
            .clone()
            .unwrap_or_else(|| "none".into());
        findings.push(DriftFinding {
            severity: DriftSeverity::Critical,
            kind: DriftKind::AptUnitChanged,
            key: "mailing_address.apt_unit".into(),
            prior_value: Some(prior_apt.clone()),
            current_value: Some(current_apt.clone()),
            delta: None,
            pct_delta: None,
            message: format!(
                "Apartment/unit changed from '{prior_apt}' to '{current_apt}'. Verify prior-year rollover did not add or drop a unit number."
            ),
        });
    }
}

#[derive(PartialEq, Eq)]
struct BankAccountReference<'snapshot> {
    routing_last4: Option<&'snapshot str>,
    account_last4: Option<&'snapshot str>,
}

impl<'snapshot> BankAccountReference<'snapshot> {
    fn from_snapshot(snapshot: &'snapshot YearSnapshot) -> Self {
        Self {
            routing_last4: snapshot.routing_last4.as_deref(),
            account_last4: snapshot.account_last4.as_deref(),
        }
    }

    fn is_present(&self) -> bool {
        self.routing_last4.is_some() || self.account_last4.is_some()
    }

    fn format_label(&self) -> String {
        format!(
            "routing …{} / acct …{}",
            self.routing_last4.unwrap_or("????"),
            self.account_last4.unwrap_or("????")
        )
    }
}

fn check_bank(prior: &YearSnapshot, current: &YearSnapshot, findings: &mut Vec<DriftFinding>) {
    let prior_bank = BankAccountReference::from_snapshot(prior);
    let current_bank = BankAccountReference::from_snapshot(current);
    if (prior_bank.is_present() || current_bank.is_present()) && prior_bank != current_bank {
        let prior_label = prior_bank.format_label();
        let current_label = current_bank.format_label();
        findings.push(DriftFinding {
            severity: DriftSeverity::Critical,
            kind: DriftKind::BankAccountChanged,
            key: "direct_deposit".into(),
            prior_value: Some(prior_label.clone()),
            current_value: Some(current_label.clone()),
            delta: None,
            pct_delta: None,
            message: format!(
                "Direct-deposit bank details changed ({prior_label} → {current_label}). Confirm Lines 35b–35d before filing."
            ),
        });
    }
}

fn check_forms(prior: &YearSnapshot, current: &YearSnapshot, findings: &mut Vec<DriftFinding>) {
    for missing in prior.income_forms.difference(&current.income_forms) {
        findings.push(DriftFinding {
            severity: DriftSeverity::Warning,
            kind: DriftKind::MissingIncomeForm,
            key: missing.clone(),
            prior_value: Some("present".into()),
            current_value: Some("missing".into()),
            delta: None,
            pct_delta: None,
            message: format!(
                "Income form '{missing}' was reported in TY {} but is missing in TY {}.",
                prior.tax_year, current.tax_year
            ),
        });
    }
    for added in current.income_forms.difference(&prior.income_forms) {
        findings.push(DriftFinding {
            severity: DriftSeverity::Info,
            kind: DriftKind::NewIncomeForm,
            key: added.clone(),
            prior_value: Some("absent".into()),
            current_value: Some("present".into()),
            delta: None,
            pct_delta: None,
            message: format!(
                "New income form '{added}' appeared in TY {}.",
                current.tax_year
            ),
        });
    }
}

fn check_totals_map(
    prior_map: &BTreeMap<String, Decimal>,
    current_map: &BTreeMap<String, Decimal>,
    thresholds: DiffThresholds,
    is_merchant: bool,
    findings: &mut Vec<DriftFinding>,
) {
    let keys: BTreeSet<&String> = prior_map.keys().chain(current_map.keys()).collect();
    for key in keys {
        let prior_val = prior_map.get(key).copied().unwrap_or(Decimal::ZERO);
        let current_val = current_map.get(key).copied().unwrap_or(Decimal::ZERO);
        let delta = current_val - prior_val;
        if delta.abs() < thresholds.min_dollar_delta {
            continue;
        }
        let pct_delta = if prior_val.is_zero() {
            None
        } else {
            Some((delta / prior_val.abs()).round_dp(4))
        };

        if let Some(pct) = pct_delta
            && pct.abs() < thresholds.min_pct_delta
        {
            continue;
        }

        let (severity, kind, message) = if is_merchant && prior_val.is_zero() {
            (
                DriftSeverity::Info,
                DriftKind::NewMerchant,
                format!("New merchant '{key}' totaling ${current_val} this year."),
            )
        } else if is_merchant && current_val.is_zero() {
            (
                DriftSeverity::Warning,
                DriftKind::DroppedMerchant,
                format!("Prior merchant '{key}' (${prior_val}) is absent this year."),
            )
        } else {
            let pct_note = pct_delta.map_or_else(
                || "new balance".into(),
                |ratio| format!("{:.1}%", ratio * Decimal::from(100)),
            );
            (
                DriftSeverity::Warning,
                DriftKind::CategoryVariance,
                format!(
                    "'{key}' shifted from ${prior_val} to ${current_val} (Δ ${delta}, {pct_note})."
                ),
            )
        };

        findings.push(DriftFinding {
            severity,
            kind,
            key: key.clone(),
            prior_value: Some(format!("${prior_val}")),
            current_value: Some(format!("${current_val}")),
            delta: Some(delta),
            pct_delta,
            message,
        });
    }
}

fn check_continuity(
    prior: &YearSnapshot,
    current: &YearSnapshot,
    findings: &mut Vec<DriftFinding>,
) {
    if let (Some(prior_ending), Some(current_beginning)) =
        (prior.schedule_l_ending, current.schedule_l_beginning)
        && prior_ending != current_beginning
    {
        let delta = current_beginning - prior_ending;
        findings.push(DriftFinding {
            severity: DriftSeverity::Critical,
            kind: DriftKind::ScheduleLBeginningMismatch,
            key: "schedule_l.rollforward".into(),
            prior_value: Some(format!("${prior_ending}")),
            current_value: Some(format!("${current_beginning}")),
            delta: Some(delta),
            pct_delta: None,
            message: format!(
                "Schedule L break: TY {} ending (${prior_ending}) != TY {} beginning (${current_beginning}).",
                prior.tax_year, current.tax_year
            ),
        });
    }

    let keys: BTreeSet<&String> = prior
        .carryforwards_out
        .keys()
        .chain(current.carryforwards_in.keys())
        .collect();
    for key in keys {
        let prior_out = prior
            .carryforwards_out
            .get(key)
            .copied()
            .unwrap_or(Decimal::ZERO);
        let current_in = current
            .carryforwards_in
            .get(key)
            .copied()
            .unwrap_or(Decimal::ZERO);
        if prior_out != current_in {
            findings.push(DriftFinding {
                severity: DriftSeverity::Warning,
                kind: DriftKind::CarryforwardMismatch,
                key: format!("carryforward:{key}"),
                prior_value: Some(format!("${prior_out}")),
                current_value: Some(format!("${current_in}")),
                delta: Some(current_in - prior_out),
                pct_delta: None,
                message: format!(
                    "Carryforward '{key}' exited TY {} at ${prior_out} but entered TY {} at ${current_in}.",
                    prior.tax_year, current.tax_year
                ),
            });
        }
    }
}

fn normalize_state(candidate: Option<&str>) -> Option<String> {
    candidate
        .map(|raw_state| raw_state.trim().to_uppercase())
        .filter(|trimmed| !trimmed.is_empty())
}

fn check_residency_state(
    prior: &YearSnapshot,
    current: &YearSnapshot,
    findings: &mut Vec<DriftFinding>,
) {
    let prior_residence = normalize_state(prior.residence_state.as_deref()).or_else(|| {
        prior
            .mailing_address
            .as_ref()
            .map(|address| address.state.to_uppercase())
    });
    let current_domicile = normalize_state(current.domicile_state.as_deref())
        .or_else(|| normalize_state(current.residence_state.as_deref()))
        .or_else(|| {
            current
                .mailing_address
                .as_ref()
                .map(|address| address.state.to_uppercase())
        });
    let current_residence =
        normalize_state(current.residence_state.as_deref()).or_else(|| current_domicile.clone());

    if let (Some(domicile), Some(residence)) = (&current_domicile, &current_residence)
        && domicile != residence
    {
        findings.push(DriftFinding {
            severity: DriftSeverity::Warning,
            kind: DriftKind::StateOverrideActive,
            key: "residency.override".into(),
            prior_value: Some(domicile.clone()),
            current_value: Some(residence.clone()),
            delta: None,
            pct_delta: None,
            message: format!(
                "State override active for TY {}: domicile is {domicile}, residence is {residence}. Verify state filing obligations separately.",
                current.tax_year
            ),
        });
    }

    if let (Some(prior_state), Some(current_state)) = (&prior_residence, &current_residence)
        && prior_state != current_state
    {
        findings.push(DriftFinding {
            severity: DriftSeverity::Critical,
            kind: DriftKind::ResidenceStateChanged,
            key: "residency.state".into(),
            prior_value: Some(prior_state.clone()),
            current_value: Some(current_state.clone()),
            delta: None,
            pct_delta: None,
            message: format!(
                "State of residence changed from {prior_state} (TY {}) to {current_state} (TY {}). Confirm prior-year returns keep {prior_state} instead of silently rolling over {current_state}.",
                prior.tax_year, current.tax_year
            ),
        });
    }
}

/// Compares `prior` against `current` using exact decimal arithmetic.
///
/// # Errors
///
/// Returns [`LeviError::PriorYearDiff`] if `current.tax_year < prior.tax_year`
/// or if either materiality threshold is negative.
pub fn compare_years(
    prior: &YearSnapshot,
    current: &YearSnapshot,
    thresholds: DiffThresholds,
) -> Result<YearDiffReport> {
    if current.tax_year < prior.tax_year {
        return Err(LeviError::PriorYearDiff(format!(
            "current year ({}) cannot precede prior year ({})",
            current.tax_year, prior.tax_year
        )));
    }
    if thresholds.min_dollar_delta.is_sign_negative() || thresholds.min_pct_delta.is_sign_negative()
    {
        return Err(LeviError::PriorYearDiff(
            "diff thresholds must be non-negative".into(),
        ));
    }

    let mut findings = Vec::new();
    check_address(prior, current, &mut findings);
    check_residency_state(prior, current, &mut findings);
    check_bank(prior, current, &mut findings);
    check_forms(prior, current, &mut findings);
    check_totals_map(
        &prior.category_totals,
        &current.category_totals,
        thresholds,
        false,
        &mut findings,
    );
    check_totals_map(
        &prior.merchant_totals,
        &current.merchant_totals,
        thresholds,
        true,
        &mut findings,
    );
    check_continuity(prior, current, &mut findings);

    // Sort highest severity first, then deterministically by key.
    findings.sort_by(|left, right| {
        right
            .severity
            .cmp(&left.severity)
            .then_with(|| left.key.cmp(&right.key))
    });

    let critical_count = findings
        .iter()
        .filter(|finding| finding.severity == DriftSeverity::Critical)
        .count();
    let warning_count = findings
        .iter()
        .filter(|finding| finding.severity == DriftSeverity::Warning)
        .count();
    let info_count = findings
        .iter()
        .filter(|finding| finding.severity == DriftSeverity::Info)
        .count();

    Ok(YearDiffReport {
        prior_year: prior.tax_year,
        current_year: current.tax_year,
        findings,
        critical_count,
        warning_count,
        info_count,
    })
}
