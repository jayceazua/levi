//! Integration tests proving Super Learner cross-validated stacking,
//! threshold calibration, verifier-gated RSI promotion, safety blocking,
//! zero-regression gating, and atomic rollback.

use std::collections::BTreeMap;

use levi_core::knowledge_graph::{ensure_knowledge_vault, load_knowledge_graph};
use levi_core::profile::UserProfile;
use levi_core::rsi::{
    EvalCase, LabeledSample, LearnerKind, OverrideObservation, ProposalKind, ProposalStatus,
    RsiCycleRequest, fit_super_learner, load_rsi_state, predict_stacked, rollback_rsi_cycle,
    run_rsi_cycle,
};
use tempfile::tempdir;

fn make_sample(
    sample_id: &str,
    deductible: bool,
    knowledge_graph_score: f64,
    mcc_rule_score: f64,
    local_llm_score: f64,
) -> LabeledSample {
    let mut learner_scores = BTreeMap::new();
    learner_scores.insert(LearnerKind::KnowledgeGraphTier0, knowledge_graph_score);
    learner_scores.insert(LearnerKind::MccRulePrior, mcc_rule_score);
    learner_scores.insert(LearnerKind::LocalLlm, local_llm_score);
    LabeledSample {
        sample_id: sample_id.into(),
        is_deductible: deductible,
        learner_scores,
    }
}

fn make_observation(
    merchant_raw: &str,
    confirmed_category: &str,
    citation: &str,
    from_peer_review: bool,
) -> OverrideObservation {
    OverrideObservation {
        merchant_raw: merchant_raw.into(),
        predicted_category: Some("Needs Review".into()),
        confirmed_category: confirmed_category.into(),
        citation: citation.into(),
        from_peer_review,
    }
}

fn sample_rsi_request() -> RsiCycleRequest {
    RsiCycleRequest {
        tax_year: 2025,
        labeled_samples: vec![
            make_sample("sample-1", true, 0.95, 0.80, 0.88),
            make_sample("sample-2", false, 0.08, 0.20, 0.15),
            make_sample("sample-3", true, 0.50, 0.78, 0.94),
            make_sample("sample-4", false, 0.50, 0.25, 0.07),
            make_sample("sample-5", true, 0.92, 0.70, 0.45),
            make_sample("sample-6", false, 0.10, 0.30, 0.60),
        ],
        observations: vec![
            make_observation("VERCEL *PRO #4812", "Sch C · Hosting", "IRC §162(a)", false),
            make_observation("VERCEL INC", "Sch C · Hosting", "IRC §162(a)", true),
            make_observation(
                "AMAZON MKTPL #9921",
                "Sch C · Supplies",
                "IRC §162(a)",
                false,
            ),
            make_observation(
                "AMAZON MKTPL #9988",
                "Sch C · Supplies",
                "IRC §162(a)",
                false,
            ),
            make_observation("HYBRID CO", "Sch C · Supplies", "IRC §162(a)", false),
            make_observation("HYBRID CO", "Personal", "IRC §262", false),
        ],
        held_out_evals: vec![EvalCase {
            case_id: "eval-vercel-1".into(),
            merchant_root: "vercel".into(),
            expected_category: "Sch C · Hosting".into(),
            baseline_predicted_category: Some("Needs Review".into()),
            requires_itemized_receipt: false,
        }],
        min_support: 2,
        min_precision: 0.90,
        apply_promotions: true,
    }
}

#[test]
fn super_learner_beats_every_single_learner_on_complementary_regimes() {
    let mut samples = Vec::new();
    for sample_index in 0..20 {
        let deductible = sample_index % 4 < 2;
        let sharp = if deductible { 0.95 } else { 0.05 };
        let moderate = if deductible { 0.68 } else { 0.32 };
        let sample = if sample_index % 2 == 0 {
            make_sample(
                &format!("tx-{sample_index}"),
                deductible,
                sharp,
                moderate,
                0.50,
            )
        } else {
            make_sample(
                &format!("tx-{sample_index}"),
                deductible,
                0.50,
                moderate,
                sharp,
            )
        };
        samples.push(sample);
    }

    let report = fit_super_learner(&samples, 5, 0.95).expect("fit super learner");

    assert_eq!(report.sample_count, 20);
    assert_eq!(report.fold_count, 5);

    let weight_sum: f64 = report.weights.values().sum();
    assert!((weight_sum - 1.0).abs() < 1e-6, "weights must sum to 1.0");
    assert!(report.weights.values().all(|weight| *weight >= 0.0));
    assert!(
        report.super_learner_brier < report.best_single_brier,
        "Super Learner OOF Brier ({:.4}) should beat best single learner ({:.4})",
        report.super_learner_brier,
        report.best_single_brier
    );
    assert!(report.brier_gain > 0.0);
    assert!(report.calibrated_thresholds.validate().is_ok());
    assert!(report.auto_tag_precision >= 0.95);

    let mut query = BTreeMap::new();
    query.insert(LearnerKind::KnowledgeGraphTier0, 0.95);
    query.insert(LearnerKind::MccRulePrior, 0.85);
    query.insert(LearnerKind::LocalLlm, 0.92);
    let stacked = predict_stacked(&report.weights, &query).expect("stacked prediction");
    assert!(stacked > 0.85 && stacked <= 1.0);
}

