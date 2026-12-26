//! Anti-hallucination verification pipeline: System-1 decision routing,
//! structured `ChainOfEvidence` validation, and adversarial peer-review gating.
//!
//! Implements Layers 1–3 from `docs/VERIFICATION_ARCHITECTURE.md` while keeping
//! all monetary arithmetic and date-window math strictly deterministic.

pub mod evidence;
#[cfg(feature = "live-ai")]
pub mod http_provider;
pub mod peer_review;
pub mod provider;

pub use evidence::{
    AuthorityKind, ChainOfEvidence, DecisionScore, LawStatus, PdfSpan, PeerReviewCritique,
    PrimaryAuthority, VerificationReport, VerificationStatus, apply_peer_review,
    evaluate_evidence_packet, validate_evidence,
};
#[cfg(feature = "live-ai")]
pub use http_provider::{HttpDecisionProvider, HttpProviderConfig, LiveProviderKind};
pub use peer_review::{PipelineRequest, PipelineVerificationResult, run_verification_pipeline};
pub use provider::{
    DecisionAnswer, DecisionProvider, DecisionQuestion, MockDecisionProvider, RoutingOutcome,
    ThresholdConfig, decide_safely, route_probability,
};
