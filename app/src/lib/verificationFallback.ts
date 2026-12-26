import type {
  ChainOfEvidence,
  PeerReviewCritique,
  RoutingOutcome,
  VerificationReport,
  VerificationStatus,
} from "../types/levi";

const HIGH_THRESHOLD = 0.85;
const LOW_THRESHOLD = 0.45;

function isAllDigits(text: string): boolean {
  if (text.length === 0) {
    return false;
  }
  for (let idx = 0; idx < text.length; idx += 1) {
    const code = text.charCodeAt(idx);
    if (code < 48 || code > 57) {
      return false;
    }
  }
  return true;
}

function parseIsoYear(datePart: string): number | null {
  if (datePart.length !== 10 || datePart[4] !== "-" || datePart[7] !== "-") {
    return null;
  }
  const yearText = datePart.slice(0, 4);
  const monthText = datePart.slice(5, 7);
  const dayText = datePart.slice(8, 10);
  if (
    !isAllDigits(yearText) ||
    !isAllDigits(monthText) ||
    !isAllDigits(dayText)
  ) {
    return null;
  }
  return Number(yearText);
}

function routeProbability(entailmentProbability: number): RoutingOutcome {
  if (entailmentProbability >= HIGH_THRESHOLD) {
    return "auto_tag";
  }
  if (entailmentProbability < LOW_THRESHOLD) {
    return "safe_default";
  }
  return "escalate";
}

function windowOverlapsYear(effectiveWindow: string, taxYear: number): boolean {
  const parts = effectiveWindow.split("..");
  if (parts.length !== 2) {
    return false;
  }
  const startYear = parseIsoYear(parts[0] ?? "");
  const endYear = parseIsoYear(parts[1] ?? "");
  if (startYear === null || endYear === null) {
    return false;
  }
  return startYear <= taxYear && taxYear <= endYear;
}

/** Browser-preview mirror of `levi_core::decision::evaluate_evidence_packet`. */
export function evaluateEvidenceLocally(
  packet: ChainOfEvidence,
  forFiling: boolean,
  critique: PeerReviewCritique | null,
): VerificationReport {
  const routing = routeProbability(packet.decision_scores.entailment_yes_prob);
  const reasons: string[] = [];

  if (forFiling && packet.law_status !== "enacted") {
    reasons.push(
      `Rules marked "${packet.law_status.replaceAll("_", " ")}" cannot be used for filing until enacted.`,
    );
  }
  if (packet.primary_authority.length === 0) {
    reasons.push("Missing an official IRS source or code citation.");
    return {
      claim_id: packet.claim_id,
      tax_year: packet.tax_year,
      status: "rejected",
      routing,
      reasons,
    };
  }

  const hasPrimary = packet.primary_authority.some(
    (authority) => authority.kind !== "secondary",
  );
  const hasOverlap = packet.primary_authority.some((authority) =>
    windowOverlapsYear(authority.effective_window, packet.tax_year),
  );
  if (!hasOverlap) {
    reasons.push(
      `None of the cited IRS rules apply to tax year ${String(packet.tax_year)}.`,
    );
  }

  let status: VerificationStatus = "pending_peer_review";
  if (reasons.length > 0) {
    status = "rejected";
  } else if (!hasPrimary) {
    status = "needs_review";
    reasons.push("secondary commentary only; missing primary authority");
  }

  if (
    status !== "rejected" &&
    critique !== null &&
    critique.blocking_objections.length > 0
  ) {
    status = "needs_review";
    reasons.push(...critique.blocking_objections);
  } else if (status === "pending_peer_review") {
    status = "evidence_checked";
  }

  return {
    claim_id: packet.claim_id,
    tax_year: packet.tax_year,
    status,
    routing,
    reasons,
  };
}
