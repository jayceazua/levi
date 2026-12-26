//! Deterministic pass-through entity tax engine for **Form 1120-S** (S-Corporation)
//! and **Form 1065** (Partnership / Multi-Member LLC), including per-owner
//! **Schedule K-1**, **Schedule M-2 (AAA)**, **Form 7203** Shareholder Stock &
//! Debt Basis, `Rev. Rul. 74-44` reasonable-compensation checks, partner capital
//! account rollforwards (`IRC §704(b)`), and S-Corp vs. Schedule C tax savings.
//!
//! All monetary calculations use exact [`Decimal`] arithmetic — never floats.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

const SS_WAGE_BASE_2025: i64 = 176_100;

/// Single S-Corporation shareholder definition for `Form 1120-S` K-1 & `Form 7203`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SCorpShareholderInput {
    /// Shareholder legal name.
    pub name: String,
    /// Ownership percentage in `[0, 100]` (e.g., `100` or `60`).
    pub ownership_pct: Decimal,
    /// Beginning-of-year stock basis (`Form 7203 Part I, Line 1`).
    pub beginning_stock_basis: Decimal,
    /// Capital contributions made during the tax year.
    pub stock_contributions: Decimal,
    /// Beginning-of-year shareholder loan (debt) basis (`Form 7203 Part II`).
    pub beginning_debt_basis: Decimal,
}

/// Complete input payload for computing a **Form 1120-S** return.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Form1120SInput {
    /// Tax year (e.g., `2025`).
    pub tax_year: i32,
    /// Legal S-Corporation entity name.
    pub entity_name: String,
    /// Line 1c gross receipts less returns and allowances.
    pub gross_receipts: Decimal,
    /// Line 2 cost of goods sold.
    pub cost_of_goods_sold: Decimal,
    /// Line 7 compensation of officers (W-2 payroll).
    pub officer_compensation: Decimal,
    /// Line 8–20 other ordinary & necessary business deductions.
    pub other_deductions: Decimal,
    /// Nondeductible expenses (e.g., 50% meals portion) affecting AAA & stock basis.
    pub nondeductible_expenses: Decimal,
    /// Total cash/property distributions paid to shareholders during the year.
    pub total_distributions: Decimal,
    /// Beginning-of-year Accumulated Adjustments Account (`Schedule M-2, Line 1`).
    pub beginning_aaa: Decimal,
    /// List of shareholders (ownership percentages must total `100`).
    pub shareholders: Vec<SCorpShareholderInput>,
}

/// Computed **Schedule K-1 (Form 1120-S)** and **Form 7203** basis for one shareholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SCorpShareholderK1 {
    /// Shareholder name.
    pub name: String,
    /// Pro-rata ownership percentage.
    pub ownership_pct: Decimal,
    /// `K-1 Box 1` ordinary business income (loss) — flows to `Form 1040 Schedule E`.
    pub box1_ordinary_income: Decimal,
    /// `K-1 Box 16D` property distributions.
    pub box16d_distributions: Decimal,
    /// `K-1 Box 17A` Section 199A QBI eligible income.
    pub box17a_qbi_income: Decimal,
    /// `K-1 Box 17B` pro-rata W-2 wages share for QBI limitation.
    pub box17b_w2_wages: Decimal,
    /// `Form 7203` stock basis before distributions (`Line 6`).
    pub basis_before_distributions: Decimal,
    /// `Form 7203` ending stock basis (`Line 15`, floored at `$0.00`).
    pub ending_stock_basis: Decimal,
    /// Excess distribution taxable as capital gain under `IRC §1368(b)(2)`.
    pub excess_distribution_gain: Decimal,
    /// Suspended ordinary loss disallowed by stock + debt basis under `IRC §1366(d)`.
    pub suspended_loss: Decimal,
}

