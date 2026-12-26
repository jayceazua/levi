import type {
  DroppedDocumentInput,
  FirstPassSummary,
  OrganizedDocument,
} from "../types/firstPass";
import { extractConsolidated1099Boxes } from "./brokerageTaxForms";
import {
  classifyDroppedDocument,
  hashDocumentText,
} from "./firstPassExtractor";
import { buildJudgmentCalls } from "./firstPassJudgmentCalls";
import {
  type IncomeBuckets,
  buildPreparedLines,
  createIncomeBuckets,
} from "./firstPassLines";

function recordConsolidated1099(
  buckets: IncomeBuckets,
  doc: OrganizedDocument,
  rawText: string,
): void {
  const boxes = extractConsolidated1099Boxes(rawText);
  if (boxes.interest !== null && boxes.interest > 0) {
    buckets.interest += boxes.interest;
    buckets.intBadges.push(`1099-INT · ${doc.payer_name}`);
    buckets.intFiles.push(doc.filename);
  }
  if (boxes.ordinaryDividends !== null && boxes.ordinaryDividends > 0) {
    buckets.dividends += boxes.ordinaryDividends;
    buckets.divBadges.push(`1099-DIV · ${doc.payer_name}`);
    buckets.divFiles.push(doc.filename);
  }
  if (boxes.qualifiedDividends !== null && boxes.qualifiedDividends > 0) {
    buckets.qualifiedDividends += boxes.qualifiedDividends;
  }
  if (boxes.capitalGains !== null) {
    buckets.capitalGains += boxes.capitalGains;
    buckets.capGainBadges.push(`1099-B · ${doc.payer_name}`);
    buckets.capGainFiles.push(doc.filename);
  }
}

const HOME_OFFICE_KEYWORDS: readonly string[] = [
  "home office",
  "internet",
  "fiber",
  "utility",
];

function recordDocument(
  buckets: IncomeBuckets,
  doc: OrganizedDocument,
  rawText: string,
): void {
  const signalLower = `${doc.filename} ${rawText}`.toLowerCase();
  const hasKeywordSignal = HOME_OFFICE_KEYWORDS.some((keyword) =>
    signalLower.includes(keyword),
  );
  if (
    hasKeywordSignal ||
    doc.form_label === "K-1" ||
    doc.form_label === "1099-NEC" ||
    doc.form_label === "Receipt"
  ) {
    buckets.hasHomeOfficeSignal = true;
  }
  if (doc.withholding_amount !== null) {
    buckets.withholding += Number(doc.withholding_amount);
  }
  if (doc.form_label === "Consolidated 1099") {
    recordConsolidated1099(buckets, doc, rawText);
    return;
  }
  const amount =
    doc.extracted_amount !== null ? Number(doc.extracted_amount) : null;
  if (amount === null) {
    return;
  }
  if (doc.form_label === "1099-B") {
    buckets.capitalGains += amount;
    buckets.capGainBadges.push(doc.source_badge);
    buckets.capGainFiles.push(doc.filename);
    return;
  }
  if (amount <= 0) {
    return;
  }
  const adders: Record<string, () => void> = {
    "W-2": () => {
      buckets.wages += amount;
      buckets.wagesBadges.push(doc.source_badge);
      buckets.wagesFiles.push(doc.filename);
    },
    "1099-INT": () => {
      buckets.interest += amount;
      buckets.intBadges.push(doc.source_badge);
      buckets.intFiles.push(doc.filename);
    },
    "1099-DIV": () => {
      buckets.dividends += amount;
      buckets.divBadges.push(doc.source_badge);
      buckets.divFiles.push(doc.filename);
    },
    "K-1": () => {
      buckets.otherIncome += amount;
      buckets.otherBadges.push(doc.source_badge);
      buckets.otherFiles.push(doc.filename);
    },
    "1099-NEC": () => {
      buckets.otherIncome += amount;
      buckets.otherBadges.push(doc.source_badge);
      buckets.otherFiles.push(doc.filename);
    },
    "1098": () => {
      buckets.mortgageInterest += amount;
    },
    Receipt: () => {
      buckets.receipts += amount;
    },
  };
  adders[doc.form_label]?.();
}

/** Locally organizes a messy document pile and assembles a first-pass Form 1040 (0 bytes sent). */
export function organizeDroppedDocumentsLocal(
  documents: readonly DroppedDocumentInput[],
  taxYear: number,
  standardDeductionDollars: number,
  hasDependentsInProfile: boolean,
): FirstPassSummary {
  const seen = new Set<string>();
  const organized: OrganizedDocument[] = [];
  const reviewFiles: string[] = [];
  const buckets = createIncomeBuckets();
  let duplicatesSkipped = 0;

  for (const input of documents) {
    const digest = hashDocumentText(input.text);
    const isDuplicate = seen.has(digest);
    seen.add(digest);
    const doc = classifyDroppedDocument(input, taxYear, isDuplicate);
    organized.push(doc);
    if (isDuplicate) {
      duplicatesSkipped += 1;
    } else {
      recordDocument(buckets, doc, input.text);
      if (doc.needs_manual_entry) {
        reviewFiles.push(doc.filename);
      }
    }
  }

  const capGainIncluded = Math.max(-3000, buckets.capitalGains);
  const totalIncome =
    Math.round(
      (buckets.wages +
        buckets.interest +
        buckets.dividends +
        capGainIncluded +
        buckets.otherIncome) *
        100,
    ) / 100;
  const taxableIncome = Math.max(
    0,
    Math.round((totalIncome - standardDeductionDollars) * 100) / 100,
  );

  return {
    tax_year: taxYear,
    files_received: documents.length,
    unique_files: documents.length - duplicatesSkipped,
    duplicates_skipped: duplicatesSkipped,
    needs_review_count: reviewFiles.length,
    organized_documents: organized,
    prepared_lines: buildPreparedLines(
      buckets,
      taxYear,
      standardDeductionDollars,
      totalIncome,
      taxableIncome,
    ),
    judgment_calls: buildJudgmentCalls(
      buckets,
      standardDeductionDollars,
      hasDependentsInProfile,
      reviewFiles,
    ),
    wages_total: buckets.wages.toFixed(2),
    interest_total: buckets.interest.toFixed(2),
    dividends_total: buckets.dividends.toFixed(2),
    qualified_dividends_total: buckets.qualifiedDividends.toFixed(2),
    capital_gains_total: capGainIncluded.toFixed(2),
    other_income_total: buckets.otherIncome.toFixed(2),
    mortgage_interest_total: buckets.mortgageInterest.toFixed(2),
    receipts_total: buckets.receipts.toFixed(2),
    withholding_total: buckets.withholding.toFixed(2),
    total_income: totalIncome.toFixed(2),
    taxable_income: taxableIncome.toFixed(2),
  };
}
