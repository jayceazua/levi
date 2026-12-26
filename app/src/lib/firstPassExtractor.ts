import type {
  DroppedDocumentInput,
  OrganizedDocument,
} from "../types/firstPass";
import {
  extractCapitalGain,
  extractConsolidated1099Boxes,
  isConsolidated1099,
  sumConsolidatedBoxes,
} from "./brokerageTaxForms";
import {
  type KeyValueRow,
  extractFirstTaxYear,
  hasPhrase,
  parseKeyValueRows,
  tokenizeWords,
} from "./docLexer";
import {
  CONSOLIDATED_SPEC,
  type ClassificationSpec,
  DOC_SPECS,
  FALLBACK_SPEC,
} from "./firstPassSpecs";

const PAYER_KEYS: readonly (readonly string[])[] = [
  ["employer"],
  ["employer", "name"],
  ["payer"],
  ["payer", "name"],
  ["partnership"],
  ["partnership", "name"],
  ["s", "corp"],
  ["scorp"],
  ["entity"],
  ["entity", "name"],
  ["lender"],
  ["lender", "name"],
  ["institution"],
  ["broker"],
  ["broker", "name"],
  ["vendor"],
  ["merchant"],
  ["from"],
];

const WITHHOLDING_PHRASES: readonly (readonly string[])[] = [
  ["box", "2"],
  ["federal", "income", "tax", "withheld"],
];

function exactTokensMatch(
  actual: readonly string[],
  expected: readonly string[],
): boolean {
  if (actual.length !== expected.length) {
    return false;
  }
  return actual.every((token, idx) => token === expected[idx]);
}

function findRowAmount(
  rows: readonly KeyValueRow[],
  phrases: readonly (readonly string[])[],
  allowNegative = false,
): number | null {
  for (const phrase of phrases) {
    for (const row of rows) {
      if (
        row.signedAmount !== null &&
        (allowNegative || row.signedAmount >= 0) &&
        hasPhrase(row.labelTokens, phrase)
      ) {
        return row.signedAmount;
      }
    }
  }
  return null;
}

/** Deterministic FNV-1a digest for browser-side duplicate document detection. */
export function hashDocumentText(text: string): string {
  let hash = 2166136261;
  for (let idx = 0; idx < text.length; idx += 1) {
    hash ^= text.charCodeAt(idx);
    hash = Math.imul(hash, 16777619);
  }
  return (hash >>> 0).toString(16).padStart(8, "0");
}

function stripFileExtension(filename: string): string {
  const dotIdx = filename.lastIndexOf(".");
  return dotIdx > 0 ? filename.slice(0, dotIdx) : filename;
}

function extractPayer(filename: string, rows: readonly KeyValueRow[]): string {
  for (const row of rows) {
    if (
      row.valueText.length >= 2 &&
      row.valueText.length <= 64 &&
      PAYER_KEYS.some((key) => exactTokensMatch(row.labelTokens, key))
    ) {
      return row.valueText;
    }
  }
  const stem = stripFileExtension(filename)
    .replaceAll("_", " ")
    .replaceAll("-", " ")
    .trim();
  return stem.length > 0 ? stem : "Uploaded Source";
}

function formatBadge(formLabel: string, payer: string): string {
  if (formLabel === "K-1") {
    return `Schedule 1 · K-1 ${payer}`;
  }
  if (formLabel === "1099-NEC") {
    return `Schedule C · 1099-NEC ${payer}`;
  }
  return `${formLabel} · ${payer}`;
}

/** Joins one or more source badges cleanly for display under a Form 1040 line. */
export function joinSourceBadges(badges: readonly string[]): string | null {
  if (badges.length === 0) {
    return null;
  }
  const first = badges[0] ?? "";
  return badges.length === 1
    ? first
    : `${first} (+${String(badges.length - 1)} more)`;
}

function matchSpecInText(text: string): ClassificationSpec | undefined {
  const tokens = tokenizeWords(text);
  return DOC_SPECS.find((candidate) =>
    candidate.matchPhrases.some((phrase) => hasPhrase(tokens, phrase)),
  );
}

function detectSpec(filename: string, text: string): ClassificationSpec {
  const combined = `${filename}\n${text}`;
  if (isConsolidated1099(combined)) {
    return CONSOLIDATED_SPEC;
  }
  return (
    matchSpecInText(filename) ??
    matchSpecInText(text.slice(0, 1500)) ??
    matchSpecInText(combined) ??
    FALLBACK_SPEC
  );
}

function extractDocumentAmount(
  spec: ClassificationSpec,
  text: string,
  rows: readonly KeyValueRow[],
): number | null {
  if (spec.formLabel === "Consolidated 1099") {
    return sumConsolidatedBoxes(extractConsolidated1099Boxes(text));
  }
  if (spec.formLabel === "1099-B") {
    return extractCapitalGain(text);
  }
  return findRowAmount(rows, spec.amountPhrases, spec.formLabel === "K-1");
}

function formatOptionalDecimal(value: number | null): string | null {
  return value === null ? null : value.toFixed(2);
}

/** Classifies a dropped document and extracts verified box amounts locally without regex. */
export function classifyDroppedDocument(
  input: DroppedDocumentInput,
  fallbackYear: number,
  isDuplicate: boolean,
): OrganizedDocument {
  const combined = `${input.filename}\n${input.text}`;
  const spec = detectSpec(input.filename, input.text);
  const rows = parseKeyValueRows(input.text);
  const detectedYear =
    extractFirstTaxYear(input.filename, 2010, 2029) ??
    extractFirstTaxYear(input.text.slice(0, 1500), 2010, 2029) ??
    extractFirstTaxYear(combined, 2010, 2029);
  const payer = extractPayer(input.filename, rows);
  const amount = extractDocumentAmount(spec, input.text, rows);
  const withholding =
    spec.formLabel === "W-2" ? findRowAmount(rows, WITHHOLDING_PHRASES) : null;

  return {
    filename: input.filename,
    sha256: hashDocumentText(input.text),
    kind: spec.kind,
    form_label: spec.formLabel,
    detected_tax_year: detectedYear,
    target_folder: `${String(detectedYear ?? fallbackYear)}/02_source_docs/${spec.subdir}`,
    payer_name: payer,
    extracted_amount: formatOptionalDecimal(amount),
    withholding_amount: formatOptionalDecimal(withholding),
    target_line_code: spec.targetLine,
    source_badge: formatBadge(spec.formLabel, payer),
    is_duplicate: isDuplicate,
    needs_manual_entry: input.text.trim().length === 0 || amount === null,
  };
}
