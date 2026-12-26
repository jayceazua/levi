/** Super Learner and verifier-gated Recursive Self-Improvement (RSI) TypeScript contracts. */

export type LearnerKind =
  | "knowledge_graph_tier0"
  | "mcc_rule_prior"
  | "prior_year_history"
  | "local_llm"
  | "byo_frontier_llm";

export interface LabeledSample {
  readonly sample_id: string;
  readonly is_deductible: boolean;
  readonly learner_scores: Readonly<Partial<Record<LearnerKind, number>>>;
}

export interface LearnerMetrics {
  readonly learner: LearnerKind;
  readonly weight: number;
  readonly brier_score: number;
  readonly accuracy: number;
}

export interface CalibratedThresholdConfig {
  readonly high_threshold: number;
  readonly low_threshold: number;
}

export interface SuperLearnerReport {
  readonly sample_count: number;
  readonly fold_count: number;
  readonly weights: Readonly<Partial<Record<LearnerKind, number>>>;
  readonly learner_metrics: readonly LearnerMetrics[];
  readonly super_learner_brier: number;
  readonly super_learner_accuracy: number;
  readonly best_single_learner: LearnerKind;
  readonly best_single_brier: number;
  readonly brier_gain: number;
  readonly calibrated_thresholds: CalibratedThresholdConfig;
  readonly auto_tag_precision: number;
  readonly auto_tag_coverage: number;
}

export interface OverrideObservation {
  readonly merchant_raw: string;
  readonly predicted_category: string | null;
  readonly confirmed_category: string;
  readonly citation: string;
  readonly from_peer_review: boolean;
}

export interface RsiEvalCase {
  readonly case_id: string;
  readonly merchant_root: string;
  readonly expected_category: string;
  readonly baseline_predicted_category: string | null;
  readonly requires_itemized_receipt: boolean;
}

export type ProposalStatus = "promoted" | "rejected";
export type ProposalKind =
  "knowledge_node" | "threshold_recalibration" | "regression_eval_case";

export interface RsiProposal {
  readonly proposal_id: string;
  readonly kind: ProposalKind;
  readonly title: string;
  readonly merchant_root: string | null;
  readonly target_category: string | null;
  readonly support_count: number;
  readonly eval_improvements: number;
  readonly eval_regressions: number;
  readonly safety_violations: number;
  readonly status: ProposalStatus;
  readonly rationale: string;
}

export interface RsiCycleRequest {
  readonly tax_year: number;
  readonly labeled_samples: readonly LabeledSample[];
  readonly observations: readonly OverrideObservation[];
  readonly held_out_evals: readonly RsiEvalCase[];
  readonly min_support: number;
  readonly min_precision: number;
  readonly apply_promotions: boolean;
}

export interface RsiCycleReport {
  readonly cycle_id: string;
  readonly tax_year: number;
  readonly super_learner: SuperLearnerReport | null;
  readonly proposals: readonly RsiProposal[];
  readonly promoted_count: number;
  readonly rejected_count: number;
  readonly promoted_node_paths: readonly string[];
  readonly total_eval_cases: number;
  readonly cycle_digest_sha256: string;
}

export interface RsiPersistedState {
  readonly schema_version: number;
  readonly total_cycles: number;
  readonly total_eval_cases: number;
  readonly latest_super_learner: SuperLearnerReport | null;
  readonly latest_cycle: RsiCycleReport | null;
}
