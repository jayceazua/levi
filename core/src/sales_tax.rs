//! Opt-in small-business sales-tax compliance engine (TaxJar-style, free & local).
//!
//! Only surfaced when a user enables `LifestyleItem::SalesTaxSeller` during
//! onboarding so W-2 filers see zero clutter. Tracks:
//! - Rolling 12-month economic nexus thresholds (sales `$` and transaction count),
//! - Marketplace-facilitator vs. direct-sales separation (so sellers never
//!   double-remit Amazon/Etsy taxes), and
//! - Offline state-rate calculation and free official DOR portal links.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

/// Sales channel indicating whether a marketplace facilitator already remitted tax.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SalesChannel {
    /// Seller website/invoice (Shopify direct, Stripe, custom cart) — seller owes tax.
    Direct,
    /// Facilitator collects & remits sales tax (Amazon, Etsy, eBay).
    MarketplaceFacilitator,
}

/// Normalized e-commerce order imported from channel CSVs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalesOrder {
    /// Two-letter uppercase U.S. destination state code (e.g., `"CA"`).
    pub state: String,
    /// Order subtotal in exact dollars (excluding collected tax).
    pub subtotal: Decimal,
    /// Sales tax actually collected at checkout, if any.
    pub tax_collected: Decimal,
    /// Whether the sale was direct or via a marketplace facilitator.
    pub channel: SalesChannel,
}

/// Economic nexus threshold configuration for a state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateNexusRule {
    /// Two-letter uppercase state code.
    pub state: String,
    /// Revenue threshold triggering nexus (commonly `$100,000`).
    pub sales_threshold: Decimal,
    /// Optional transaction-count threshold (commonly `200`, `None` for revenue-only states).
    pub txn_threshold: Option<u64>,
    /// Official free state DOR registration/filing portal URL.
    pub dor_portal_url: String,
}

/// Threshold alert tier for economic nexus progress bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NexusStatus {
    /// Below 75% of all applicable thresholds.
    Safe,
    /// 75%–99% of at least one threshold — prepare registration.
    Approaching,
    /// 100%+ of any threshold — economic nexus triggered.
    Triggered,
}

/// Computed nexus and marketplace/direct worksheet summary for one state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateNexusSummary {
    /// Two-letter uppercase state code.
    pub state: String,
    /// Combined gross sales (`Direct + Marketplace`).
    pub gross_sales: Decimal,
    /// Direct sales where seller is responsible for remitting tax.
    pub direct_sales: Decimal,
    /// Marketplace sales already covered by a facilitator.
    pub marketplace_sales: Decimal,
    /// Tax collected on direct sales only.
    pub direct_tax_collected: Decimal,
    /// Total order count.
    pub order_count: u64,
    /// Highest threshold utilization percentage (`0..=999`, rounded to 1 dp).
    pub max_threshold_pct: Decimal,
    /// Resulting nexus status tier.
    pub status: NexusStatus,
    /// Free official state DOR portal URL.
    pub dor_portal_url: String,
}

const PERCENT_SCALE: u64 = 100;
const NEXUS_TRIGGERED_PERCENT: u64 = 100;
const NEXUS_APPROACHING_PERCENT: u64 = 75;

#[derive(Default)]
struct StateOrderTotals {
    direct_sales: Decimal,
    marketplace_sales: Decimal,
    direct_tax_collected: Decimal,
    order_count: u64,
}

/// Evaluates rolling economic nexus status and separates marketplace vs. direct sales.
///
/// # Errors
///
/// Returns [`LeviError::SalesTax`] if any order has a negative subtotal or
/// invalid two-letter state code.
pub fn evaluate_nexus(
    orders: &[SalesOrder],
    rules: &[StateNexusRule],
) -> Result<Vec<StateNexusSummary>> {
    let percent_scale = Decimal::from(PERCENT_SCALE);
    let rule_map: BTreeMap<String, &StateNexusRule> = rules
        .iter()
        .map(|rule| (rule.state.to_ascii_uppercase(), rule))
        .collect();

    let mut totals_by_state: BTreeMap<String, StateOrderTotals> = BTreeMap::new();
    for order in orders {
        let state_code = order.state.trim().to_ascii_uppercase();
        if state_code.len() != 2 || !state_code.bytes().all(|byte| byte.is_ascii_alphabetic()) {
            return Err(LeviError::SalesTax(format!(
                "invalid state code '{}'",
                order.state
            )));
        }
        if order.subtotal.is_sign_negative() || order.tax_collected.is_sign_negative() {
            return Err(LeviError::SalesTax(
                "order subtotal and tax_collected must be non-negative".into(),
            ));
        }
        let state_totals = totals_by_state.entry(state_code).or_default();
        match order.channel {
            SalesChannel::Direct => {
                state_totals.direct_sales += order.subtotal;
                state_totals.direct_tax_collected += order.tax_collected;
            }
            SalesChannel::MarketplaceFacilitator => {
                state_totals.marketplace_sales += order.subtotal;
            }
        }
        state_totals.order_count += 1;
    }

    let mut summaries = Vec::new();
    for (state, state_totals) in totals_by_state {
        let gross_sales = state_totals.direct_sales + state_totals.marketplace_sales;
        let rule = rule_map.get(&state);
        let sales_percent = rule
            .filter(|state_rule| state_rule.sales_threshold > Decimal::ZERO)
            .map_or(Decimal::ZERO, |state_rule| {
                (gross_sales / state_rule.sales_threshold * percent_scale).round_dp(1)
            });
        let transaction_percent = rule
            .and_then(|state_rule| state_rule.txn_threshold)
            .filter(|&threshold| threshold > 0)
            .map_or(Decimal::ZERO, |threshold| {
                (Decimal::from(state_totals.order_count) / Decimal::from(threshold) * percent_scale)
                    .round_dp(1)
            });
        let highest_threshold_percent = sales_percent.max(transaction_percent);
        let status = if highest_threshold_percent >= Decimal::from(NEXUS_TRIGGERED_PERCENT) {
            NexusStatus::Triggered
        } else if highest_threshold_percent >= Decimal::from(NEXUS_APPROACHING_PERCENT) {
            NexusStatus::Approaching
        } else {
            NexusStatus::Safe
        };

        summaries.push(StateNexusSummary {
            state,
            gross_sales: gross_sales.round_dp(2),
            direct_sales: state_totals.direct_sales.round_dp(2),
            marketplace_sales: state_totals.marketplace_sales.round_dp(2),
            direct_tax_collected: state_totals.direct_tax_collected.round_dp(2),
            order_count: state_totals.order_count,
            max_threshold_pct: highest_threshold_percent,
            status,
            dor_portal_url: rule.map_or_default(|state_rule| state_rule.dor_portal_url.clone()),
        });
    }
    Ok(summaries)
}

/// Computes exact checkout sales tax from combined state + local rates.
///
/// # Errors
///
/// Returns [`LeviError::SalesTax`] if amount or rate is negative.
pub fn compute_sales_tax(amount: Decimal, combined_rate: Decimal) -> Result<(Decimal, Decimal)> {
    if amount.is_sign_negative() || combined_rate.is_sign_negative() {
        return Err(LeviError::SalesTax(
            "amount and combined_rate must be non-negative".into(),
        ));
    }
    let sales_tax = (amount * combined_rate).round_dp(2);
    Ok((sales_tax, amount + sales_tax))
}