/// Exact comparison of `Schedule C` self-employment tax vs. `1120-S` payroll FICA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SCorpVsScheduleCComparison {
    /// Combined business profit before officer wages (`Officer Comp + Line 22`).
    pub pre_salary_profit: Decimal,
    /// Estimated self-employment tax if operating as a `Schedule C` sole proprietor.
    pub schedule_c_se_tax: Decimal,
    /// Combined employer + employee FICA on S-Corp `Line 7` W-2 officer salary.
    pub scorp_payroll_fica: Decimal,
    /// Estimated annual FICA/SE tax savings (`schedule_c_se_tax - scorp_payroll_fica`).
    pub estimated_payroll_tax_savings: Decimal,
    /// Plain-English takeaway noting QBI trade-off (`IRC §199A`).
    pub summary_note: String,
}

/// Complete computed **Form 1120-S** return with K-1s, AAA, `Form 7203`, and audit checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Form1120SResult {
    /// Tax year.
    pub tax_year: i32,
    /// Entity name.
    pub entity_name: String,
    /// `Line 3` gross profit (`Line 1c - Line 2`).
    pub gross_profit: Decimal,
    /// `Line 7` officer compensation.
    pub officer_compensation: Decimal,
    /// `Line 21` total deductions (`Line 7 + Other deductions`).
    pub total_deductions: Decimal,
    /// `Line 22` ordinary business income (loss).
    pub ordinary_business_income: Decimal,
    /// `Schedule M-2` ending Accumulated Adjustments Account (AAA).
    pub ending_aaa: Decimal,
    /// `Rev. Rul. 74-44` reasonable compensation check status (`"ok"` or `"warning"`).
    pub reasonable_comp_status: String,
    /// Plain-English explanation of the reasonable compensation evaluation.
    pub reasonable_comp_note: String,
    /// Per-shareholder `Schedule K-1` and `Form 7203` stock basis outputs.
    pub shareholder_k1s: Vec<SCorpShareholderK1>,
    /// `Schedule C` vs. `1120-S` payroll tax comparison.
    pub scorp_comparison: SCorpVsScheduleCComparison,
    /// Compliance alerts (e.g., officer salary warning, excess distribution over basis/AAA).
    pub alerts: Vec<String>,
}

/// Single partner definition for **Form 1065** `Schedule K-1` and capital accounts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnershipPartnerInput {
    /// Partner legal name.
    pub name: String,
    /// Profit/loss allocation percentage in `[0, 100]` (`IRC §704(b)`).
    pub profit_pct: Decimal,
    /// Guaranteed payments paid to this partner (`IRC §707(c)`).
    pub guaranteed_payment: Decimal,
    /// `true` for general partner / active LLC member (subject to SE tax on `Box 1`).
    pub is_general_partner: bool,
    /// Beginning tax-basis capital account.
    pub beginning_capital: Decimal,
    /// Capital contributed during the year.
    pub capital_contributed: Decimal,
    /// Cash/property distributions withdrawn by this partner.
    pub distributions: Decimal,
}

/// Complete input payload for computing a **Form 1065** partnership return.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Form1065Input {
    /// Tax year (e.g., `2025`).
    pub tax_year: i32,
    /// Legal partnership or multi-member LLC name.
    pub entity_name: String,
    /// `Line 1c` gross receipts less returns and allowances.
    pub gross_receipts: Decimal,
    /// `Line 2` cost of goods sold.
    pub cost_of_goods_sold: Decimal,
    /// Other deductible expenses excluding `Line 10` guaranteed payments.
    pub other_deductions: Decimal,
    /// List of partners (profit percentages must total `100`).
    pub partners: Vec<PartnershipPartnerInput>,
}

/// Computed **Schedule K-1 (Form 1065)** and `§704(b)` capital rollforward for one partner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnershipPartnerK1 {
    /// Partner name.
    pub name: String,
    /// Profit/loss sharing percentage.
    pub profit_pct: Decimal,
    /// `K-1 Box 1` ordinary business income (loss) — flows to `Form 1040 Schedule E`.
    pub box1_ordinary_income: Decimal,
    /// `K-1 Box 4c` total guaranteed payments.
    pub box4c_guaranteed_payments: Decimal,
    /// `K-1 Box 14A` net earnings (loss) from self-employment.
    pub box14a_self_employment_earnings: Decimal,
    /// `K-1 Box 19A` cash and marketable securities distributions.
    pub box19a_distributions: Decimal,
    /// `K-1 Box 20Z` Section 199A QBI eligible income (excludes guaranteed payments per `§199A(c)(4)`).
    pub box20z_qbi_income: Decimal,
    /// Ending tax-basis partner capital account (`Item L`).
    pub ending_capital: Decimal,
}

