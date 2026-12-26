import type { YearVaultRecord } from "../types/levi";

/** Synthetic 2018–2026 completeness records illustrating real-world hygiene checks. */
export const DEMO_YEAR_VAULT: readonly YearVaultRecord[] = [
  {
    year: 2018,
    statementPattern: "Q1–Q4 + combined PDF",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "partial",
    returnStatus: "complete",
    transcriptStatus: "missing",
    authorityDocs: "None",
    hygieneFlags: [
      "Combined full-year PDF overlaps Q1–Q4 splits — enable dedupe before summing.",
      "IRS 2018 Transcript not archived in vault.",
    ],
  },
  {
    year: 2019,
    statementPattern: "Part 1 + Part 2 PDFs",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "partial",
    returnStatus: "complete",
    transcriptStatus: "missing",
    authorityDocs: "None",
    hygieneFlags: ["IRS 2019 Transcript missing."],
  },
  {
    year: 2020,
    statementPattern: "Full-year PDF + combined 1099",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "complete",
    returnStatus: "complete",
    transcriptStatus: "missing",
    authorityDocs: "None",
    hygieneFlags: [
      "Combined platform-forms PDF overlaps individual PDFs (dedupe check).",
      "IRS 2020 Transcript missing.",
    ],
  },
  {
    year: 2021,
    statementPattern: "12 monthly PDFs × 2",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "complete",
    returnStatus: "complete",
    transcriptStatus: "missing",
    authorityDocs: "Form 2848 + 8821 (signed)",
    hygieneFlags: [
      "Multiple draft/signed copies of POA (Form 2848) and Form 8821 detected.",
      "IRS 2021 Transcript not yet saved locally.",
    ],
  },
  {
    year: 2022,
    statementPattern: "Jan–Jun + Jul–Dec PDFs",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "complete",
    returnStatus: "complete",
    transcriptStatus: "complete",
    authorityDocs: "Form 8822 (vault root)",
    hygieneFlags: [
      "Misplaced file check: a 2023 IRS Transcript was filed under 2022.",
    ],
  },
  {
    year: 2023,
    statementPattern: "Jan–Jun + Jul–Dec PDFs",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "complete",
    returnStatus: "complete",
    transcriptStatus: "misplaced",
    authorityDocs: "Ext Ack + Filing Ack",
    hygieneFlags: [
      "2023 IRS Transcript appears misplaced in the 2022 folder.",
      "Prior-year K-1 (2022) sits inside 2023 — confirm carryover link.",
    ],
  },
  {
    year: 2024,
    statementPattern: "Jan–Apr + May–Dec PDFs",
    statementsStatus: "complete",
    booksStatus: "complete",
    formsStatus: "partial",
    returnStatus: "missing",
    transcriptStatus: "missing",
    authorityDocs: "Verify Form 8822 address",
    hygieneFlags: [
      "Possible duplicate W-2 PDFs detected (match by EIN + Box 1 hash).",
      "IRS 2024 Transcript and Filing Ack missing.",
    ],
  },
  {
    year: 2025,
    statementPattern: "No statements yet",
    statementsStatus: "missing",
    booksStatus: "missing",
    formsStatus: "missing",
    returnStatus: "missing",
    transcriptStatus: "missing",
    authorityDocs: "None",
    hygieneFlags: ["Year folder is empty — drop statements into 01_inbox/."],
  },
  {
    year: 2026,
    statementPattern: "In progress (draft rules)",
    statementsStatus: "partial",
    booksStatus: "partial",
    formsStatus: "missing",
    returnStatus: "missing",
    transcriptStatus: "missing",
    authorityDocs: "None",
    hygieneFlags: [
      "2026 rules are preliminary — split Jan–Jun and Jul–Dec mileage dates before exporting.",
    ],
  },
];

const FALLBACK_VAULT_RECORD: YearVaultRecord = {
  year: 2026,
  statementPattern: "In progress (draft rules)",
  statementsStatus: "partial",
  booksStatus: "partial",
  formsStatus: "missing",
  returnStatus: "missing",
  transcriptStatus: "missing",
  authorityDocs: "None",
  hygieneFlags: [],
};

export function getYearVaultRecord(year: number): YearVaultRecord {
  return (
    DEMO_YEAR_VAULT.find((item) => item.year === year) ?? FALLBACK_VAULT_RECORD
  );
}
