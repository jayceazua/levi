import type { OnboardingDraft } from "../components/onboarding/onboardingTypes";
import { FILING_OPTIONS } from "../data/onboarding";
import type { AppTab, IngestReport } from "../types/levi";

export interface ChecklistAction {
  readonly stepNumber: number;
  readonly title: string;
  readonly detail: string;
  readonly done: boolean;
  readonly ctaLabel: string;
  readonly targetTab: AppTab;
}

export interface BooksStatus {
  readonly value: string;
  readonly tone: string;
  readonly meta: string;
  readonly balanced: boolean;
}

/** Resolves a human-readable filing status label from the canonical onboarding options. */
export function resolveFilingLabel(
  statusId: OnboardingDraft["filingStatus"],
): string {
  const match = FILING_OPTIONS.find((option) => option.id === statusId);
  return match?.label ?? statusId;
}

/** Computes summary status text and balance state for ingested or sample statement books. */
export function resolveBooksStatus(
  ingestReport: IngestReport | null,
  sampleMode = false,
): BooksStatus {
  if (ingestReport === null) {
    if (sampleMode) {
      return {
        value: "$0.00 delta",
        tone: "status-ok",
        meta: "8 sample rows verified",
        balanced: true,
      };
    }
    return {
      value: "No statements",
      tone: "",
      meta: "Import CSV, PDF, or Excel in Books",
      balanced: false,
    };
  }
  const numericDelta = Number(ingestReport.reconciliation.delta);
  const balanced =
    Number.isFinite(numericDelta) && Math.abs(numericDelta) === 0;
  return {
    value: balanced
      ? "$0.00 delta"
      : `${ingestReport.reconciliation.delta} delta`,
    tone: balanced ? "status-ok" : "status-warn",
    meta: `${String(ingestReport.transactions.length)} transactions parsed`,
    balanced,
  };
}

function resolveBooksStepDetail(
  ingestReport: IngestReport | null,
  booksStatus: BooksStatus,
): string {
  if (ingestReport !== null) {
    return `Reconciled ${String(ingestReport.transactions.length)} rows (${booksStatus.value})`;
  }
  if (booksStatus.balanced) {
    return `${booksStatus.meta} (${booksStatus.value})`;
  }
  return "Verify bank/card statements to an exact $0.00 delta before filing.";
}

/** Builds the 4-step filing readiness checklist displayed on the workspace overview. */
export function buildOverviewChecklist(
  draft: OnboardingDraft,
  domicile: string,
  vaultYears: readonly number[],
  ingestReport: IngestReport | null,
  booksStatus: BooksStatus,
  hasFirstPass = false,
): readonly ChecklistAction[] {
  const hasVaultFolder = draft.workspaceRoot.trim().length > 0;
  const yearUnit = vaultYears.length === 1 ? "year" : "years";

  return [
    {
      stepNumber: 1,
      title: "Configure household & tax folder",
      detail: hasVaultFolder
        ? `Folder ready · ${resolveFilingLabel(draft.filingStatus)} · Domicile ${domicile}`
        : "Set your filing status, residency, dependents, and local folder.",
      done: hasVaultFolder,
      ctaLabel: hasVaultFolder ? "Edit setup" : "Start setup",
      targetTab: "onboarding",
    },
    {
      stepNumber: 2,
      title: "Add tax documents or backfill prior years",
      detail:
        vaultYears.length > 0
          ? `${String(vaultYears.length)} tax ${yearUnit} in vault (${vaultYears.join(", ")})`
          : "Drop current-year files or add older tax years anytime.",
      done: vaultYears.length > 0,
      ctaLabel: "Open vault",
      targetTab: "vault",
    },
    {
      stepNumber: 3,
      title: "Import & reconcile statements",
      detail: resolveBooksStepDetail(ingestReport, booksStatus),
      done: booksStatus.balanced,
      ctaLabel: "Open books",
      targetTab: "books",
    },
    {
      stepNumber: 4,
      title: "Inspect IRS forms & export binder",
      detail: hasFirstPass
        ? "First-pass Form 1040 populated locally — review Attention items and export."
        : "Review line-by-line source proof on Form 1040 / Schedule C and export your binder.",
      done: hasFirstPass,
      ctaLabel: "View forms",
      targetTab: "forms",
    },
  ];
}
