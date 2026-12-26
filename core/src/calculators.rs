//! Free offline federal tax calculators backed by exact `Decimal` math.
//!
//! All annual tax brackets, standard deductions, wage bases, and statutory FICA
//! rates are loaded directly from [`TaxYearRules`] (resolved from
//! `rules/common/federal_baseline.json` + `rules/<year>.json`) so future tax
//! years can be added purely as data without recompiling Rust.

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::profile::FilingStatus;
use crate::rules::{PayrollFicaRules, TaxBracket, TaxYearRules};

const DEDUCTIBLE_SELF_EMPLOYMENT_DIVISOR: i64 = 2;
const QUARTERS_PER_YEAR: i64 = 4;
const EMANCIPATION_DAY_MONTH: u32 = 4;
const EMANCIPATION_DAY_OF_MONTH: u32 = 16;
const JANUARY_MONTH: u32 = 1;
const MLK_WINDOW_START_DAY: u32 = 15;
const MLK_WINDOW_END_DAY: u32 = 21;

/// Output of the bracket-by-bracket federal income tax estimator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncomeTaxEstimate {
    /// Tax year applied.
    pub tax_year: i32,
    /// Standard deduction drawn from `TaxYearRules`.
    pub standard_deduction: Decimal,
    /// Taxable income (`max(0, gross_income - pre_tax - standard_deduction)`).
    pub taxable_income: Decimal,
    /// Total federal income tax computed progressively.
    pub federal_tax: Decimal,
    /// Top marginal tax rate (e.g., `0.22`).
    pub marginal_rate: Decimal,
    /// Effective tax rate vs. gross income (`0` when gross <= 0).
    pub effective_rate: Decimal,
    /// Refund (positive) or balance owed (negative).
    pub refund_or_owed: Decimal,
}

/// Output of the paycheck / FICA take-home calculator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaycheckEstimate {
    /// Gross pay for the period.
    pub gross_pay: Decimal,
    /// Employee Social Security withholding (capped at annual wage base).
    pub social_security: Decimal,
    /// Employee Medicare withholding (base + Additional Medicare Tax above employer threshold).
    pub medicare: Decimal,
    /// Estimated federal income tax withholding for the period.
    pub federal_withholding: Decimal,
    /// Estimated net take-home pay.
    pub net_pay: Decimal,
}

/// Output of the `1099` self-employment & quarterly `1040-ES` calculator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfEmploymentEstimate {
    /// Net earnings subject to SE tax (`net_profit * net_earnings_factor`).
    pub taxable_se_earnings: Decimal,
    /// Social Security portion of SE tax (capped by remaining wage base after W-2).
    pub social_security_tax: Decimal,
    /// Base Medicare portion of SE tax (before Additional Medicare Tax).
    pub medicare_tax: Decimal,
    /// Form 8959 Additional Medicare Tax (`0.9%` above filing-status threshold).
    pub additional_medicare_tax: Decimal,
    /// Combined self-employment tax (`Social Security + Medicare + Additional Medicare`).
    pub total_se_tax: Decimal,
    /// Deductible one-half of base SE tax (`(Social Security + Medicare) / 2`, `Schedule 1` Line 15).
    /// Excludes the `0.9%` Additional Medicare Tax per IRC §164(f).
    pub deductible_half: Decimal,
    /// Suggested quarterly `1040-ES` installment (`(total_se_tax + estimated_income_tax) / 4`).
    pub quarterly_estimated_payment: Decimal,
}

/// Single federal tax deadline entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxDeadline {
    /// ISO date string (`YYYY-MM-DD`).
    pub due_date: String,
    /// Human-readable label (e.g., `"Q1 Estimated Tax Due"`).
    pub label: String,
    /// Form reference (e.g., `"Form 1040-ES"`).
    pub form_ref: String,
}

fn require_payroll_fica(rules: &TaxYearRules) -> Result<&PayrollFicaRules> {
    rules.payroll_fica.as_ref().ok_or_else(|| {
        LeviError::Calculator(format!(
            "tax year {} rule pack is missing 'payroll_fica' parameters (extend common/federal_baseline)",
            rules.tax_year
        ))
    })
}

fn require_brackets(rules: &TaxYearRules, filing: FilingStatus) -> Result<&[TaxBracket]> {
    rules
        .ordinary_brackets
        .get(&filing)
        .map(Vec::as_slice)
        .filter(|brackets| !brackets.is_empty())
        .ok_or_else(|| {
            LeviError::Calculator(format!(
                "tax year {} rule pack is missing ordinary-income bracket schedule for {filing:?}",
                rules.tax_year
            ))
        })
}

