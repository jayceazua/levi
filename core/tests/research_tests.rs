//! Integration tests for Levi's grounded, year-scoped Cited Tax Research Q&A engine.

use std::path::PathBuf;

use levi_core::profile::FilingStatus;
use levi_core::research::{
    AuthorityCitation, TaxResearchAnswer, TaxResearchRequest, run_tax_research,
    verify_research_citations,
};
use rust_decimal::Decimal;
use tempfile::tempdir;

fn repo_rules_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace parent")
        .join("rules")
}

#[test]
fn research_qbi_199a_computes_exact_decimal_estimate_with_verified_citations() {
    let temp_directory = tempdir().expect("tempdir");
    let request = TaxResearchRequest {
        tax_year: 2024,
        question: "How does IRC §199A QBI apply to my Schedule C net profit?".into(),
        filing_status: FilingStatus::Single,
        schedule_c_net_profit: Some(Decimal::from(100_000)),
        w2_wages: Some(Decimal::ZERO),
        domicile_state: Some("TX".into()),
        prior_year_residence_state: Some("TX".into()),
        save_to_knowledge_vault: true,
    };

    let answer = run_tax_research(
        &repo_rules_directory(),
        Some(temp_directory.path()),
        &request,
    )
    .expect("run 199A research");

    assert!(answer.verified);
    assert_eq!(answer.outbound_bytes, 0);
    assert_eq!(answer.pii_redacted_count, 0);
    assert!(
        answer
            .citations
            .iter()
            .any(|authority| authority.citation == "IRC §199A")
    );
    assert!(
        answer
            .calculations
            .iter()
            .any(|line| line.label.contains("IRC §199A") && line.amount.starts_with('$'))
    );
    let saved_path = answer.saved_note_path.expect("saved note path");
    assert!(saved_path.starts_with("research/"));
    assert!(
        temp_directory
            .path()
            .join("_levi")
            .join("knowledge")
            .join(&saved_path)
            .exists()
    );
}

#[test]
fn research_scrubs_pii_and_rejects_uncited_or_hallucinated_authorities() {
    let request = TaxResearchRequest {
        tax_year: 2024,
        question: "My SSN 123-45-6789 had business meals in 2024 — what is the 274 limit?".into(),
        filing_status: FilingStatus::Single,
        schedule_c_net_profit: None,
        w2_wages: None,
        domicile_state: None,
        prior_year_residence_state: None,
        save_to_knowledge_vault: false,
    };

    let answer = run_tax_research(&repo_rules_directory(), None, &request).expect("run research");
    assert!(answer.verified);
    assert!(answer.pii_redacted_count >= 1);
    assert!(!answer.scrubbed_question.contains("123-45-6789"));
    assert!(answer.key_points.iter().any(|point| point.contains("50%")));

    let mut hallucinated = answer.clone();
    hallucinated.citations = vec![AuthorityCitation {
        citation: "Fake Blog Post 99".into(),
        title: "Unverified".into(),
        effective_window: "2024-01-01..2024-12-31".into(),
        status: "enacted".into(),
        summary: "Unsupported claim".into(),
    }];
    assert!(verify_research_citations(&hallucinated).is_err());

    let mut uncited: TaxResearchAnswer = answer;
    uncited.citations.clear();
    assert!(verify_research_citations(&uncited).is_err());
}

#[test]
fn research_scopes_split_mileage_for_2026_and_warns_on_draft_rule_pack() {
    let request = TaxResearchRequest {
        tax_year: 2026,
        question: "What are the 2026 business mileage rates?".into(),
        filing_status: FilingStatus::MarriedFilingJointly,
        schedule_c_net_profit: None,
        w2_wages: None,
        domicile_state: Some("TX".into()),
        prior_year_residence_state: Some("CA".into()),
        save_to_knowledge_vault: false,
    };

    let answer = run_tax_research(&repo_rules_directory(), None, &request).expect("2026 mileage");
    assert!(answer.verified);
    assert!(answer.calculations.len() >= 2);
    assert!(
        answer
            .warnings
            .iter()
            .any(|warning| warning.contains("draft"))
    );
}
