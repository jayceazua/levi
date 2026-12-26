//! Exact [`Decimal`] bank statement reconciliation gate (`$0.00` tolerance).

use rust_decimal::{Decimal, RoundingStrategy};

use crate::models::{ReconciliationResult, Transaction};

fn to_cents(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Verifies that transactions reconcile to opening/closing balances to `$0.00`.
#[must_use]
pub fn reconcile_statement(
    beginning_balance: Decimal,
    statement_ending_balance: Decimal,
    transactions: &[Transaction],
) -> ReconciliationResult {
    let begin = to_cents(beginning_balance);
    let ending = to_cents(statement_ending_balance);
    let mut inflows = Decimal::ZERO;
    let mut outflows = Decimal::ZERO;

    for transaction in transactions {
        let amount = to_cents(transaction.amount);
        if amount >= Decimal::ZERO {
            inflows += amount;
        } else {
            outflows += -amount;
        }
    }

    let expected = begin + inflows - outflows;
    ReconciliationResult {
        beginning_balance: begin,
        total_inflows: inflows,
        total_outflows: outflows,
        expected_ending_balance: expected,
        statement_ending_balance: ending,
        delta: ending - expected,
    }
}
