//! Layers 2 & 3 `ChainOfEvidence` validation and adversarial peer-review routing.

use serde::{Deserialize, Serialize};

use crate::error::Result;

use super::provider::{RoutingOutcome, ThresholdConfig, route_probability};

/// Legislative/guidance status of a tax rule referenced by a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LawStatus {
    /// Enacted statute, final regulation, or active IRS guidance.
    Enacted,
    /// Introduced bill not yet enacted into law.
    Proposed,
    /// Proposed or draft administrative guidance.
    DraftGuidance,
    /// Replaced or repealed prior-year rule.
    Superseded,
}

/// Authority classification distinguishing binding primary law from commentary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityKind {
    /// Internal Revenue Code statute.
    Statute,
    /// Treasury Regulation (26 CFR).
    Regulation,
    /// IRS Revenue Procedure, Notice, Announcement, or IRB guidance.
    Admin,
    /// Court opinion (e.g., Tax Court, Circuit Court).
    Case,
    /// Secondary news, article, or commentary (cannot stand alone for filing).
    Secondary,
}

impl AuthorityKind {
    /// Returns `true` for binding/official primary authority kinds.
    #[must_use]
    pub const fn is_primary(self) -> bool {
        !matches!(self, Self::Secondary)
    }
}

/// Supporting span extracted from a local user PDF document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfSpan {
    /// Relative path inside the user's vault (e.g., `02_supporting_docs/log.pdf`).
    pub file: String,
    /// 1-indexed PDF page number.
    pub page: u32,
    /// Lowercase 64-character hex SHA-256 digest of the source PDF.
    pub sha256: String,
    /// Verbatim text excerpt supporting the claim.
    pub excerpt: String,
}

/// Legal authority entry attached to a [`ChainOfEvidence`] packet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrimaryAuthority {
    /// Authority classification (`statute`, `regulation`, `admin`, `case`, `secondary`).
    pub kind: AuthorityKind,
    /// Jurisdiction code (e.g., `"FED"`).
    pub jurisdiction: String,
    /// Citation label (e.g., `"IRC §6212(b) — Last Known Address"`).
    pub citation: String,
    /// Inclusive ISO date range formatted as `YYYY-MM-DD..YYYY-MM-DD`.
    pub effective_window: String,
    /// Optional key matching `rules/<year>.sources.lock.json`.
    pub source_lock_key: Option<String>,
    /// Verbatim excerpt from the authority supporting the claim.
    pub verbatim_excerpt: String,
}

/// Layer 1 entailment score recorded inside a [`ChainOfEvidence`] packet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionScore {
    /// Model ID that produced the entailment probability.
    pub model_id: String,
    /// Calibrated probability that the cited text supports the claim.
    pub entailment_yes_prob: f64,
    /// Version tag of the calibration threshold set from `evals/`.
    pub threshold_version: String,
}

/// Lifecycle state of a [`ChainOfEvidence`] packet through Layers 2 and 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    /// Passed deterministic schema checks; awaiting peer review.
    PendingPeerReview,
    /// Passed both deterministic checks and Layer 3 peer review.
    EvidenceChecked,
    /// Non-fatal issue or critic objection; surfaced as a Red Flag for human review.
    NeedsReview,
    /// Failed a hard schema or filing-gate rule; cannot be treated as verified.
    Rejected,
}

/// Structured Layer 2 evidence record binding a tax claim to local facts and law.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChainOfEvidence {
    /// Schema version string (currently `"1.0"`).
    pub schema_version: String,
    /// Stable claim identifier.
    pub claim_id: String,
    /// Target federal tax year.
    pub tax_year: i32,
    /// Enactment status of the relied-upon law.
    pub law_status: LawStatus,
    /// Natural-language tax position or review claim.
    pub claim: String,
    /// Identifiers linking back to local transactions, profiles, or form lines.
    pub fact_refs: Vec<String>,
    /// Supporting PDF excerpts with SHA-256 integrity hashes.
    pub pdf_spans: Vec<PdfSpan>,
    /// Supporting authorities checked for effective-date overlap and primacy.
    pub primary_authority: Vec<PrimaryAuthority>,
    /// Known statutory exceptions, limitations, or adverse considerations.
    pub contrary_or_exceptions: Vec<String>,
    /// Layer 1 decision-model entailment score metadata.
    pub decision_scores: DecisionScore,
    /// Current pipeline status.
    pub status: VerificationStatus,
}

/// Structured result emitted by deterministic evidence validation and peer review.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerificationReport {
    /// Claim identifier copied from the evaluated packet.
    pub claim_id: String,
    /// Tax year copied from the evaluated packet.
    pub tax_year: i32,
    /// Resulting verification status after Layer 2 (and optional Layer 3).
    pub status: VerificationStatus,
    /// Layer 1 probability routing outcome derived from `decision_scores`.
    pub routing: RoutingOutcome,
    /// Blocking rejection errors or Red Flag objections explaining the status.
    pub reasons: Vec<String>,
}

/// Layer 3 adversarial peer-review output evaluated in a fresh isolated context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerReviewCritique {
    /// Model ID of the independent critic (optionally a different model family).
    pub reviewer_model_id: String,
    /// Blocking objections that must demote the claim to [`VerificationStatus::NeedsReview`].
    pub blocking_objections: Vec<String>,
}