/// Complete computed **Form 1065** partnership return with K-1s and capital totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Form1065Result {
    /// Tax year.
    pub tax_year: i32,
    /// Entity name.
    pub entity_name: String,
    /// `Line 3` gross profit.
    pub gross_profit: Decimal,
    /// `Line 10` total guaranteed payments to partners.
    pub total_guaranteed_payments: Decimal,
    /// `Line 21` total deductions (`Line 10 + Other deductions`).
    pub total_deductions: Decimal,
    /// `Line 23` ordinary business income (loss).
    pub ordinary_business_income: Decimal,
    /// Per-partner `Schedule K-1` and capital rollforward outputs.
    pub partner_k1s: Vec<PartnershipPartnerK1>,
    /// Compliance alerts (e.g., negative partner capital account warning).
    pub alerts: Vec<String>,
}

fn validate_percentage_total(percentages: &[Decimal], label: &str) -> Result<()> {
    if percentages.is_empty() {
        return Err(LeviError::FormGraph(format!(
            "{label} requires at least one owner"
        )));
    }
    let mut sum = Decimal::ZERO;
    for pct in percentages {
        if pct.is_sign_negative() || *pct > Decimal::from(100) {
            return Err(LeviError::FormGraph(format!(
                "{label} ownership percentage must be between 0 and 100"
            )));
        }
        sum += *pct;
    }
    if (sum - Decimal::from(100)).abs() > Decimal::new(1, 2) {
        return Err(LeviError::FormGraph(format!(
            "{label} ownership percentages must total 100% (got {sum}%)"
        )));
    }
    Ok(())
}

fn compute_fica_on_earnings(earnings: Decimal) -> Decimal {
    if earnings <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    let ss_cap = Decimal::from(SS_WAGE_BASE_2025);
    let ss_taxable = earnings.min(ss_cap);
    let ss_tax = ss_taxable * Decimal::new(124, 3); // 12.4%
    let medicare_tax = earnings * Decimal::new(29, 3); // 2.9%
    (ss_tax + medicare_tax).round_dp(2)
}

fn evaluate_reasonable_comp(
    officer_comp: Decimal,
    ordinary_income: Decimal,
    distributions: Decimal,
) -> (String, String, Option<String>) {
    let total_owner_benefit = officer_comp + ordinary_income.max(Decimal::ZERO);
    if distributions > Decimal::ZERO && officer_comp <= Decimal::ZERO {
        let msg = String::from(
            "Rev. Rul. 74-44 warning: S-Corp paid shareholder distributions with $0.00 W-2 officer salary. IRS may reclassify distributions as wages plus payroll penalties.",
        );
        return (String::from("warning"), msg.clone(), Some(msg));
    }
    if total_owner_benefit > Decimal::ZERO
        && distributions > Decimal::ZERO
        && officer_comp < (total_owner_benefit * Decimal::new(30, 2))
    {
        let msg = format!(
            "Rev. Rul. 74-44 check: Officer W-2 salary (${officer_comp}) is under 30% of pre-salary profit (${total_owner_benefit}) while distributions were taken. Document market wage comparables."
        );
        return (String::from("warning"), msg.clone(), Some(msg));
    }
    (
        String::from("ok"),
        format!(
            "Officer W-2 salary (${officer_comp}) satisfies baseline Rev. Rul. 74-44 distribution ratio check."
        ),
        None,
    )
}

