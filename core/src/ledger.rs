//! Double-entry bookkeeping, trial balance, and `Schedule L` balance-sheet adapter.
//!
//! Reuses `accounting-core` (`MIT OR Apache-2.0`, exact `BigDecimal`) for
//! transaction validation, trial balance, balance sheet, and income statement
//! computation — skipping its GST-specific modules.

use std::collections::BTreeSet;
use std::str::FromStr;

use accounting_core::ledger::{TransactionBuilder, balances};
use accounting_core::reports;
use accounting_core::types::{Account, AccountType};
use bigdecimal::BigDecimal;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

/// Standard double-entry account classifications matching IRS entity books.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// Cash, receivables, equipment, and other business assets.
    Asset,
    /// Loans, payables, and other liabilities.
    Liability,
    /// Partner/shareholder capital, retained earnings, AAA/OAA.
    Equity,
    /// Gross receipts and other operating income.
    Income,
    /// Deductible and book expenses.
    Expense,
}

impl From<AccountKind> for AccountType {
    fn from(kind: AccountKind) -> Self {
        match kind {
            AccountKind::Asset => Self::Asset,
            AccountKind::Liability => Self::Liability,
            AccountKind::Equity => Self::Equity,
            AccountKind::Income => Self::Income,
            AccountKind::Expense => Self::Expense,
        }
    }
}

impl From<AccountType> for AccountKind {
    fn from(account_type: AccountType) -> Self {
        match account_type {
            AccountType::Asset => Self::Asset,
            AccountType::Liability => Self::Liability,
            AccountType::Equity => Self::Equity,
            AccountType::Income => Self::Income,
            AccountType::Expense => Self::Expense,
        }
    }
}

/// Account entry in an entity's chart of accounts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerAccountDef {
    /// Stable account identifier (e.g., `"1010_cash"`).
    pub id: String,
    /// Display name (e.g., `"Business Checking"`).
    pub name: String,
    /// Double-entry account classification.
    pub kind: AccountKind,
}

/// Single debit or credit line inside a balanced journal entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalLineInput {
    /// Target account ID from the chart of accounts.
    pub account_id: String,
    /// Positive debit amount (mutually exclusive with `credit`).
    pub debit: Option<Decimal>,
    /// Positive credit amount (mutually exclusive with `debit`).
    pub credit: Option<Decimal>,
    /// Optional line memo for audit-trail provenance.
    pub memo: Option<String>,
}

/// Balanced double-entry journal entry input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntryInput {
    /// Unique transaction identifier.
    pub id: String,
    /// Posting date (`YYYY-MM-DD`).
    pub date: String,
    /// Human-readable description.
    pub description: String,
    /// Debit and credit lines whose sums must match exactly.
    pub lines: Vec<JournalLineInput>,
}

/// One row of a generated trial balance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceLine {
    /// Account identifier.
    pub account_id: String,
    /// Account display name.
    pub account_name: String,
    /// Account classification.
    pub kind: AccountKind,
    /// Ending debit balance (`0.00` when credit-normal).
    pub debit: Decimal,
    /// Ending credit balance (`0.00` when debit-normal).
    pub credit: Decimal,
}

/// Summary of IRS `Schedule L` balance-sheet totals derived from `accounting-core`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleLSummary {
    /// As-of balance-sheet date (`YYYY-MM-DD`).
    pub as_of_date: String,
    /// Total ending assets.
    pub total_assets: Decimal,
    /// Total ending liabilities.
    pub total_liabilities: Decimal,
    /// Total ending equity including current-period net income.
    pub total_equity: Decimal,
    /// Net income rolled into equity.
    pub net_income: Decimal,
    /// `true` when `total_assets == total_liabilities + total_equity`.
    pub is_balanced: bool,
}

/// Summary of entity profit and loss derived from `accounting-core`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncomeStatementSummary {
    /// Period start date (`YYYY-MM-DD`).
    pub start_date: String,
    /// Period end date (`YYYY-MM-DD`).
    pub end_date: String,
    /// Total revenue/income.
    pub total_revenue: Decimal,
    /// Total expenses.
    pub total_expenses: Decimal,
    /// Net income (`total_revenue - total_expenses`).
    pub net_income: Decimal,
}

