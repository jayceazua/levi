//! Local-first Super Learner (cross-validated stacked ensemble) and
//! verifier-gated Recursive Self-Improvement (RSI) loop for Tax RSI Intel.
//!
//! All learning state stays strictly inside `<workspace_root>/_levi/`:
//! - `_levi/rsi_state.json`: calibrated Super Learner convex weights and
//!   [`crate::decision::ThresholdConfig`] cutoffs.
//! - `_levi/rsi_evals.jsonl`: growing regression eval suite synthesized from
//!   verified user corrections.
//! - `_levi/rsi_history.jsonl`: immutable, reversible audit log of every RSI
//!   cycle (with before/after metrics and promoted node paths).

mod loop_engine;
mod super_learner;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::decision::ThresholdConfig;

pub use loop_engine::{
    is_blocked_mixed_or_p2p, load_rsi_state, normalize_merchant_root, rollback_rsi_cycle,
    run_rsi_cycle,
};
pub use super_learner::{
    ThresholdCalibration, calibrate_thresholds, fit_super_learner, predict_stacked,
};

/// Candidate learner in Levi's local Super Learner stacking library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LearnerKind {
    /// Deterministic Tier-0 knowledge graph & user-rule lookup.
    KnowledgeGraphTier0,
    /// Offline MCC and public merchant-pack prior.
    MccRulePrior,
    /// Prior-year verified return and ledger continuity scorer.
    PriorYearHistory,
    /// Local air-gapped model (e.g., Ollama / llama.cpp).
    LocalLlm,
    /// User-supplied BYO frontier API model (behind `privacy.rs` firewall).
    ByoFrontierLlm,
}

impl LearnerKind {
    /// Human-readable display label for UI and audit logs.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::KnowledgeGraphTier0 => "Tier-0 Knowledge Graph",
            Self::MccRulePrior => "MCC & Rule Prior",
            Self::PriorYearHistory => "Prior-Year Continuity",
            Self::LocalLlm => "Local Model (Ollama)",
            Self::ByoFrontierLlm => "BYO Frontier Model",
        }
    }
}

/// Verified ground-truth sample used to fit and cross-validate the Super Learner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabeledSample {
    /// Stable anonymized sample identifier (never raw PII).
    pub sample_id: String,
    /// Verified binary target (`true` = deductible Schedule C business expense).
    pub is_deductible: bool,
    /// Candidate learner probability predictions in `[0.0, 1.0]`.
    pub learner_scores: BTreeMap<LearnerKind, f64>,
}

/// Out-of-fold validation metrics and learned weight for a single candidate learner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LearnerMetrics {
    /// Candidate learner identifier.
    pub learner: LearnerKind,
    /// Learned non-negative convex stacking weight (`sum == 1.0`).
    pub weight: f64,
    /// Out-of-fold Brier score (lower is better; `0.0` is perfect).
    pub brier_score: f64,
    /// Out-of-fold binary classification accuracy at threshold `0.5`.
    pub accuracy: f64,
}

/// Output of K-fold cross-validated Super Learner fitting and threshold calibration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuperLearnerReport {
    /// Number of verified samples evaluated.
    pub sample_count: usize,
    /// Number of deterministic cross-validation folds executed.
    pub fold_count: usize,
    /// Learned convex meta-weights (`sum == 1.0`).
    pub weights: BTreeMap<LearnerKind, f64>,
    /// Per-learner out-of-fold Brier scores, accuracies, and weights.
    pub learner_metrics: Vec<LearnerMetrics>,
    /// Out-of-fold Brier score of the stacked Super Learner ensemble.
    pub super_learner_brier: f64,
    /// Out-of-fold accuracy of the stacked Super Learner ensemble.
    pub super_learner_accuracy: f64,
    /// Best individual candidate learner by out-of-fold Brier score.
    pub best_single_learner: LearnerKind,
    /// Out-of-fold Brier score of the best single candidate learner.
    pub best_single_brier: f64,
    /// Non-negative Brier loss reduction (`best_single_brier - super_learner_brier`).
    pub brier_gain: f64,
    /// Auto-calibrated confidence thresholds honoring the precision floor.
    pub calibrated_thresholds: ThresholdConfig,
    /// Precision achieved on auto-tagged out-of-fold samples at `high_threshold`.
    pub auto_tag_precision: f64,
    /// Fraction of out-of-fold samples auto-tagged at `high_threshold`.
    pub auto_tag_coverage: f64,
}

/// Observed user override or peer-review critic demotion mined by the RSI loop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverrideObservation {
    /// Raw or scrubbed vendor descriptor (scrubbed again before storage).
    pub merchant_raw: String,
    /// Category originally predicted before correction (if any).
    pub predicted_category: Option<String>,
    /// User-verified target category (e.g. `"Sch C · Hosting"`).
    pub confirmed_category: String,
    /// IRS citation backing the confirmed treatment (e.g. `"IRC §162(a)"`).
    pub citation: String,
    /// Whether this observation came from a peer-review critic demotion.
    pub from_peer_review: bool,
}

