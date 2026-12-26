//! End-to-end orchestration of Layers 1–3:
//! 1. Discriminative System-1 decision routing (`DecisionProvider`).
//! 2. Structured `ChainOfEvidence` validation.
//! 3. Fresh-context peer-review critic demoting blocked claims to `NeedsReview`.

use crate::decision::evidence::{
    ChainOfEvidence, PeerReviewCritique, VerificationReport, VerificationStatus,
    evaluate_evidence_packet,
};
use crate::decision::provider::{
    DecisionProvider, DecisionQuestion, RoutingOutcome, ThresholdConfig, decide_safely,
    route_probability,
};
use crate::error::Result;
use crate::privacy;

/// Input bundle passed into [`run_verification_pipeline`].
#[derive(Debug, Clone)]
pub struct PipelineRequest<'request> {
    /// Raw merchant descriptor (scrubbed before reaching Layer 1).
    pub raw_merchant_input: &'request str,
    /// Layer 1 typed question to evaluate.
    pub question: &'request DecisionQuestion,
    /// Layer 2 structured evidence packet.
    pub packet: &'request ChainOfEvidence,
    /// Optional Layer 3 fresh-context peer-review critique.
    pub critique: Option<&'request PeerReviewCritique>,
    /// Whether strict filing-gate checks must pass.
    pub for_filing: bool,
    /// Confidence cutoffs calibrated via `evals/`.
    pub thresholds: &'request ThresholdConfig,
    /// Explicit override permitting non-zero-retention endpoints.
    pub allow_non_zero_retention: bool,
}

/// Combined result of running a transaction description through Layers 1–3.
#[derive(Debug, Clone)]
pub struct PipelineVerificationResult {
    /// Layer 1 calibrated routing outcome (`AutoTag`, `Escalate`, or `SafeDefault`).
    pub routing_outcome: RoutingOutcome,
    /// Probability returned by Layer 1 provider.
    pub probability: f64,
    /// Final Layer 2 + Layer 3 verification report.
    pub evidence_report: VerificationReport,
}

/// Runs Layer 1 routing (after hard privacy scrubbing) followed by Layer 2/3
/// evidence validation and optional peer-review critique.
///
/// # Errors
///
/// Returns [`crate::error::LeviError::PrivacyViolation`] if the provider is not
/// zero-retention (when disallowed) or if outbound content fails privacy gating,
/// or [`crate::error::LeviError::Verification`] for invalid scores/packets.
pub fn run_verification_pipeline(
    provider: &dyn DecisionProvider,
    request: &PipelineRequest<'_>,
) -> Result<PipelineVerificationResult> {
    let scrubbed_state = privacy::scrub_merchant_string(request.raw_merchant_input);
    let answers = decide_safely(
        provider,
        &scrubbed_state,
        std::slice::from_ref(request.question),
        request.allow_non_zero_retention,
    )?;
    let first_answer = answers.first().ok_or_else(|| {
        crate::error::LeviError::Verification("decision provider returned zero answers".into())
    })?;
    let routing_outcome = route_probability(first_answer.probability, request.thresholds)?;
    let mut evidence_report = evaluate_evidence_packet(
        request.packet,
        request.for_filing,
        request.thresholds,
        request.critique,
    )?;

    if routing_outcome == RoutingOutcome::SafeDefault
        && evidence_report.status == VerificationStatus::EvidenceChecked
    {
        evidence_report.status = VerificationStatus::NeedsReview;
        evidence_report
            .reasons
            .push("Layer 1 confidence fell below low_threshold; safe default applied.".into());
    }

    Ok(PipelineVerificationResult {
        routing_outcome,
        probability: first_answer.probability,
        evidence_report,
    })
}
