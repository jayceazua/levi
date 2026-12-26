import {
  SAMPLE_JUDGMENT_CALLS,
  buildSampleMessyPile,
} from "../data/sampleMessyPile";
import {
  type TaxFormSheetData,
  buildTaxFormSheets,
} from "../data/taxFormsPreview";
import type {
  DroppedDocumentInput,
  FirstPassSummary,
  JudgmentCallFlag,
} from "../types/firstPass";
import type { IngestReport } from "../types/levi";
import type { K1TransferPayload } from "../types/passthrough";
import { buildFirstPassFormSheets } from "./firstPassSheets";
import { buildLiveTaxFormSheets } from "./liveTaxForms";

export function resolveTaxFormBadge(
  sampleMode: boolean,
  hasFirstPass: boolean,
  hasRealData: boolean,
): string {
  if (hasFirstPass) {
    return "First Pass · Auto-Organized";
  }
  if (sampleMode) {
    return "Local Snapshot · Source Linked";
  }
  return hasRealData
    ? "Live Vault · Source Linked"
    : "Clean Slate · Waiting on Docs";
}

export function resolveOverrideBadge(
  domicileState: string,
  priorYearResidenceState: string,
): string | null {
  const hasOverride =
    priorYearResidenceState.length > 0 &&
    domicileState.length > 0 &&
    priorYearResidenceState !== domicileState;
  return hasOverride
    ? `Domicile ${domicileState} · Prior Res. ${priorYearResidenceState}`
    : null;
}

export function resolveActiveSheets(
  firstPass: FirstPassSummary | null,
  sampleMode: boolean,
  ingestReport: IngestReport | null,
  taxYear: number,
  standardDeduction: number,
): readonly TaxFormSheetData[] {
  const hasRealBooks =
    !sampleMode &&
    ingestReport !== null &&
    ingestReport.transactions.length > 0;
  if (firstPass !== null) {
    const firstPassSheets = buildFirstPassFormSheets(firstPass);
    if (!hasRealBooks && !sampleMode) {
      return firstPassSheets;
    }
    const baseSheets = hasRealBooks
      ? buildLiveTaxFormSheets(taxYear, standardDeduction, ingestReport)
      : buildTaxFormSheets(taxYear, standardDeduction);
    const scheduleCSheet = baseSheets.find(
      (sheet) => sheet.id === "schedule_c",
    );
    return scheduleCSheet !== undefined
      ? [...firstPassSheets, scheduleCSheet]
      : firstPassSheets;
  }
  return hasRealBooks
    ? buildLiveTaxFormSheets(taxYear, standardDeduction, ingestReport)
    : buildTaxFormSheets(taxYear, standardDeduction);
}

export function resolveJudgmentCalls(
  firstPass: FirstPassSummary | null,
  sampleMode: boolean,
): readonly JudgmentCallFlag[] {
  if (firstPass !== null) {
    return firstPass.judgment_calls;
  }
  return sampleMode ? SAMPLE_JUDGMENT_CALLS : [];
}

function synthesizeDocsFromSummary(
  summary: FirstPassSummary,
  taxYear: number,
): readonly DroppedDocumentInput[] {
  const docs: DroppedDocumentInput[] = [];
  const wages = summary.prepared_lines.find((line) => line.id === "1040-1a");
  const withheld = summary.prepared_lines.find(
    (line) => line.id === "1040-25a",
  );
  if (wages !== undefined && Number(wages.amount) > 0) {
    const withheldLine =
      withheld !== undefined && Number(withheld.amount) > 0
        ? `\nBox 2 Federal income tax withheld: $${withheld.amount}`
        : "";
    docs.push({
      filename: `Desktop_W2_${String(taxYear)}.txt`,
      text: `Form W-2 Wage and Tax Statement ${String(taxYear)}\nBox 1 Wages, tips, other compensation: $${wages.amount}${withheldLine}`,
    });
  }
  const interest = summary.prepared_lines.find((line) => line.id === "1040-2b");
  if (interest !== undefined && Number(interest.amount) > 0) {
    docs.push({
      filename: `Desktop_1099INT_${String(taxYear)}.txt`,
      text: `Form 1099-INT ${String(taxYear)}\nBox 1 Interest income: $${interest.amount}`,
    });
  }
  const dividends = summary.prepared_lines.find(
    (line) => line.id === "1040-3b",
  );
  if (dividends !== undefined && Number(dividends.amount) > 0) {
    docs.push({
      filename: `Desktop_1099DIV_${String(taxYear)}.txt`,
      text: `Form 1099-DIV ${String(taxYear)}\nBox 1a Total ordinary dividends: $${dividends.amount}`,
    });
  }
  return docs;
}

/** Merges a flowed 1120-S or 1065 Schedule K-1 into existing Form 1040 source docs without erasing W-2/1099s. */
export function buildMergedK1Docs(
  payload: K1TransferPayload,
  taxYear: number,
  existingDocs: readonly DroppedDocumentInput[],
  existingSummary: FirstPassSummary | null,
  sampleMode: boolean,
): readonly DroppedDocumentInput[] {
  const k1Total = payload.box1Amount + (payload.guaranteedPayment ?? 0);
  const safeEntityName = (payload.entityName.trim() || "PassThrough_Entity")
    .split(" ")
    .filter((part) => part.length > 0)
    .join("_");
  const k1Filename = `${safeEntityName}_K1_${String(taxYear)}.pdf`;
  const k1Doc: DroppedDocumentInput = {
    filename: k1Filename,
    text: `Schedule K-1 (Form ${payload.sourceForm}) ${String(taxYear)}\nEntity: ${payload.entityName.trim() || "Pass-Through Entity"}\nBox 1 Ordinary business income: $${k1Total.toFixed(2)}`,
  };
  let baseDocs: readonly DroppedDocumentInput[] = existingDocs;
  if (baseDocs.length === 0 && existingSummary !== null) {
    baseDocs = synthesizeDocsFromSummary(existingSummary, taxYear);
  } else if (baseDocs.length === 0 && sampleMode) {
    baseDocs = buildSampleMessyPile(taxYear).filter(
      (doc) => !doc.filename.includes("Schedule_K1"),
    );
  }
  return [...baseDocs.filter((doc) => doc.filename !== k1Filename), k1Doc];
}