/// Complete double-entry trial balance, `Schedule L`, and P&L report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerReport {
    /// Balance-sheet / trial-balance cutoff date (`YYYY-MM-DD`).
    pub as_of_date: String,
    /// Sorted trial-balance lines.
    pub trial_balance: Vec<TrialBalanceLine>,
    /// Sum of ending debits across all accounts.
    pub total_debits: Decimal,
    /// Sum of ending credits across all accounts.
    pub total_credits: Decimal,
    /// `true` when `total_debits == total_credits`.
    pub trial_balanced: bool,
    /// IRS `Schedule L` summary (`Assets == Liabilities + Equity`).
    pub schedule_l: ScheduleLSummary,
    /// Period income statement summary.
    pub income_statement: IncomeStatementSummary,
}

fn decimal_to_big(value: Decimal, field: &str) -> Result<BigDecimal> {
    BigDecimal::from_str(&value.to_string())
        .map_err(|error| LeviError::Ledger(format!("invalid decimal in '{field}': {error}")))
}

fn big_to_decimal(value: &BigDecimal, field: &str) -> Result<Decimal> {
    let raw = value.normalized().to_string();
    Decimal::from_str(&raw).map_err(|error| {
        LeviError::Ledger(format!(
            "decimal out of range for '{field}' ('{raw}'): {error}"
        ))
    })
}

fn parse_iso_date(raw: &str, field: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
        .map_err(|error| LeviError::Ledger(format!("invalid date in '{field}' ('{raw}'): {error}")))
}

fn build_accounts(defs: &[LedgerAccountDef]) -> Result<(Vec<Account>, BTreeSet<String>)> {
    let mut accounts = Vec::with_capacity(defs.len());
    let mut ids = BTreeSet::new();
    for def in defs {
        let id = def.id.trim();
        if id.is_empty() {
            return Err(LeviError::Ledger("account id must not be empty".into()));
        }
        if !ids.insert(id.to_owned()) {
            return Err(LeviError::Ledger(format!("duplicate account id '{id}'")));
        }
        accounts.push(Account::new(
            id.to_owned(),
            def.name.trim().to_owned(),
            AccountType::from(def.kind),
            None,
        ));
    }
    Ok((accounts, ids))
}

fn build_transactions(
    entries: &[JournalEntryInput],
    known_accounts: &BTreeSet<String>,
) -> Result<Vec<accounting_core::types::Transaction>> {
    let mut built_transactions = Vec::with_capacity(entries.len());
    for entry in entries {
        let date = parse_iso_date(&entry.date, &format!("entry '{}' date", entry.id))?;
        let mut builder = TransactionBuilder::new(&entry.id, date, &entry.description);
        for (line_index, line) in entry.lines.iter().enumerate() {
            if !known_accounts.contains(&line.account_id) {
                return Err(LeviError::Ledger(format!(
                    "entry '{}' line {} references unknown account '{}'",
                    entry.id, line_index, line.account_id
                )));
            }
            match (line.debit, line.credit) {
                (Some(debit_amount), None) => {
                    if debit_amount <= Decimal::ZERO {
                        return Err(LeviError::Ledger(format!(
                            "entry '{}' line {} debit must be positive",
                            entry.id, line_index
                        )));
                    }
                    let amount = decimal_to_big(debit_amount, "debit")?;
                    builder = builder.debit(&line.account_id, amount, line.memo.clone());
                }
                (None, Some(credit_amount)) => {
                    if credit_amount <= Decimal::ZERO {
                        return Err(LeviError::Ledger(format!(
                            "entry '{}' line {} credit must be positive",
                            entry.id, line_index
                        )));
                    }
                    let amount = decimal_to_big(credit_amount, "credit")?;
                    builder = builder.credit(&line.account_id, amount, line.memo.clone());
                }
                _ => {
                    return Err(LeviError::Ledger(format!(
                        "entry '{}' line {} must specify exactly one of debit or credit",
                        entry.id, line_index
                    )));
                }
            }
        }
        let built = builder.build().map_err(|error| {
            LeviError::Ledger(format!("entry '{}' failed validation: {error}", entry.id))
        })?;
        built_transactions.push(built);
    }
    Ok(built_transactions)
}

