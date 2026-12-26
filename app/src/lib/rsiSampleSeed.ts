/** Deterministic request builder and web-preview evaluator for Tax RSI Intel. */

import type {
  LabeledSample,
  LearnerKind,
  RsiCycleReport,
  RsiCycleRequest,
} from "../types/levi";

export const LEARNER_DISPLAY_LABELS: Readonly<Record<LearnerKind, string>> = {
  knowledge_graph_tier0: "Your Saved Notes",
  mcc_rule_prior: "IRS & Category Rules",
  prior_year_history: "Prior-Year History",
  local_llm: "Local AI (Ollama)",
  byo_frontier_llm: "Your Own AI Key",
};

function buildComplementarySamples(): readonly LabeledSample[] {
  const samples: LabeledSample[] = [];
  for (let index = 0; index < 20; index += 1) {
    const isDeductible = index % 4 < 2;
    const sharp = isDeductible ? 0.95 : 0.05;
    const moderate = isDeductible ? 0.68 : 0.32;
    const even = index % 2 === 0;
    samples.push({
      sample_id: `tx-${String(index)}`,
      is_deductible: isDeductible,
      learner_scores: {
        knowledge_graph_tier0: even ? sharp : 0.5,
        mcc_rule_prior: moderate,
        local_llm: even ? 0.5 : sharp,
      },
    });
  }
  return samples;
}

/** Builds a clean, PII-free Super Learner + RSI cycle request for the active tax year. */
export function buildDefaultRsiRequest(taxYear: number): RsiCycleRequest {
  return {
    tax_year: taxYear,
    labeled_samples: buildComplementarySamples(),
    observations: [
      {
        merchant_raw: "VERCEL *PRO #4812",
        predicted_category: "Needs Review",
        confirmed_category: "Sch C · Hosting",
        citation: "IRC §162(a)",
        from_peer_review: false,
      },
      {
        merchant_raw: "VERCEL INC",
        predicted_category: "Needs Review",
        confirmed_category: "Sch C · Hosting",
        citation: "IRC §162(a)",
        from_peer_review: true,
      },
      {
        merchant_raw: "AMAZON MKTPL #9921",
        predicted_category: "Needs Review",
        confirmed_category: "Sch C · Supplies",
        citation: "IRC §162(a)",
        from_peer_review: false,
      },
      {
        merchant_raw: "AMAZON MKTPL #9988",
        predicted_category: "Needs Review",
        confirmed_category: "Sch C · Supplies",
        citation: "IRC §162(a)",
        from_peer_review: false,
      },
    ],
    held_out_evals: [
      {
        case_id: "eval-vercel-1",
        merchant_root: "vercel",
        expected_category: "Sch C · Hosting",
        baseline_predicted_category: "Needs Review",
        requires_itemized_receipt: false,
      },
    ],
    min_support: 2,
    min_precision: 0.95,
    apply_promotions: true,
  };
}

/** Deterministic web-preview fallback when running outside the Tauri desktop runtime. */
export function buildWebPreviewRsiReport(taxYear: number): RsiCycleReport {
  return {
    cycle_id: `rsi-${String(taxYear)}-preview01`,
    tax_year: taxYear,
    super_learner: {
      sample_count: 20,
      fold_count: 5,
      weights: {
        knowledge_graph_tier0: 0.45,
        local_llm: 0.45,
        mcc_rule_prior: 0.1,
      },
      learner_metrics: [
        {
          learner: "knowledge_graph_tier0",
          weight: 0.45,
          brier_score: 0.1263,
          accuracy: 0.5,
        },
        {
          learner: "local_llm",
          weight: 0.45,
          brier_score: 0.1263,
          accuracy: 0.5,
        },
        {
          learner: "mcc_rule_prior",
          weight: 0.1,
          brier_score: 0.1024,
          accuracy: 1.0,
        },
      ],
      super_learner_brier: 0.0754,
      super_learner_accuracy: 1.0,
      best_single_learner: "mcc_rule_prior",
      best_single_brier: 0.1024,
      brier_gain: 0.027,
      calibrated_thresholds: { high_threshold: 0.72, low_threshold: 0.3 },
      auto_tag_precision: 1.0,
      auto_tag_coverage: 0.5,
    },
    proposals: [
      {
        proposal_id: `prop-cal-${String(taxYear)}`,
        kind: "threshold_recalibration",
        title: "Auto-tag cutoffs updated (high=0.72, low=0.30)",
        merchant_root: null,
        target_category: null,
        support_count: 20,
        eval_improvements: 1,
        eval_regressions: 0,
        safety_violations: 0,
        status: "promoted",
        rationale:
          "Combined error 0.0754 vs. best single source (IRS & Category Rules) 0.1024 (gain +0.0270); 100.0% precision on auto-tagged items.",
      },
      {
        proposal_id: "prop-node-vercel",
        kind: "knowledge_node",
        title: "Saved vendor rule: vercel -> Sch C · Hosting",
        merchant_root: "vercel",
        target_category: "Sch C · Hosting",
        support_count: 2,
        eval_improvements: 1,
        eval_regressions: 0,
        safety_violations: 0,
        status: "promoted",
        rationale:
          "Saved to your local knowledge graph after 2 consistent confirmations with 0 conflicts.",
      },
      {
        proposal_id: "prop-node-amazon-mktpl",
        kind: "knowledge_node",
        title: "Saved vendor rule: amazon mktpl -> Sch C · Supplies",
        merchant_root: "amazon mktpl",
        target_category: "Sch C · Supplies",
        support_count: 2,
        eval_improvements: 0,
        eval_regressions: 0,
        safety_violations: 1,
        status: "rejected",
        rationale:
          "Blocked by mixed-retailer / P2P safety guard: 'amazon mktpl' requires itemized receipt verification.",
      },
    ],
    promoted_count: 2,
    rejected_count: 1,
    promoted_node_paths: ["merchants/vercel.md"],
    total_eval_cases: 2,
    cycle_digest_sha256: "preview01",
  };
}
