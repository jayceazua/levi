import type { ReactElement } from "react";

import { useScheduleLReport } from "../hooks/useScheduleLReport";
import { LIVE_LEDGER_ACCOUNTS } from "../lib/workspaceDataFlow";
import type { IngestReport } from "../types/levi";
import { SectionCard } from "./SectionCard";
import { StatBox } from "./StatBox";
import { StepNavFooter } from "./StepNavFooter";

export interface ScheduleLPanelProps {
  readonly taxYear: number;
  readonly ingestReport: IngestReport | null;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

function resolveLedgerBadge(hasLiveIngest: boolean): string {
  return hasLiveIngest ? "Live Statements" : "Clean Slate";
}

function resolveLedgerCaption(
  hasLiveIngest: boolean,
  sampleMode: boolean,
  transactionCount: number,
): string {
  if (hasLiveIngest) {
    return `Live feed: ${String(transactionCount)} imported transactions → ${String(LIVE_LEDGER_ACCOUNTS.length)} ledger accounts`;
  }
  if (sampleMode) {
    return "Local snapshot loaded · ready to compute Schedule L.";
  }
  return "Import bank statements or Excel books above to populate your live ledger.";
}

function resolveActionLabel(
  runningLedger: boolean,
  hasLiveIngest: boolean,
  sampleMode: boolean,
): string {
  if (runningLedger) {
    return "Computing…";
  }
  if (hasLiveIngest || sampleMode) {
    return "Compute Schedule L";
  }
  return "Import Docs First";
}

/** Double-entry Schedule L & P&L evaluation card extracted from WorkspaceCard. */
export function ScheduleLPanel({
  taxYear,
  ingestReport,
  onBack,
  onNext,
}: ScheduleLPanelProps): ReactElement {
  const scheduleL = useScheduleLReport(taxYear, ingestReport);

  return (
    <SectionCard
      id="ledger-heading"
      title="Business Balance Sheet & Schedule L"
      description="Balanced bookkeeping powers your Trial Balance, Schedule L, and Profit & Loss across 1120-S, 1065, 1120, and 1041 returns."
      badge={
        <span className="badge">
          {resolveLedgerBadge(scheduleL.hasLiveIngest)}
        </span>
      }
    >
      <div className="row-between">
        <span className="muted">
          {resolveLedgerCaption(
            scheduleL.hasLiveIngest,
            scheduleL.sampleMode,
            scheduleL.transactionCount,
          )}
        </span>
        <button
          type="button"
          className="btn-primary"
          disabled={
            scheduleL.runningLedger ||
            (!scheduleL.sampleMode && !scheduleL.hasLiveIngest)
          }
          onClick={() => {
            void scheduleL.computeScheduleL();
          }}
        >
          {resolveActionLabel(
            scheduleL.runningLedger,
            scheduleL.hasLiveIngest,
            scheduleL.sampleMode,
          )}
        </button>
      </div>

      {scheduleL.ledgerError !== null && (
        <div className="notice" role="alert">
          {scheduleL.ledgerError}
        </div>
      )}

      {scheduleL.ledgerReport !== null && (
        <div className="grid-2">
          <StatBox
            label="Trial Balance"
            value={`${scheduleL.ledgerReport.total_debits} / ${scheduleL.ledgerReport.total_credits} (${scheduleL.ledgerReport.trial_balanced ? "Balanced" : "Out of Balance"})`}
            tone={scheduleL.ledgerReport.trial_balanced ? "ok" : "warn"}
          />
          <StatBox
            label="Schedule L Assets"
            value={scheduleL.ledgerReport.schedule_l.total_assets}
          />
          <StatBox
            label="Liabilities + Equity"
            value={`${scheduleL.ledgerReport.schedule_l.total_liabilities} + ${scheduleL.ledgerReport.schedule_l.total_equity}`}
          />
          <StatBox
            label="Net Income (P&L)"
            value={scheduleL.ledgerReport.income_statement.net_income}
          />
        </div>
      )}

      <StepNavFooter
        backLabel="← Back to Transactions"
        nextLabel="Continue to Tax Forms →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