/// Validates journal entries with `accounting-core` and computes a trial balance,
/// `Schedule L` balance sheet, and income statement using exact decimal arithmetic.
///
/// # Errors
///
/// Returns [`LeviError::Ledger`] if dates are invalid, account IDs are unknown
/// or duplicated, any journal entry fails double-entry balancing, or a resulting
/// balance exceeds [`Decimal`] precision.
pub fn compute_ledger_report(
    start_date: &str,
    as_of_date: &str,
    account_defs: &[LedgerAccountDef],
    entries: &[JournalEntryInput],
) -> Result<LedgerReport> {
    let start = parse_iso_date(start_date, "start_date")?;
    let end = parse_iso_date(as_of_date, "as_of_date")?;
    if start > end {
        return Err(LeviError::Ledger(format!(
            "start_date '{start_date}' must not exceed as_of_date '{as_of_date}'"
        )));
    }

    let (accounts, known_accounts) = build_accounts(account_defs)?;
    let transactions = build_transactions(entries, &known_accounts)?;

    let trial_balance = balances::trial_balance(end, accounts, &transactions);
    let mut trial_balance_lines = Vec::with_capacity(trial_balance.balances.len());
    for account_balance in trial_balance.balances.values() {
        let debit = account_balance
            .debit_balance
            .as_ref()
            .map_or(Ok(Decimal::ZERO), |value| {
                big_to_decimal(value, "trial_balance.debit")
            })?;
        let credit = account_balance
            .credit_balance
            .as_ref()
            .map_or(Ok(Decimal::ZERO), |value| {
                big_to_decimal(value, "trial_balance.credit")
            })?;
        trial_balance_lines.push(TrialBalanceLine {
            account_id: account_balance.account.id.clone(),
            account_name: account_balance.account.name.clone(),
            kind: AccountKind::from(account_balance.account.account_type),
            debit: debit.round_dp(2),
            credit: credit.round_dp(2),
        });
    }
    trial_balance_lines.sort_by(|left, right| left.account_id.cmp(&right.account_id));

    let by_type = balances::group_by_type(trial_balance.balances.into_values());
    let balance_sheet = reports::balance_sheet(end, by_type.clone());
    let income_statement = reports::income_statement(start, end, by_type);

    let net_income =
        big_to_decimal(&income_statement.net_income, "income_statement.net_income")?.round_dp(2);

    Ok(LedgerReport {
        as_of_date: as_of_date.to_owned(),
        trial_balance: trial_balance_lines,
        total_debits: big_to_decimal(&trial_balance.total_debits, "total_debits")?.round_dp(2),
        total_credits: big_to_decimal(&trial_balance.total_credits, "total_credits")?.round_dp(2),
        trial_balanced: trial_balance.is_balanced,
        schedule_l: ScheduleLSummary {
            as_of_date: as_of_date.to_owned(),
            total_assets: big_to_decimal(&balance_sheet.total_assets, "total_assets")?.round_dp(2),
            total_liabilities: big_to_decimal(
                &balance_sheet.total_liabilities,
                "total_liabilities",
            )?
            .round_dp(2),
            total_equity: big_to_decimal(&balance_sheet.total_equity, "total_equity")?.round_dp(2),
            net_income,
            is_balanced: balance_sheet.is_balanced,
        },
        income_statement: IncomeStatementSummary {
            start_date: start_date.to_owned(),
            end_date: as_of_date.to_owned(),
            total_revenue: big_to_decimal(&income_statement.total_revenue, "total_revenue")?
                .round_dp(2),
            total_expenses: big_to_decimal(&income_statement.total_expenses, "total_expenses")?
                .round_dp(2),
            net_income,
        },
    })
}
