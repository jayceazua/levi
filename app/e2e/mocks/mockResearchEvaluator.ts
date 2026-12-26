/** Node-side mock handler for Levi's run_tax_research IPC command in E2E evals. */

import { evaluateBrowserTaxResearch } from "../../src/lib/researchFallback";
import type { FilingStatus, TaxResearchAnswer } from "../../src/types/levi";

function readStringField(
  source: Record<string, unknown>,
  key: string,
  fallback: string,
): string {
  const value = source[key];
  return typeof value === "string" ? value : fallback;
}

function readNumberField(
  source: Record<string, unknown>,
  key: string,
  fallback: number,
): number {
  const value = source[key];
  return typeof value === "number" ? value : fallback;
}

export function evaluateMockTaxResearch(
  args: Record<string, unknown>,
): TaxResearchAnswer {
  const payload =
    typeof args["request"] === "object" && args["request"] !== null
      ? (args["request"] as Record<string, unknown>)
      : {};
  const filingRaw = readStringField(payload, "filing_status", "single");
  const filingStatus: FilingStatus =
    filingRaw === "married_filing_jointly" ||
    filingRaw === "married_filing_separately" ||
    filingRaw === "head_of_household"
      ? filingRaw
      : "single";

  return evaluateBrowserTaxResearch({
    tax_year: readNumberField(payload, "tax_year", 2025),
    question: readStringField(payload, "question", ""),
    filing_status: filingStatus,
    schedule_c_net_profit:
      typeof payload["schedule_c_net_profit"] === "string"
        ? payload["schedule_c_net_profit"]
        : null,
    w2_wages:
      typeof payload["w2_wages"] === "string" ? payload["w2_wages"] : null,
    domicile_state:
      typeof payload["domicile_state"] === "string"
        ? payload["domicile_state"]
        : null,
    prior_year_residence_state:
      typeof payload["prior_year_residence_state"] === "string"
        ? payload["prior_year_residence_state"]
        : null,
    save_to_knowledge_vault: Boolean(payload["save_to_knowledge_vault"]),
  });
}