fn build_scorp_comparison(
    officer_comp: Decimal,
    ordinary_income: Decimal,
) -> SCorpVsScheduleCComparison {
    let pre_salary_profit = (officer_comp + ordinary_income).round_dp(2);
    let se_taxable_base =
        (pre_salary_profit.max(Decimal::ZERO) * Decimal::new(9235, 4)).round_dp(2);
    let schedule_c_se_tax = compute_fica_on_earnings(se_taxable_base);
    let scorp_payroll_fica = compute_fica_on_earnings(officer_comp.max(Decimal::ZERO));
    let savings = (schedule_c_se_tax - scorp_payroll_fica).round_dp(2);
    let summary_note = if savings > Decimal::ZERO {
        format!(
            "S-Corp saves ~${savings} in FICA/SE tax vs. Schedule C (factor in payroll software cost and lower IRC §199A QBI base on W-2 wages)."
        )
    } else {
        String::from(
            "At this profit and salary level, Schedule C self-employment tax is equal to or lower than S-Corp W-2 payroll FICA.",
        )
    };
    SCorpVsScheduleCComparison {
        pre_salary_profit,
        schedule_c_se_tax,
        scorp_payroll_fica,
        estimated_payroll_tax_savings: savings,
        summary_note,
    }
}

/// Computes a full **Form 1120-S** return, `Schedule K-1`s, `Schedule M-2 (AAA)`,
/// `Form 7203` stock & debt basis, and `Schedule C` tax savings comparison.
///
/// # Errors
///
/// Returns [`LeviError::FormGraph`] if shareholder ownership percentages do not sum to `100%`.
pub fn compute_form_1120s(input: &Form1120SInput) -> Result<Form1120SResult> {
    let pcts: Vec<Decimal> = input
        .shareholders
        .iter()
        .map(|owner| owner.ownership_pct)
        .collect();
    validate_percentage_total(&pcts, "Form 1120-S")?;

    let gross_profit = (input.gross_receipts - input.cost_of_goods_sold).round_dp(2);
    let total_deductions = (input.officer_compensation + input.other_deductions).round_dp(2);
    let ordinary_business_income = (gross_profit - total_deductions).round_dp(2);
    let ending_aaa = (input.beginning_aaa + ordinary_business_income
        - input.nondeductible_expenses
        - input.total_distributions)
        .round_dp(2);

    let mut alerts = Vec::new();
    let (reasonable_comp_status, reasonable_comp_note, comp_alert) = evaluate_reasonable_comp(
        input.officer_compensation,
        ordinary_business_income,
        input.total_distributions,
    );
    if let Some(alert) = comp_alert {
        alerts.push(alert);
    }
    if ending_aaa.is_sign_negative() {
        alerts.push(format!(
            "Schedule M-2 AAA warning: Ending AAA is negative (${ending_aaa}); verify C-Corp accumulated E&P before treating distributions as tax-free."
        ));
    }

    let hundred = Decimal::from(100);
    let mut shareholder_k1s = Vec::with_capacity(input.shareholders.len());
    for owner in &input.shareholders {
        let ratio = owner.ownership_pct / hundred;
        let box1 = (ordinary_business_income * ratio).round_dp(2);
        let dist = (input.total_distributions * ratio).round_dp(2);
        let nonded = (input.nondeductible_expenses * ratio).round_dp(2);
        let qbi = box1.max(Decimal::ZERO);
        let w2_share = (input.officer_compensation * ratio).round_dp(2);

        // Form 7203 ordering: Beginning basis + contributions + positive income - distributions - nondeductible - loss.
        let positive_income = box1.max(Decimal::ZERO);
        let loss_abs = (-box1).max(Decimal::ZERO);
        let basis_before_dist =
            (owner.beginning_stock_basis + owner.stock_contributions + positive_income).round_dp(2);
        let excess_distribution_gain = (dist - basis_before_dist).max(Decimal::ZERO).round_dp(2);
        let basis_after_dist = (basis_before_dist - dist).max(Decimal::ZERO);
        let basis_after_nonded = (basis_after_dist - nonded).max(Decimal::ZERO);
        let ending_stock_basis = (basis_after_nonded - loss_abs)
            .max(Decimal::ZERO)
            .round_dp(2);
        let total_loss_capacity =
            basis_after_nonded + owner.beginning_debt_basis.max(Decimal::ZERO);
        let suspended_loss = (loss_abs - total_loss_capacity)
            .max(Decimal::ZERO)
            .round_dp(2);

        if excess_distribution_gain > Decimal::ZERO {
            alerts.push(format!(
                "Form 7203 alert ({}): Distributions (${dist}) exceed stock basis (${basis_before_dist}) by ${excess_distribution_gain} — taxable capital gain under IRC §1368(b)(2).",
                owner.name
            ));
        }
        if suspended_loss > Decimal::ZERO {
            alerts.push(format!(
                "Form 7203 alert ({}): ${suspended_loss} ordinary loss suspended due to insufficient stock & debt basis (IRC §1366(d)).",
                owner.name
            ));
        }

        shareholder_k1s.push(SCorpShareholderK1 {
            name: owner.name.clone(),
            ownership_pct: owner.ownership_pct,
            box1_ordinary_income: box1,
            box16d_distributions: dist,
            box17a_qbi_income: qbi,
            box17b_w2_wages: w2_share,
            basis_before_distributions: basis_before_dist,
            ending_stock_basis,
            excess_distribution_gain,
            suspended_loss,
        });
    }

    let scorp_comparison =
        build_scorp_comparison(input.officer_compensation, ordinary_business_income);

    Ok(Form1120SResult {
        tax_year: input.tax_year,
        entity_name: input.entity_name.clone(),
        gross_profit,
        officer_compensation: input.officer_compensation,
        total_deductions,
        ordinary_business_income,
        ending_aaa,
        reasonable_comp_status,
        reasonable_comp_note,
        shareholder_k1s,
        scorp_comparison,
        alerts,
    })
}