fn progressive_brackets(
    rules: &TaxYearRules,
    taxable_income: Decimal,
    filing: FilingStatus,
) -> Result<(Decimal, Decimal)> {
    let brackets = require_brackets(rules, filing)?;
    let mut remaining_income = taxable_income.max(Decimal::ZERO);
    let mut previous_cap = Decimal::ZERO;
    let mut cumulative_tax = Decimal::ZERO;
    let mut marginal_rate = brackets[0].rate;

    for bracket in brackets {
        if remaining_income <= Decimal::ZERO {
            break;
        }
        let bracket_slice = match bracket.upper_bound {
            None => remaining_income,
            Some(upper_bound) => {
                remaining_income.min((upper_bound - previous_cap).max(Decimal::ZERO))
            }
        };
        cumulative_tax += bracket_slice * bracket.rate;
        remaining_income -= bracket_slice;
        if let Some(upper_bound) = bracket.upper_bound {
            previous_cap = upper_bound;
        }
        marginal_rate = bracket.rate;
    }

    Ok((cumulative_tax.round_dp(2), marginal_rate))
}

/// Estimates federal income tax and refund/owed using `rules` standard deduction
/// and ordinary-income brackets loaded from `TaxYearRules`.
///
/// # Errors
///
/// Returns [`LeviError::Calculator`] if `rules` lacks the selected `filing` status
/// standard deduction or bracket schedule, or if `pre_tax_deductions` /
/// `withholding` is negative.
pub fn estimate_income_tax(
    rules: &TaxYearRules,
    filing: FilingStatus,
    gross_income: Decimal,
    pre_tax_deductions: Decimal,
    withholding: Decimal,
) -> Result<IncomeTaxEstimate> {
    if pre_tax_deductions.is_sign_negative() || withholding.is_sign_negative() {
        return Err(LeviError::Calculator(
            "pre_tax_deductions and withholding must be non-negative".into(),
        ));
    }
    let standard_deduction = rules
        .standard_deduction
        .get(&filing)
        .copied()
        .ok_or_else(|| LeviError::Calculator("filing status missing from rule pack".into()))?;
    let taxable_income =
        (gross_income - pre_tax_deductions - standard_deduction).max(Decimal::ZERO);
    let (federal_tax, marginal_rate) = progressive_brackets(rules, taxable_income, filing)?;
    let effective_rate = if gross_income > Decimal::ZERO {
        (federal_tax / gross_income).round_dp(4)
    } else {
        Decimal::ZERO
    };
    Ok(IncomeTaxEstimate {
        tax_year: rules.tax_year,
        standard_deduction,
        taxable_income: taxable_income.round_dp(2),
        federal_tax,
        marginal_rate,
        effective_rate,
        refund_or_owed: (withholding - federal_tax).round_dp(2),
    })
}

/// Estimates a single paycheck breakdown honoring the annual Social Security cap
/// and FICA rates loaded from `rules`.
///
/// Per IRS Form W-4 / Notice 1036, employer Additional Medicare Tax withholding
/// starts at the employer threshold regardless of filing status (Form 8959
/// reconciles filing-status thresholds on the annual return).
///
/// # Errors
///
/// Returns [`LeviError::Calculator`] if `pay_periods == 0`, amounts are negative,
/// or `rules` is missing `payroll_fica` or bracket data.
pub fn estimate_paycheck(
    rules: &TaxYearRules,
    filing: FilingStatus,
    annual_salary: Decimal,
    year_to_date_gross_before: Decimal,
    pay_periods: u32,
    per_period_pre_tax: Decimal,
) -> Result<PaycheckEstimate> {
    if pay_periods == 0
        || annual_salary.is_sign_negative()
        || year_to_date_gross_before.is_sign_negative()
    {
        return Err(LeviError::Calculator(
            "pay_periods must be positive and salary/year_to_date_gross_before non-negative".into(),
        ));
    }
    let payroll_fica = require_payroll_fica(rules)?;
    let period_count = Decimal::from(pay_periods);
    let gross_pay = (annual_salary / period_count).round_dp(2);
    let wage_base = rules.self_employment.social_security_wage_base;
    let remaining_social_security_cap = (wage_base - year_to_date_gross_before).max(Decimal::ZERO);
    let taxable_social_security_wages = gross_pay.min(remaining_social_security_cap);
    let social_security =
        (taxable_social_security_wages * payroll_fica.employee_social_security_rate).round_dp(2);

    let base_medicare_tax = (gross_pay * payroll_fica.employee_medicare_rate).round_dp(2);
    let additional_medicare_wages = ((year_to_date_gross_before + gross_pay)
        - payroll_fica.employer_withholding_threshold)
        .max(Decimal::ZERO)
        .min(gross_pay);
    let medicare = base_medicare_tax
        + (additional_medicare_wages * payroll_fica.additional_medicare_rate).round_dp(2);

    let annual_pre_tax = per_period_pre_tax * period_count;
    let annual_tax =
        estimate_income_tax(rules, filing, annual_salary, annual_pre_tax, Decimal::ZERO)?;
    let federal_withholding = (annual_tax.federal_tax / period_count).round_dp(2);
    let net_pay =
        (gross_pay - per_period_pre_tax - social_security - medicare - federal_withholding)
            .round_dp(2);

    Ok(PaycheckEstimate {
        gross_pay,
        social_security,
        medicare,
        federal_withholding,
        net_pay,
    })
}