/// Ground-truth regression evaluation case used to gate candidate RSI promotions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalCase {
    /// Stable evaluation case identifier.
    pub case_id: String,
    /// Normalized merchant root (no PII).
    pub merchant_root: String,
    /// Expected Schedule C / personal category.
    pub expected_category: String,
    /// Current baseline prediction before applying a candidate RSI rule.
    pub baseline_predicted_category: Option<String>,
    /// Whether this merchant is a mixed retailer that must stay `needs_receipt`.
    pub requires_itemized_receipt: bool,
}

/// Outcome of the verifier promotion gate for a candidate RSI proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    /// Passed zero-regression, safety, and strict improvement checks.
    Promoted,
    /// Blocked by the verifier gate (safety violation, regression, or conflict).
    Rejected,
}

/// Kind of artifact synthesized by the RSI engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    /// New or updated timeless vendor node in `_levi/knowledge/merchants/`.
    KnowledgeNode,
    /// Updated Super Learner weights and calibrated [`ThresholdConfig`].
    ThresholdRecalibration,
    /// New regression test case persisted to `_levi/rsi_evals.jsonl`.
    RegressionEvalCase,
}

/// Single candidate improvement synthesized and evaluated by the RSI verifier gate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RsiProposal {
    /// Stable deterministic proposal identifier.
    pub proposal_id: String,
    /// Kind of improvement proposed.
    pub kind: ProposalKind,
    /// Human-readable title for the Tax RSI Intel UI and audit log.
    pub title: String,
    /// Normalized merchant root when applicable.
    pub merchant_root: Option<String>,
    /// Target category when applicable.
    pub target_category: Option<String>,
    /// Number of supporting user overrides mined.
    pub support_count: usize,
    /// Number of held-out eval cases improved by this proposal.
    pub eval_improvements: usize,
    /// Number of held-out eval regressions caused (must be `0` to promote).
    pub eval_regressions: usize,
    /// Number of safety/policy violations (must be `0` to promote).
    pub safety_violations: usize,
    /// Final promotion decision from the fail-closed verifier gate.
    pub status: ProposalStatus,
    /// Auditable human-readable rationale for promotion or rejection.
    pub rationale: String,
}

/// Request payload for executing a complete Super Learner + RSI cycle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RsiCycleRequest {
    /// Active tax year for audit context.
    pub tax_year: i32,
    /// Verified labeled samples for K-fold Super Learner stacking & calibration.
    pub labeled_samples: Vec<LabeledSample>,
    /// Mined user overrides and peer-review demotions from the workspace.
    pub observations: Vec<OverrideObservation>,
    /// Held-out regression eval cases used by the fail-closed verifier gate.
    pub held_out_evals: Vec<EvalCase>,
    /// Minimum consistent overrides required before proposing a vendor node.
    pub min_support: usize,
    /// Minimum precision floor for auto-calibrated `high_threshold` (e.g. `0.95`).
    pub min_precision: f64,
    /// Whether to persist promoted nodes, eval cases, and state to `_levi/`.
    pub apply_promotions: bool,
}

/// Immutable audit summary produced by each RSI cycle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RsiCycleReport {
    /// Deterministic cycle identifier (`rsi-<tax_year>-<sha256_prefix>`).
    pub cycle_id: String,
    /// Active tax year.
    pub tax_year: i32,
    /// Optional Super Learner fitting report (present when `>= 2` labeled samples).
    pub super_learner: Option<SuperLearnerReport>,
    /// All synthesized proposals with verifier gate decisions.
    pub proposals: Vec<RsiProposal>,
    /// Count of proposals promoted.
    pub promoted_count: usize,
    /// Count of proposals rejected by safety or regression gates.
    pub rejected_count: usize,
    /// Relative paths of Markdown knowledge nodes written in this cycle.
    pub promoted_node_paths: Vec<String>,
    /// Total regression eval cases tracked after this cycle.
    pub total_eval_cases: usize,
    /// Canonical SHA-256 hex digest of this cycle's promoted artifacts.
    pub cycle_digest_sha256: String,
}

/// Persisted Tax RSI Intel state saved in `<workspace_root>/_levi/rsi_state.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RsiPersistedState {
    /// Schema version for forward compatibility.
    pub schema_version: u32,
    /// Total RSI cycles recorded in this workspace.
    pub total_cycles: usize,
    /// Total regression eval cases persisted in `_levi/rsi_evals.jsonl`.
    pub total_eval_cases: usize,
    /// Latest Super Learner report (weights, Brier metrics, calibrated thresholds).
    pub latest_super_learner: Option<SuperLearnerReport>,
    /// Most recent RSI cycle report.
    pub latest_cycle: Option<RsiCycleReport>,
}
