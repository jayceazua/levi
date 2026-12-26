import type { OnboardingDraft } from "../components/onboarding/onboardingTypes";
import type { AppTab, IngestReport } from "../types/levi";

export type PbcItemStatus = "received" | "missing" | "review";

export interface MissingDocItem {
  readonly id: string;
  readonly label: string;
  readonly detail: string;
  readonly status: PbcItemStatus;
  readonly targetTab: AppTab;
}

function resolveBankStatus(
  hasBooks: boolean,
  reconciled: boolean,
): {
  readonly status: PbcItemStatus;
  readonly detail: string;
} {
  if (reconciled) {
    return {
      status: "received",
      detail: "Reconciled to $0.00 delta with exact decimal math.",
    };
  }
  if (hasBooks) {
    return {
      status: "review",
      detail:
        "Statements loaded — resolve balance mismatch before locking tax totals.",
    };
  }
  return {
    status: "missing",
    detail:
      "Import statements in Books so inflows and deductions tie out to $0.00.",
  };
}

function resolveIncomeDocsStatus(
  taxYear: number,
  hasVaultYear: boolean,
  firstPassDocCount: number,
): { readonly status: PbcItemStatus; readonly detail: string } {
  if (firstPassDocCount > 0) {
    return {
      status: "received",
      detail: `${String(firstPassDocCount)} document(s) extracted locally onto Form 1040.`,
    };
  }
  if (hasVaultYear) {
    return {
      status: "received",
      detail:
        "Drop messy PDFs in Tax Forms to auto-extract Lines 1a, 2b, 3b, 7 & 8.",
    };
  }
  return {
    status: "missing",
    detail: `No ${String(taxYear)} income forms extracted yet — drop PDFs in Tax Forms.`,
  };
}

/** Builds a clean single-household Missing Docs ("PBC") & pending decisions checklist. */
export function buildMissingDocsChecklist(
  draft: OnboardingDraft,
  vaultYears: readonly number[],
  ingestReport: IngestReport | null,
  redFlagCount: number,
  sampleMode = false,
  firstPassDocCount = 0,
): readonly MissingDocItem[] {
  const hasRealBooks =
    ingestReport !== null && ingestReport.transactions.length > 0;
  const hasBooks = hasRealBooks || sampleMode;
  const reconciled = hasRealBooks
    ? Number(ingestReport.reconciliation.delta) === 0
    : sampleMode;
  const incomeInfo = resolveIncomeDocsStatus(
    draft.taxYear,
    vaultYears.includes(draft.taxYear),
    firstPassDocCount,
  );
  const bankInfo = resolveBankStatus(hasBooks, reconciled);
  return [
    {
      id: "pbc-income-forms",
      label: "W-2 & 1099 income statements (or Consolidated 1099)",
      detail: incomeInfo.detail,
      status: incomeInfo.status,
      targetTab: "forms",
    },
    {
      id: "pbc-bank-statements",
      label: "Bank & card statements (CSV, OFX, QIF, MT940, CAMT.053)",
      detail: bankInfo.detail,
      status: bankInfo.status,
      targetTab: "books",
    },
    {
      id: "pbc-prior-return",
      label: "Prior-year return or IRS transcript",
      detail:
        vaultYears.length >= 2
          ? "Multiple tax years loaded for side-by-side rollover checks."
          : "Optional: add last year's 1040 or transcript anytime to catch dropped forms.",
      status: vaultYears.length >= 2 ? "received" : "missing",
      targetTab: "vault",
    },
    {
      id: "pbc-approvals",
      label: "Open review flags & inline Attention items",
      detail:
        redFlagCount > 0
          ? `${String(redFlagCount)} open ${redFlagCount === 1 ? "item" : "items"} waiting for your approval before export.`
          : "All open flags cleared — ready for final filing binder.",
      status: redFlagCount > 0 ? "review" : "received",
      targetTab: "merchants",
    },
  ];
}
