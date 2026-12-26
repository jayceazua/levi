import type { ReactElement } from "react";

import { useStatementIngest } from "../hooks/useStatementIngest";
import type { IngestReport } from "../types/levi";
import { InboxRoutingPreview } from "./InboxRoutingPreview";
import { SectionCard } from "./SectionCard";

export interface IngestCardProps {
  readonly onIngestComplete?: ((report: IngestReport) => void) | undefined;
}

/** Local multi-format statement ingestion panel enforcing the $0.00 reconciliation gate. */
export function IngestCard({
  onIngestComplete,
}: IngestCardProps): ReactElement {
  const ingest = useStatementIngest(onIngestComplete);

  return (
    <SectionCard
      id="ingest-heading"
      title="Import Bank Statements"
      description="Read CSV, OFX, QFX, QIF, MT940, or CAMT.053 XML files on your device (auto-detected even if misnamed), skip overlapping duplicates, and verify balances to the penny."
      badge={
        <span className="badge">
          {ingest.inTauriRuntime
            ? "Desktop Ready"
            : "Local Browser (0 bytes uploaded)"}
        </span>
      }
    >
      <div className="grid-2">
        <label className="field">
          <span className="muted">Beginning balance</span>
          <input
            type="text"
            inputMode="decimal"
            value={ingest.beginningBalance}
            onChange={(event) => {
              ingest.setBeginningBalance(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Statement ending balance</span>
          <input
            type="text"
            inputMode="decimal"
            value={ingest.endingBalance}
            onChange={(event) => {
              ingest.setEndingBalance(event.target.value);
            }}
          />
        </label>
      </div>
      <div className="row-between">
        <input
          type="file"
          accept=".csv,.ofx,.qfx,.qif,.sta,.mt940,.xml,.txt"
          multiple
          onChange={(event) => {
            void ingest.handleFileSelection(event);
          }}
        />
        <div className="pills">
          {ingest.inTauriRuntime && (
            <button
              type="button"
              className="btn-secondary"
              disabled={ingest.isReconciling}
              onClick={() => {
                void ingest.handleImportExcel();
              }}
            >
              Import Excel (.xlsx)
            </button>
          )}
          <button
            type="button"
            className="btn-primary"
            disabled={
              ingest.isReconciling || ingest.statementFiles.length === 0
            }
            onClick={() => {
              void ingest.handleRunReconcile();
            }}
          >
            {ingest.isReconciling ? "Reconciling…" : "Ingest & Reconcile"}
          </button>
        </div>
      </div>
      {ingest.statementFiles.length > 0 && (
        <div className="pills" aria-label="Queued statement files">
          {ingest.statementFiles.map((file) => (
            <span key={file.source_file} className="pill">
              {file.source_file}
            </span>
          ))}
        </div>
      )}
      {ingest.errorMessage !== null && (
        <div className="notice" role="alert">
          {ingest.errorMessage}
        </div>
      )}
      <InboxRoutingPreview
        routingPlan={ingest.routingPlan}
        report={ingest.report}
      />
    </SectionCard>
  );
}