/// Computes the extra `W-4` Step 4(c) withholding needed per remaining paycheck.
///
/// # Errors
///
/// Returns [`LeviError::Calculator`] if `remaining_paychecks == 0`.
pub fn recommend_w4_extra_per_paycheck(
    projected_total_tax: Decimal,
    withheld_to_date: Decimal,
    baseline_remaining_withholding: Decimal,
    remaining_paychecks: u32,
) -> Result<Decimal> {
    if remaining_paychecks == 0 {
        return Err(LeviError::Calculator(
            "remaining_paychecks must be positive".into(),
        ));
    }
    let shortfall = (projected_total_tax - withheld_to_date - baseline_remaining_withholding)
        .max(Decimal::ZERO);
    Ok((shortfall / Decimal::from(remaining_paychecks)).round_dp(2))
}

/// Estimates `1099` self-employment tax (including Form 8959 `0.9%` Additional Medicare Tax)
/// and quarterly `1040-ES` payments using statutory rates loaded from `rules`.
///
/// `prior_w2_ss_wages` is also used as a conservative proxy for combined W-2 Medicare wages
/// when separate Box 5 wages are not supplied.
///
/// # Errors
///
/// Returns [`LeviError::Calculator`] if `prior_w2_ss_wages` is negative or `rules`
/// is missing `payroll_fica` parameters.
pub fn estimate_self_employment(
    rules: &TaxYearRules,
    filing: FilingStatus,
    net_profit: Decimal,
    prior_w2_ss_wages: Decimal,
    estimated_income_tax: Decimal,
) -> Result<SelfEmploymentEstimate> {
    if prior_w2_ss_wages.is_sign_negative() {
        return Err(LeviError::Calculator(
            "prior_w2_ss_wages must be non-negative".into(),
        ));
    }
    let payroll_fica = require_payroll_fica(rules)?;
    let additional_medicare_threshold = payroll_fica
        .additional_medicare_thresholds
        .get(&filing)
        .copied()
        .ok_or_else(|| {
            LeviError::Calculator(format!(
                "tax year {} rule pack missing Additional Medicare threshold for {filing:?}",
                rules.tax_year
            ))
        })?;
    let self_employment_rules = &rules.self_employment;
    let taxable_earnings =
        (net_profit.max(Decimal::ZERO) * self_employment_rules.net_earnings_factor).round_dp(2);
    let remaining_social_security_cap =
        (self_employment_rules.social_security_wage_base - prior_w2_ss_wages).max(Decimal::ZERO);
    let social_security_tax = (taxable_earnings.min(remaining_social_security_cap)
        * self_employment_rules.social_security_rate)
        .round_dp(2);
    let medicare_tax = (taxable_earnings * self_employment_rules.medicare_rate).round_dp(2);

    let additional_medicare_earnings = ((prior_w2_ss_wages + taxable_earnings)
        - additional_medicare_threshold)
        .max(Decimal::ZERO)
        .min(taxable_earnings);
    let additional_medicare_tax =
        (additional_medicare_earnings * payroll_fica.additional_medicare_rate).round_dp(2);

    let base_self_employment_tax = social_security_tax + medicare_tax;
    let deductible_half =
        (base_self_employment_tax / Decimal::from(DEDUCTIBLE_SELF_EMPLOYMENT_DIVISOR)).round_dp(2);
    let total_se_tax = base_self_employment_tax + additional_medicare_tax;
    let quarterly_estimated_payment = ((total_se_tax + estimated_income_tax.max(Decimal::ZERO))
        / Decimal::from(QUARTERS_PER_YEAR))
    .round_dp(2);

    Ok(SelfEmploymentEstimate {
        taxable_se_earnings: taxable_earnings,
        social_security_tax,
        medicare_tax,
        additional_medicare_tax,
        total_se_tax,
        deductible_half,
        quarterly_estimated_payment,
    })
}

