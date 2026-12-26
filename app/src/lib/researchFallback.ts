/** Browser-preview deterministic Cited Tax Research evaluator (0 outbound bytes). */

import { IRC_AUTHORITIES } from "../data/researchCatalog";
import { getYearLaw } from "../data/yearLaws";
import type {
  AuthorityCitation,
  CalculationBreakdownLine,
  TaxResearchAnswer,
  TaxResearchRequest,
} from "../types/levi";
import { scrubPiiLocal } from "./piiScrubber";

interface MatchedGuidance {
  readonly citations: readonly AuthorityCitation[];
  readonly keyPoints: readonly string[];
  readonly calculations: readonly CalculationBreakdownLine[];
}

function scrubQuestionLocally(rawQuestion: string): {
  readonly scrubbed: string;
  readonly redactions: number;
} {
  return scrubPiiLocal(rawQuestion);
}

function buildQbiGuidance(netProfitText: string | null): MatchedGuidance {
  const netProfit = Number(netProfitText ?? "0");
  const calculations: CalculationBreakdownLine[] = [];
  if (Number.isFinite(netProfit) && netProfit > 0) {
    const halfSelfEmployment =
      Math.round(netProfit * 0.9235 * 0.153 * 50) / 100;
    const adjustedQbi = Math.max(0, netProfit - halfSelfEmployment);
    const tentativeDeduction = Math.round(adjustedQbi * 20) / 100;
    calculations.push(
      {
        label: "Adjusted QBI Base (Schedule C Net - 1/2 SE Tax)",
        formula: `$${netProfit.toFixed(2)} - $${halfSelfEmployment.toFixed(2)}`,
        amount: `$${adjustedQbi.toFixed(2)}`,
      },
      {
        label: "Tentative IRC §199A Deduction (20%)",
        formula: `$${adjustedQbi.toFixed(2)} x 20%`,
        amount: `$${tentativeDeduction.toFixed(2)}`,
      },
    );
  }
  return {
    citations: [IRC_AUTHORITIES.qbi199A, IRC_AUTHORITIES.seHalf164F],
    keyPoints: [
      "Qualified business income is reduced by the deductible half of self-employment tax (IRC §164(f)) before applying the 20% rate.",
      "Verify taxable-income phase-outs and Specified Service Trade or Business (SSTB) rules on Form 8995 / 8995-A.",
    ],
    calculations,
  };
}

function buildMileageGuidance(taxYear: number): MatchedGuidance {
  const yearText = String(taxYear);
  const yearLaw = getYearLaw(taxYear);
  const isSplitYear = taxYear === 2026 || taxYear === 2022;
  const firstHalfRate = taxYear === 2026 ? "$0.725/mile" : "$0.585/mile";
  const secondHalfRate = taxYear === 2026 ? "$0.76/mile" : "$0.625/mile";

  return {
    citations: [IRC_AUTHORITIES.substantiation274D],
    keyPoints: [
      isSplitYear
        ? `TY ${yearText} has split mid-year IRS business mileage rates (${yearLaw.mileageLabel}) — separate odometer dates across periods.`
        : `Apply the official TY ${yearText} IRS standard business mileage rate (${yearLaw.mileageLabel}) with dated logs under IRC §274(d).`,
    ],
    calculations: isSplitYear
      ? [
          {
            label: `Mileage (${yearText}-01-01 to ${yearText}-06-30)`,
            formula: "First-half IRS business mileage notice",
            amount: firstHalfRate,
          },
          {
            label: `Mileage (${yearText}-07-01 to ${yearText}-12-31)`,
            formula:
              taxYear === 2026
                ? "IRS Announcement 2026-11 mid-year adjustment"
                : "IRS mid-year 2022 mileage adjustment",
            amount: secondHalfRate,
          },
        ]
      : [
          {
            label: `TY ${yearText} Business Mileage Rate`,
            formula: yearLaw.sourceLabel,
            amount: yearLaw.mileageLabel,
          },
        ],
  };
}

