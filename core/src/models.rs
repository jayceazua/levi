//! Core immutable data models using exact [`Decimal`] arithmetic.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Explicit audit-defensibility tiers for Schedule C deductions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditTier {
    /// Conservative, clearly substantiated business expenses.
    TierAConservative,
    /// Defensible deductions requiring closer review or allocation.
    TierBExpanded,
    /// Ambiguous items held back until receipts or notes are attached.
    NeedsReceipt,
    /// Non-deductible personal spending or transfers.
    Personal,
}

/// Single bank or card transaction traced directly to its source document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    /// ISO-8601 posting date (`YYYY-MM-DD`).
    pub posted_date: String,
    /// Verbatim bank or card merchant descriptor.
    pub raw_description: String,
    /// Signed amount; positive for inflows, negative for outflows.
    pub amount: Decimal,
    /// Relative filename of the source statement or CSV.
    pub source_file: String,
    /// Optional 1-indexed page number within the source PDF.
    pub source_page: Option<u32>,
    /// Optional 1-indexed row or line number within the source.
    pub source_line: Option<u32>,
    /// Optional 4-digit merchant category code.
    pub mcc: Option<String>,
}

/// Verified categorization for a normalized merchant string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerchantClassification {
    /// Scrubbed, canonical merchant descriptor.
    pub normalized_merchant: String,
    /// Schedule C line code (e.g., `"27a"`) or `None` if non-deductible.
    pub schedule_c_line: Option<String>,
    /// Logical internal expense or income category name.
    pub category: String,
    /// Audit-defensibility tier assigned to this merchant.
    pub audit_tier: AuditTier,
    /// Confidence label (`"high"`, `"medium"`, or `"low"`).
    pub confidence: String,
    /// Classification layer origin (e.g., `"user_override"` or `"local_rule"`).
    pub source: String,
    /// Brief human-readable explanation supporting the decision.
    pub rationale: String,
}

/// Result of checking `beginning + inflows - outflows == ending`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconciliationResult {
    /// Statement opening balance quantized to cents.
    pub beginning_balance: Decimal,
    /// Sum of non-negative transactions quantized to cents.
    pub total_inflows: Decimal,
    /// Sum of absolute values of negative transactions quantized to cents.
    pub total_outflows: Decimal,
    /// Computed closing balance derived from transactions.
    pub expected_ending_balance: Decimal,
    /// Reported closing balance printed on the statement.
    pub statement_ending_balance: Decimal,
    /// Difference between reported and computed closing balances.
    pub delta: Decimal,
}

impl ReconciliationResult {
    /// Returns `true` when the statement delta is exactly zero cents.
    #[must_use]
    pub fn is_reconciled(&self) -> bool {
        self.delta.is_zero()
    }
}