/// Returns the observed date of DC Emancipation Day (April 16; shifted to Friday when Saturday
/// or Monday when Sunday) for IRC §7503 April 15 filing-deadline rules.
fn dc_emancipation_day_observed(year: i32) -> Option<NaiveDate> {
    let date = NaiveDate::from_ymd_opt(year, EMANCIPATION_DAY_MONTH, EMANCIPATION_DAY_OF_MONTH)?;
    Some(match date.weekday() {
        Weekday::Sat => date - Duration::days(1),
        Weekday::Sun => date + Duration::days(1),
        _ => date,
    })
}

/// Checks whether `date` is a holiday that shifts standard federal filing dates under IRC §7503
/// (DC Emancipation Day observed for April deadlines; MLK Jr. Day for January 15).
fn is_irc_7503_holiday(date: NaiveDate) -> bool {
    let is_mlk_day = date.month() == JANUARY_MONTH
        && date.weekday() == Weekday::Mon
        && (MLK_WINDOW_START_DAY..=MLK_WINDOW_END_DAY).contains(&date.day());
    let is_emancipation_day = date.month() == EMANCIPATION_DAY_MONTH
        && dc_emancipation_day_observed(date.year()) == Some(date);
    is_mlk_day || is_emancipation_day
}

/// Shifts a statutory due date to the next business day under IRC §7503.
fn shift_irc_7503(raw_date: NaiveDate) -> NaiveDate {
    let mut candidate = raw_date;
    while matches!(candidate.weekday(), Weekday::Sat | Weekday::Sun)
        || is_irc_7503_holiday(candidate)
    {
        candidate += Duration::days(1);
    }
    candidate
}

fn format_shifted_deadline(year: i32, month: u32, day: u32) -> String {
    let raw_date =
        NaiveDate::from_ymd_opt(year, month, day).expect("hardcoded statutory deadline date");
    shift_irc_7503(raw_date).format("%Y-%m-%d").to_string()
}

/// Returns standard federal filing and estimated-tax deadlines for `tax_year`,
/// shifted forward to the next business day under IRC §7503 for weekends,
/// DC Emancipation Day (April 16 observed), and MLK Jr. Day (January 15).
#[must_use]
pub fn federal_deadlines(tax_year: i32) -> Vec<TaxDeadline> {
    let next_year = tax_year + 1;
    vec![
        TaxDeadline {
            due_date: format_shifted_deadline(tax_year, 3, 15),
            label: "S-Corp & Partnership Return Due".into(),
            form_ref: "Forms 1120-S / 1065".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(tax_year, 4, 15),
            label: "Q1 Estimated Tax Due".into(),
            form_ref: "Form 1040-ES".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(tax_year, 6, 15),
            label: "Q2 Estimated Tax Due".into(),
            form_ref: "Form 1040-ES".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(tax_year, 9, 15),
            label: "Q3 Estimated Tax & Extended Pass-Through Due".into(),
            form_ref: "Form 1040-ES / 1065 / 1120-S".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(next_year, 1, 15),
            label: "Q4 Estimated Tax Due".into(),
            form_ref: "Form 1040-ES".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(next_year, 1, 31),
            label: "W-2 & 1099-NEC Furnished to Taxpayer".into(),
            form_ref: "Forms W-2 / 1099-NEC".into(),
        },
        TaxDeadline {
            due_date: format!("{next_year}-02-15"),
            label: "PATH Act EITC / ACTC Refund Hold Ends".into(),
            form_ref: "IRC §6402(m)".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(next_year, 4, 15),
            label: "Individual Return / Extension Due".into(),
            form_ref: "Form 1040 / 4868".into(),
        },
        TaxDeadline {
            due_date: format_shifted_deadline(next_year, 10, 15),
            label: "Extended Individual Return Due".into(),
            form_ref: "Form 1040".into(),
        },
    ]
}