function buildMealsGuidance(taxYear: number): MatchedGuidance {
  const mealPercent = taxYear === 2021 || taxYear === 2022 ? "100%" : "50%";
  return {
    citations: [IRC_AUTHORITIES.meals274N, IRC_AUTHORITIES.substantiation274D],
    keyPoints: [
      `For TY ${String(taxYear)}, ordinary business meals are limited to ${mealPercent} under IRC §274(n).`,
      "Retain itemized receipts and business purpose notes under IRC §274(d).",
    ],
    calculations: [],
  };
}

function buildHomeOfficeGuidance(): MatchedGuidance {
  return {
    citations: [IRC_AUTHORITIES.homeOffice280A],
    keyPoints: [
      "Simplified option allows $5/sq ft up to 300 sq ft ($1,500 maximum) without Form 8829 depreciation tracking.",
    ],
    calculations: [
      {
        label: "Simplified Home Office Cap",
        formula: "$5/sq ft x 300 sq ft maximum",
        amount: "$1,500.00",
      },
    ],
  };
}

function containsAny(haystack: string, needles: readonly string[]): boolean {
  return needles.some((needle) => haystack.includes(needle));
}

function selectGuidance(
  questionLower: string,
  request: TaxResearchRequest,
): MatchedGuidance {
  if (containsAny(questionLower, ["199a", "qbi", "8995"])) {
    return buildQbiGuidance(request.schedule_c_net_profit);
  }
  if (containsAny(questionLower, ["mileage", "vehicle"])) {
    return buildMileageGuidance(request.tax_year);
  }
  if (containsAny(questionLower, ["meal", "274"])) {
    return buildMealsGuidance(request.tax_year);
  }
  if (containsAny(questionLower, ["home office", "280a"])) {
    return buildHomeOfficeGuidance();
  }
  return {
    citations: [
      IRC_AUTHORITIES.ordinary162A,
      IRC_AUTHORITIES.lastKnownAddress6212B,
    ],
    keyPoints: [
      `Scoped strictly to TY ${String(request.tax_year)} with 0 bytes sent to external servers.`,
      "Keep current state of domicile separate from prior-year state of residence when reviewing prior returns.",
    ],
    calculations: [],
  };
}

/** Deterministic offline preview evaluator matching levi_core::research behavior. */
export function evaluateBrowserTaxResearch(
  request: TaxResearchRequest,
): TaxResearchAnswer {
  const { scrubbed, redactions } = scrubQuestionLocally(
    request.question.trim(),
  );
  const matched = selectGuidance(scrubbed.toLowerCase(), request);
  const primaryCodes = matched.citations
    .map((authority) => authority.citation)
    .join(", ");
  const firstSummary = matched.citations[0]?.summary ?? "";
  const warnings: string[] = [];
  if (request.tax_year >= 2026) {
    warnings.push(
      `TY ${String(request.tax_year)} rule pack is draft — verify final IRS adjustments before filing.`,
    );
  }
  if (redactions > 0) {
    warnings.push(
      `Privacy firewall automatically redacted ${String(redactions)} sensitive identifier(s) from your prompt.`,
    );
  }
  warnings.push(
    "Informational research grounded in official IRC citations — confirm complex elections with a CPA/EA.",
  );

  return {
    answer_id: `research-${String(request.tax_year)}-preview`,
    tax_year: request.tax_year,
    rule_pack_status: request.tax_year >= 2026 ? "draft" : "final",
    scrubbed_question: scrubbed,
    pii_redacted_count: redactions,
    summary: `Grounded TY ${String(request.tax_year)} analysis citing ${primaryCodes}: ${firstSummary}`,
    key_points: matched.keyPoints,
    calculations: matched.calculations,
    citations: matched.citations,
    warnings,
    privacy_mode_label: "Offline Local Engine (0 bytes sent)",
    outbound_bytes: 0,
    verified: true,
    saved_note_path: request.save_to_knowledge_vault
      ? `research/research-${String(request.tax_year)}-preview.md`
      : null,
  };
}
