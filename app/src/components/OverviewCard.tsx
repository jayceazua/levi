import type { ReactElement } from "react";

import { formatCents } from "../data/workspace";
import { buildMissingDocsChecklist } from "../lib/missingDocsChecklist";
import {
  buildOverviewChecklist,
  resolveBooksStatus,
  resolveFilingLabel,
} from "../lib/overviewChecklist";
import type { AppTab, IngestReport } from "../types/levi";
import { MissingDocsChecklist } from "./MissingDocsChecklist";
import type { OnboardingDraft } from "./onboarding/onboardingTypes";

export interface OverviewCardProps {
  readonly draft: OnboardingDraft;
  readonly vaultYears: readonly number[];
  readonly ingestReport: IngestReport | null;
  readonly sampleMode: boolean;
  readonly firstPassDocCount: number;
  readonly redFlagCount: number;
  readonly conservativeCents: number;
  readonly privacyBadge: string;
  readonly onSelectTab: (tab: AppTab) => void;
}

/** Workspace home showing live vault status, reconciliation delta, and filing steps. */
export function OverviewCard({
  draft,
  vaultYears,
  ingestReport,
  sampleMode,
  firstPassDocCount,
  redFlagCount,
  conservativeCents,
  privacyBadge,
  onSelectTab,
}: OverviewCardProps): ReactElement {
  const domicile = draft.domicileState || draft.mailingState || "Not set";
  const priorResidence = draft.priorYearResidenceState.trim();
  const booksStatus = resolveBooksStatus(ingestReport, sampleMode);
  const yearLabel = String(draft.taxYear);
  const reviewValue =
    redFlagCount > 0 ? `${String(redFlagCount)} open` : "Clear";
  const reviewMeta =
    conservativeCents > 0
      ? `${formatCents(conservativeCents)} verified Schedule C`
      : "No open review flags";
  const checklistItems = buildOverviewChecklist(
    draft,
    domicile,
    vaultYears,
    ingestReport,
    booksStatus,
    firstPassDocCount > 0,
  );
  const pbcItems = buildMissingDocsChecklist(
    draft,
    vaultYears,
    ingestReport,
    redFlagCount,
    sampleMode,
    firstPassDocCount,
  );

  return (
    <div className="overview-stack">
      <section className="summary-band" aria-label="Workspace overview metrics">
        <div className="summary-cell">
          <span className="summary-label">Vault Years</span>
          <strong className="summary-value">{String(vaultYears.length)}</strong>
          <span className="summary-meta">
            {vaultYears.length > 0
              ? `Active: TY ${yearLabel}`
              : `Ready for TY ${yearLabel}`}
          </span>
        </div>
        <div className="summary-cell">
          <span className="summary-label">Reconciliation</span>
          <strong className={`summary-value ${booksStatus.tone}`}>
            {booksStatus.value}
          </strong>
          <span className="summary-meta">{booksStatus.meta}</span>
        </div>
        <div className="summary-cell">
          <span className="summary-label">Review Queue</span>
          <strong className="summary-value">{reviewValue}</strong>
          <span className="summary-meta">{reviewMeta}</span>
        </div>
      </section>

      <section className="overview-list" aria-label="Filing checklist">
        {checklistItems.map((item) => (
          <div key={item.stepNumber} className="overview-row">
            <div className="overview-row-main">
              <div className="overview-row-title">
                <span
                  className={`overview-step-index${item.done ? " overview-step-done" : ""}`}
                >
                  {item.done ? "✓" : item.stepNumber}
                </span>
                <strong>{item.title}</strong>
              </div>
              <span className="muted">{item.detail}</span>
            </div>
            <button
              type="button"
              className={
                item.stepNumber === 1 && !item.done
                  ? "btn-primary"
                  : "btn-secondary"
              }
              onClick={() => {
                onSelectTab(item.targetTab);
              }}
            >
              {item.ctaLabel}
            </button>
          </div>
        ))}
      </section>

      <MissingDocsChecklist items={pbcItems} onSelectTab={onSelectTab} />

      <div className="overview-meta-bar">
        <span>
          <strong>Filing:</strong> {resolveFilingLabel(draft.filingStatus)}
        </span>
        <span>
          <strong>Domicile:</strong> {domicile}
        </span>
        {priorResidence.length > 0 && priorResidence !== domicile && (
          <span>
            <strong>Prior-year residence:</strong> {priorResidence}
          </span>
        )}
        <span>
          <strong>Privacy:</strong> {privacyBadge}
        </span>
      </div>
    </div>
  );
}