fn is_valid_sha256_hex(value: &str) -> bool {
    crate::validation::is_valid_sha256_hex(value)
}

fn parse_effective_years(window: &str) -> Option<(i32, i32)> {
    let (start, end) = window.split_once("..")?;
    if start.len() != 10 || end.len() != 10 {
        return None;
    }
    let start_bytes = start.as_bytes();
    let end_bytes = end.as_bytes();
    if start_bytes.get(4) != Some(&b'-')
        || start_bytes.get(7) != Some(&b'-')
        || end_bytes.get(4) != Some(&b'-')
        || end_bytes.get(7) != Some(&b'-')
    {
        return None;
    }
    let sy = start.get(0..4)?.parse::<i32>().ok()?;
    let ey = end.get(0..4)?.parse::<i32>().ok()?;
    let _sm = start.get(5..7)?.parse::<u32>().ok()?;
    let _sd = start.get(8..10)?.parse::<u32>().ok()?;
    let _em = end.get(5..7)?.parse::<u32>().ok()?;
    let _ed = end.get(8..10)?.parse::<u32>().ok()?;
    Some((sy, ey))
}

/// Runs deterministic Layer 2 hard schema & filing-gate checks on a [`ChainOfEvidence`].
#[must_use]
pub fn validate_evidence(
    packet: &ChainOfEvidence,
    for_filing: bool,
) -> (VerificationStatus, Vec<String>) {
    let mut reasons = Vec::new();
    if packet.schema_version != "1.0" {
        return (
            VerificationStatus::Rejected,
            vec![format!(
                "unsupported schema_version '{}'",
                packet.schema_version
            )],
        );
    }
    if !(2018..=2035).contains(&packet.tax_year) {
        return (
            VerificationStatus::Rejected,
            vec![format!("invalid tax_year {}", packet.tax_year)],
        );
    }
    if packet.claim.trim().is_empty() {
        reasons.push("empty claim".into());
    }
    if packet.fact_refs.is_empty() {
        reasons.push("missing fact_refs".into());
    }
    if for_filing && packet.law_status != LawStatus::Enacted {
        reasons.push(format!(
            "non-enacted law_status '{:?}' blocked for filing",
            packet.law_status
        ));
    }
    for span in &packet.pdf_spans {
        if !is_valid_sha256_hex(&span.sha256) {
            reasons.push(format!("invalid pdf_span sha256 for '{}'", span.file));
        }
    }
    if packet.primary_authority.is_empty() {
        reasons.push("primary_authority is empty".into());
        return (VerificationStatus::Rejected, reasons);
    }

    let mut has_primary = false;
    let mut has_year_overlap = false;
    for authority in &packet.primary_authority {
        if authority.kind.is_primary() {
            has_primary = true;
        }
        match parse_effective_years(&authority.effective_window) {
            Some((start_year, end_year)) => {
                if start_year <= packet.tax_year && packet.tax_year <= end_year {
                    has_year_overlap = true;
                }
            }
            None => reasons.push(format!(
                "invalid effective_window '{}'",
                authority.effective_window
            )),
        }
    }
    if !has_year_overlap {
        reasons.push(format!(
            "no authority effective_window overlaps tax_year {}",
            packet.tax_year
        ));
    }
    if !reasons.is_empty() {
        return (VerificationStatus::Rejected, reasons);
    }
    if !has_primary {
        return (
            VerificationStatus::NeedsReview,
            vec!["secondary commentary only; missing primary authority".into()],
        );
    }
    (VerificationStatus::PendingPeerReview, reasons)
}

/// Applies Layer 3 adversarial peer-review objections to a Layer 2 validation result.
#[must_use]
pub fn apply_peer_review(
    status: VerificationStatus,
    mut reasons: Vec<String>,
    critique: Option<&PeerReviewCritique>,
) -> (VerificationStatus, Vec<String>) {
    if status == VerificationStatus::Rejected {
        return (status, reasons);
    }
    if let Some(review) = critique
        && !review.blocking_objections.is_empty()
    {
        reasons.extend(review.blocking_objections.iter().cloned());
        return (VerificationStatus::NeedsReview, reasons);
    }
    if status == VerificationStatus::NeedsReview {
        return (status, reasons);
    }
    (VerificationStatus::EvidenceChecked, reasons)
}

/// Runs Layers 1 (threshold routing), 2 (schema checks), and 3 (peer review) together.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if `packet.decision_scores.entailment_yes_prob`
/// or `thresholds` are out of bounds.
pub fn evaluate_evidence_packet(
    packet: &ChainOfEvidence,
    for_filing: bool,
    thresholds: &ThresholdConfig,
    critique: Option<&PeerReviewCritique>,
) -> Result<VerificationReport> {
    let routing = route_probability(packet.decision_scores.entailment_yes_prob, thresholds)?;
    let (stage2_status, stage2_reasons) = validate_evidence(packet, for_filing);
    let (final_status, reasons) = apply_peer_review(stage2_status, stage2_reasons, critique);

    Ok(VerificationReport {
        claim_id: packet.claim_id.clone(),
        tax_year: packet.tax_year,
        status: final_status,
        routing,
        reasons,
    })
}
