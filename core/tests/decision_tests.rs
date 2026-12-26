//! Integration tests for `levi_core::decision` covering Layers 1–3 and the
//! shared `evals/citation_trap_eval.jsonl` fixtures.

use std::path::Path;

use levi_core::decision::{
    ChainOfEvidence, DecisionAnswer, DecisionQuestion, MockDecisionProvider, PeerReviewCritique,
    RoutingOutcome, ThresholdConfig, VerificationStatus, decide_safely, evaluate_evidence_packet,
    route_probability,
};
use levi_core::error::LeviError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct TrapFixture {
    case_id: String,
    expected_status: VerificationStatus,
    for_filing: bool,
    peer_review_blocking_objections: Vec<String>,
    packet: ChainOfEvidence,
}

#[test]
fn decision_routing_respects_thresholds() {
    let threshold_config = ThresholdConfig {
        high_threshold: 0.85,
        low_threshold: 0.45,
    };
    assert_eq!(
        route_probability(0.95, &threshold_config).ok(),
        Some(RoutingOutcome::AutoTag)
    );
    assert_eq!(
        route_probability(0.85, &threshold_config).ok(),
        Some(RoutingOutcome::AutoTag)
    );
    assert_eq!(
        route_probability(0.60, &threshold_config).ok(),
        Some(RoutingOutcome::Escalate)
    );
    assert_eq!(
        route_probability(0.45, &threshold_config).ok(),
        Some(RoutingOutcome::Escalate)
    );
    assert_eq!(
        route_probability(0.20, &threshold_config).ok(),
        Some(RoutingOutcome::SafeDefault)
    );
    assert!(route_probability(1.2, &threshold_config).is_err());
    assert!(route_probability(-0.1, &threshold_config).is_err());
}

#[test]
fn decide_safely_blocks_non_zero_retention_providers() {
    let provider = MockDecisionProvider::new("free-tier-mock", false).with_answer(DecisionAnswer {
        id: "q1".into(),
        selected: "yes".into(),
        probability: 0.91,
        confidence: Some(0.88),
    });
    let questions = vec![DecisionQuestion::YesNo {
        id: "q1".into(),
        prompt: "Does citation support claim?".into(),
    }];

    let blocked_result = decide_safely(&provider, "merchant=ACME", &questions, false);
    assert!(matches!(
        blocked_result,
        Err(LeviError::PrivacyViolation(_))
    ));

    let ok = decide_safely(&provider, "merchant=ACME", &questions, true);
    assert!(ok.is_ok());
    assert_eq!(ok.map(|answers| answers.len()).ok(), Some(1));
}

#[test]
fn decide_safely_rejects_out_of_range_probability() {
    let provider = MockDecisionProvider::new("local-openjev", true).with_answer(DecisionAnswer {
        id: "q1".into(),
        selected: "yes".into(),
        probability: 1.5,
        confidence: None,
    });
    let questions = vec![DecisionQuestion::YesNo {
        id: "q1".into(),
        prompt: "Check entailment".into(),
    }];
    let rejected_result = decide_safely(&provider, "state", &questions, false);
    assert!(matches!(rejected_result, Err(LeviError::Verification(_))));
}

#[test]
fn all_shared_citation_trap_fixtures_match_expected_status() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../evals/citation_trap_eval.jsonl");
    let raw = std::fs::read_to_string(&path).expect("citation_trap_eval.jsonl must exist");
    let threshold_config = ThresholdConfig::default();

    let mut count = 0usize;
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let fixture: TrapFixture =
            serde_json::from_str(line).expect("fixture line must parse cleanly");
        let critique = if fixture.peer_review_blocking_objections.is_empty() {
            None
        } else {
            Some(PeerReviewCritique {
                reviewer_model_id: "critic-cross-family".into(),
                blocking_objections: fixture.peer_review_blocking_objections.clone(),
            })
        };
        let report = evaluate_evidence_packet(
            &fixture.packet,
            fixture.for_filing,
            &threshold_config,
            critique.as_ref(),
        )
        .expect("fixture evaluation should succeed");

        assert_eq!(
            report.status, fixture.expected_status,
            "case '{}' produced unexpected status (reasons: {:?})",
            fixture.case_id, report.reasons
        );
        count += 1;
    }
    assert_eq!(count, 8);
}

#[test]
fn round_trip_chain_of_evidence_json() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../evals/citation_trap_eval.jsonl");
    let raw = std::fs::read_to_string(&path).expect("citation_trap_eval.jsonl must exist");
    let first_line = raw.lines().next().expect("non-empty fixture file");
    let fixture: TrapFixture = serde_json::from_str(first_line).expect("valid JSON");
    let serialized = serde_json::to_string(&fixture.packet).expect("serialize ok");
    let reparsed: ChainOfEvidence = serde_json::from_str(&serialized).expect("deserialize ok");
    assert_eq!(reparsed, fixture.packet);
}