#[test]
fn rsi_cycle_promotes_verified_vendor_blocks_mixed_retailer_and_rolls_back() {
    let temp_directory = tempdir().expect("tempdir");
    let workspace_root = temp_directory.path();
    let knowledge_directory = workspace_root.join("_levi").join("knowledge");
    ensure_knowledge_vault(&knowledge_directory, &UserProfile::default()).expect("init vault");

    let report = run_rsi_cycle(workspace_root, &sample_rsi_request()).expect("run rsi cycle");
    assert!(report.super_learner.is_some());
    assert!(
        report
            .promoted_node_paths
            .contains(&"merchants/vercel.md".to_owned())
    );

    let vercel_proposal = report
        .proposals
        .iter()
        .find(|proposal| {
            proposal.kind == ProposalKind::KnowledgeNode
                && proposal.merchant_root.as_deref() == Some("vercel")
        })
        .expect("vercel proposal");
    assert_eq!(vercel_proposal.status, ProposalStatus::Promoted);
    assert_eq!(vercel_proposal.eval_improvements, 1);
    assert_eq!(vercel_proposal.eval_regressions, 0);

    let amazon_proposal = report
        .proposals
        .iter()
        .find(|proposal| proposal.merchant_root.as_deref() == Some("amazon mktpl"))
        .expect("amazon proposal");
    assert_eq!(amazon_proposal.status, ProposalStatus::Rejected);
    assert!(amazon_proposal.safety_violations >= 1);

    let hybrid_proposal = report
        .proposals
        .iter()
        .find(|proposal| proposal.merchant_root.as_deref() == Some("hybrid"))
        .expect("hybrid proposal");
    assert_eq!(hybrid_proposal.status, ProposalStatus::Rejected);

    let graph = load_knowledge_graph(&knowledge_directory, Some(2025)).expect("load graph");
    assert!(graph.get("merchant:vercel").is_some());
    let persisted = load_rsi_state(workspace_root)
        .expect("load state")
        .expect("state exists");
    assert_eq!(persisted.total_cycles, 1);
    assert!(persisted.total_eval_cases >= 1);

    let removed_count =
        rollback_rsi_cycle(workspace_root, &report.cycle_id).expect("rollback cycle");
    assert_eq!(removed_count, 1);
    let after_rollback =
        load_knowledge_graph(&knowledge_directory, Some(2025)).expect("reload graph");
    assert!(after_rollback.get("merchant:vercel").is_none());
}

#[test]
fn rsi_zero_regression_gate_blocks_candidate_with_held_out_regression() {
    let temp_directory = tempdir().expect("tempdir");
    let workspace_root = temp_directory.path();

    let request = RsiCycleRequest {
        tax_year: 2025,
        labeled_samples: Vec::new(),
        observations: vec![
            make_observation("DELTA AIR LINES", "Sch C · Travel", "IRC §162(a)(2)", false),
            make_observation("DELTA AIR LINES", "Sch C · Travel", "IRC §162(a)(2)", false),
        ],
        held_out_evals: vec![EvalCase {
            case_id: "eval-delta-personal".into(),
            merchant_root: "delta air lines".into(),
            expected_category: "Personal".into(),
            baseline_predicted_category: Some("Personal".into()),
            requires_itemized_receipt: false,
        }],
        min_support: 2,
        min_precision: 0.95,
        apply_promotions: true,
    };

    let report = run_rsi_cycle(workspace_root, &request).expect("run regression-gated cycle");
    assert_eq!(report.promoted_count, 0);
    assert_eq!(report.rejected_count, 1);
    assert_eq!(report.promoted_node_paths.len(), 0);
    assert_eq!(report.proposals[0].status, ProposalStatus::Rejected);
    assert_eq!(report.proposals[0].eval_regressions, 1);
}
