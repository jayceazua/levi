/** Evidence chain, primary authority citations, and verification pipeline contracts. */

export type AuthorityKind = "statute" | "regulation" | "admin";

export type EvidenceAuthorityKind =
  "statute" | "regulation" | "admin" | "case" | "secondary";

export type LawStatus =
  "enacted" | "proposed" | "draft_guidance" | "superseded";

export type VerificationStatus =
  "pending_peer_review" | "evidence_checked" | "needs_review" | "rejected";

export type RoutingOutcome = "auto_tag" | "escalate" | "safe_default";

export interface PdfSpan {
  readonly file: string;
  readonly page: number;
  readonly sha256: string;
  readonly excerpt: string;
}

export interface PrimaryAuthority {
  readonly kind: EvidenceAuthorityKind;
  readonly jurisdiction: string;
  readonly citation: string;
  readonly effective_window: string;
  readonly source_lock_key: string | null;
  readonly verbatim_excerpt: string;
}

export interface DecisionScore {
  readonly model_id: string;
  readonly entailment_yes_prob: number;
  readonly threshold_version: string;
}

export interface ChainOfEvidence {
  readonly schema_version: string;
  readonly claim_id: string;
  readonly tax_year: number;
  readonly law_status: LawStatus;
  readonly claim: string;
  readonly fact_refs: readonly string[];
  readonly pdf_spans: readonly PdfSpan[];
  readonly primary_authority: readonly PrimaryAuthority[];
  readonly contrary_or_exceptions: readonly string[];
  readonly decision_scores: DecisionScore;
  readonly status: VerificationStatus;
}

export interface PeerReviewCritique {
  readonly reviewer_model_id: string;
  readonly blocking_objections: readonly string[];
}

export interface VerificationReport {
  readonly claim_id: string;
  readonly tax_year: number;
  readonly status: VerificationStatus;
  readonly routing: RoutingOutcome;
  readonly reasons: readonly string[];
}

export interface CitationRef {
  readonly id: number;
  readonly kind: AuthorityKind;
  readonly jurisdiction: string;
  readonly title: string;
  readonly detail: string;
  readonly url: string;
}
