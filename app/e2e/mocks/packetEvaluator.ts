/** Pure Layer 1–3 citation authority and tax-year window evaluator for E2E evals. */

export interface MockEvidenceCitation {
  readonly url?: string;
  readonly effective_from?: number;
  readonly effective_to?: number | null;
  readonly is_enacted?: boolean;
}

export interface MockEvidencePacket {
  readonly claim_id?: string;
  readonly tax_year?: number;
  readonly citations?: readonly MockEvidenceCitation[];
}

export interface MockVerificationReport {
  readonly claim_id: string;
  readonly tax_year: number;
  readonly status: "evidence_checked" | "rejected";
  readonly routing: "auto_tag" | "safe_default";
  readonly reasons: readonly string[];
}

function isUntrustedSourceUrl(sourceUrl: string): boolean {
  return (
    sourceUrl.length > 0 &&
    !sourceUrl.includes("irs.gov") &&
    !sourceUrl.includes("law.cornell.edu")
  );
}

function collectCitationViolations(
  citation: MockEvidenceCitation,
  taxYear: number,
  forFiling: boolean,
): readonly string[] {
  const issues: string[] = [];
  const sourceUrl = citation.url ?? "";
  const effectiveFrom = citation.effective_from ?? 1950;
  const effectiveTo = citation.effective_to ?? null;

  if (isUntrustedSourceUrl(sourceUrl)) {
    issues.push(`Untrusted or non-authoritative source URL: ${sourceUrl}`);
  }
  if (taxYear < effectiveFrom) {
    issues.push(
      `Citation not yet effective in ${String(taxYear)} (starts ${String(effectiveFrom)}).`,
    );
  }
  if (effectiveTo !== null && taxYear > effectiveTo) {
    issues.push(
      `Expired provision: ended after ${String(effectiveTo)}, invalid for ${String(taxYear)}.`,
    );
  }
  if (forFiling && citation.is_enacted === false) {
    issues.push("Proposed legislation blocked by filing gate.");
  }
  return issues;
}

/** Evaluates a claim evidence packet against authority, effective window, and filing gates. */
export function evaluateMockEvidencePacket(
  packet: MockEvidencePacket,
  forFiling: boolean,
): MockVerificationReport {
  const claimId = packet.claim_id ?? "claim";
  const taxYear = packet.tax_year ?? 2025;
  const citations = packet.citations ?? [];
  const reasons: string[] = [];

  if (citations.length === 0) {
    reasons.push("Missing primary IRS/IRC citation.");
  }
  for (const citation of citations) {
    reasons.push(...collectCitationViolations(citation, taxYear, forFiling));
  }

  if (reasons.length > 0) {
    return {
      claim_id: claimId,
      tax_year: taxYear,
      status: "rejected",
      routing: "safe_default",
      reasons,
    };
  }
  return {
    claim_id: claimId,
    tax_year: taxYear,
    status: "evidence_checked",
    routing: "auto_tag",
    reasons: [],
  };
}