/// Computes a full **Form 1065** partnership return, per-partner **Schedule K-1**s,
/// `Box 14A` self-employment earnings, and `IRC §704(b)` tax-basis capital rollforwards.
///
/// # Errors
///
/// Returns [`LeviError::FormGraph`] if partner profit percentages do not sum to `100%`.
pub fn compute_form_1065(input: &Form1065Input) -> Result<Form1065Result> {
    let pcts: Vec<Decimal> = input
        .partners
        .iter()
        .map(|partner| partner.profit_pct)
        .collect();
    validate_percentage_total(&pcts, "Form 1065")?;

    let gross_profit = (input.gross_receipts - input.cost_of_goods_sold).round_dp(2);
    let total_guaranteed_payments: Decimal = input
        .partners
        .iter()
        .map(|partner| partner.guaranteed_payment)
        .sum::<Decimal>()
        .round_dp(2);
    let total_deductions = (total_guaranteed_payments + input.other_deductions).round_dp(2);
    let ordinary_business_income = (gross_profit - total_deductions).round_dp(2);

    let hundred = Decimal::from(100);
    let mut partner_k1s = Vec::with_capacity(input.partners.len());
    let mut alerts = Vec::new();

    for partner in &input.partners {
        let ratio = partner.profit_pct / hundred;
        let box1 = (ordinary_business_income * ratio).round_dp(2);
        let box4c = partner.guaranteed_payment.round_dp(2);
        let se_earnings = if partner.is_general_partner {
            (box1 + box4c).round_dp(2)
        } else {
            box4c
        };
        let qbi_share = box1.max(Decimal::ZERO);
        let ending_capital = (partner.beginning_capital + partner.capital_contributed + box1
            - partner.distributions)
            .round_dp(2);

        if ending_capital.is_sign_negative() {
            alerts.push(format!(
                "Form 1065 Item L alert ({}): Ending tax-basis capital account is negative (${ending_capital}); confirm recourse debt allocation under IRC §752.",
                partner.name
            ));
        }

        partner_k1s.push(PartnershipPartnerK1 {
            name: partner.name.clone(),
            profit_pct: partner.profit_pct,
            box1_ordinary_income: box1,
            box4c_guaranteed_payments: box4c,
            box14a_self_employment_earnings: se_earnings,
            box19a_distributions: partner.distributions.round_dp(2),
            box20z_qbi_income: qbi_share,
            ending_capital,
        });
    }

    Ok(Form1065Result {
        tax_year: input.tax_year,
        entity_name: input.entity_name.clone(),
        gross_profit,
        total_guaranteed_payments,
        total_deductions,
        ordinary_business_income,
        partner_k1s,
        alerts,
    })
}
