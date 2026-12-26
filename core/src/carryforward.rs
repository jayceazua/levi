//! Multi-year carryforward, S-Corp basis, and `Form 4562` depreciation ledger.
//!
//! Persists strictly inside `<user_root>/_levi/carryforwards.json`.

use std::collections::BTreeMap;
use std::path::Path;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::validation;

/// `1120-S` shareholder stock and debt basis rollforward entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareholderBasis {
    /// Shareholder identifier (non-PII slug, e.g., `"sh-1"`).
    pub shareholder_id: String,
    /// Beginning stock basis entering the tax year.
    pub beginning_stock_basis: Decimal,
    /// Beginning direct loan (debt) basis entering the tax year.
    pub beginning_debt_basis: Decimal,
    /// Current-year ordinary income / separately stated pass-through additions.
    pub income_additions: Decimal,
    /// Current-year non-dividend distributions.
    pub distributions: Decimal,
    /// Current-year pass-through losses / non-deductible expenses.
    pub loss_deductions: Decimal,
}

/// Computed ending basis and excess-distribution warning for a shareholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BasisRollforwardResult {
    /// Shareholder identifier.
    pub shareholder_id: String,
    /// Ending stock basis (never below `$0`).
    pub ending_stock_basis: Decimal,
    /// Ending debt basis (never below `$0`).
    pub ending_debt_basis: Decimal,
    /// Taxable capital gain triggered when distributions exceed stock basis.
    pub excess_distribution_gain: Decimal,
    /// Losses suspended and carried forward to next year due to basis limits.
    pub suspended_loss_carryforward: Decimal,
}

/// Fixed-asset record tracked for `Form 4562` straight-line / MACRS rollforward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetDepreciationEntry {
    /// Asset label (e.g., `"Studio Workstation"`).
    pub asset_id: String,
    /// Date placed in service (`YYYY-MM-DD`).
    pub placed_in_service: String,
    /// Original depreciable cost basis.
    pub cost_basis: Decimal,
    /// Cumulative prior-year depreciation taken.
    pub prior_accumulated: Decimal,
    /// Current-year depreciation deduction claimed.
    pub current_year_depreciation: Decimal,
}

/// Complete multi-year carryforward ledger saved in `_levi/carryforwards.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarryforwardLedger {
    /// Schema revision for forward compatibility.
    pub schema_version: u32,
    /// Last tax year closed into this ledger.
    pub through_tax_year: i32,
    /// Named loss/credit carryforwards (e.g., `"qbi_loss"`, `"capital_loss_st"`, `"nol"`).
    #[serde(default)]
    pub balances: BTreeMap<String, Decimal>,
    /// `1120-S` shareholder basis entries.
    #[serde(default)]
    pub shareholder_basis: Vec<ShareholderBasis>,
    /// `Form 4562` fixed-asset depreciation schedule.
    #[serde(default)]
    pub fixed_assets: Vec<AssetDepreciationEntry>,
}

/// Rolls forward an S-Corp shareholder's stock and debt basis using IRS ordering rules:
/// 1. Income additions increase stock basis.
/// 2. Distributions reduce stock basis (excess = capital gain).
/// 3. Losses reduce remaining stock basis, then debt basis (excess = suspended carryforward).
///
/// # Errors
///
/// Returns [`LeviError::Carryforward`] if beginning basis or distributions are negative.
pub fn rollforward_shareholder_basis(entry: &ShareholderBasis) -> Result<BasisRollforwardResult> {
    if entry.beginning_stock_basis.is_sign_negative()
        || entry.beginning_debt_basis.is_sign_negative()
        || entry.distributions.is_sign_negative()
        || entry.loss_deductions.is_sign_negative()
    {
        return Err(LeviError::Carryforward(
            "beginning basis, distributions, and loss_deductions must be non-negative".into(),
        ));
    }

    let stock_after_income =
        (entry.beginning_stock_basis + entry.income_additions).max(Decimal::ZERO);
    let excess_distribution_gain = (entry.distributions - stock_after_income).max(Decimal::ZERO);
    let stock_after_dist = (stock_after_income - entry.distributions).max(Decimal::ZERO);

    let stock_loss_used = entry.loss_deductions.min(stock_after_dist);
    let ending_stock_basis = stock_after_dist - stock_loss_used;
    let remaining_loss = entry.loss_deductions - stock_loss_used;

    let debt_loss_used = remaining_loss.min(entry.beginning_debt_basis);
    let ending_debt_basis = entry.beginning_debt_basis - debt_loss_used;
    let suspended_loss_carryforward = remaining_loss - debt_loss_used;

    Ok(BasisRollforwardResult {
        shareholder_id: entry.shareholder_id.clone(),
        ending_stock_basis: ending_stock_basis.round_dp(2),
        ending_debt_basis: ending_debt_basis.round_dp(2),
        excess_distribution_gain: excess_distribution_gain.round_dp(2),
        suspended_loss_carryforward: suspended_loss_carryforward.round_dp(2),
    })
}

/// Computes remaining adjusted basis for a fixed asset and flags over-depreciation.
///
/// # Errors
///
/// Returns [`LeviError::Carryforward`] if accumulated depreciation exceeds `cost_basis`.
pub fn asset_remaining_basis(entry: &AssetDepreciationEntry) -> Result<Decimal> {
    let total_taken = entry.prior_accumulated + entry.current_year_depreciation;
    if total_taken > entry.cost_basis {
        return Err(LeviError::Carryforward(format!(
            "asset '{}' over-depreciated: taken ${total_taken} > cost ${}",
            entry.asset_id, entry.cost_basis
        )));
    }
    Ok((entry.cost_basis - total_taken).round_dp(2))
}

/// Applies the annual capital-loss deduction cap (`$3,000` MFJ/Single, `$1,500` MFS).
#[must_use]
pub fn apply_capital_loss_cap(
    net_capital_loss: Decimal,
    annual_cap: Decimal,
) -> (Decimal, Decimal) {
    if net_capital_loss >= Decimal::ZERO {
        return (Decimal::ZERO, Decimal::ZERO);
    }
    let abs_loss = net_capital_loss.abs();
    let annual_loss_cap = annual_cap.abs();
    let deductible = abs_loss.min(annual_loss_cap).round_dp(2);
    let carryforward = (abs_loss - deductible).round_dp(2);
    (deductible, carryforward)
}

/// Atomically persists the carryforward ledger to disk.
///
/// # Errors
///
/// Returns [`LeviError::Carryforward`] on serialization error or [`LeviError::Io`] on write error.
pub fn save_carryforwards(path: &Path, ledger: &CarryforwardLedger) -> Result<()> {
    let json = serde_json::to_string_pretty(ledger)
        .map_err(|error| LeviError::Carryforward(error.to_string()))?;
    validation::atomic_write_text(path, &json)
}

/// Loads a carryforward ledger from disk.
///
/// # Errors
///
/// Returns [`LeviError::Io`] on read failure or [`LeviError::JsonParse`] on malformed JSON.
pub fn load_carryforwards(path: &Path) -> Result<CarryforwardLedger> {
    let raw = validation::read_text(path)?;
    serde_json::from_str(&raw).map_err(|source| LeviError::JsonParse {
        path: path.to_path_buf(),
        source,
    })
}
