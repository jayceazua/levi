import type { ReactElement } from "react";

import type { InboxItemPlanResponse } from "../lib/ipc";
import type { IngestReport } from "../types/levi";
import { StatBox } from "./StatBox";

function isZeroDelta(delta: string): boolean {
  const trimmed = delta.trim();
  const unsigned = trimmed.startsWith("-") ? trimmed.slice(1) : trimmed;
  if (unsigned.length === 0) {
    return false;
  }
  const parsed = Number(unsigned);
  return Number.isFinite(parsed) && parsed === 0;
}

export interface InboxRoutingPreviewProps {
  readonly routingPlan: readonly InboxItemPlanResponse[];
  readonly report: IngestReport | null;
}

/** Displays SHA-256 inbox routing plan and statement reconciliation metrics. */
export function InboxRoutingPreview({
  routingPlan,
  report,
}: InboxRoutingPreviewProps): ReactElement | null {
  const isReconciled = report
    ? isZeroDelta(report.reconciliation.delta)
    : false;

  if (routingPlan.length === 0 && report === null) {
    return null;
  }

  return (
    <>
      {routingPlan.length > 0 && (
        <div className="preview-box stack-xs">
          <strong>File Sorting Preview</strong>
          {routingPlan.map((planItem) => (
            <div
              key={planItem.sha256 + planItem.filename}
              className="row-between"
            >
              <span className="mono-sm">{planItem.filename}</span>
              <span className="mono-sm muted">
                → {planItem.target_subdir.replaceAll("_", " ")}
                {planItem.is_duplicate ? " (Duplicate)" : ""}
                {planItem.needs_manual_entry ? " (Needs review)" : ""}
              </span>
            </div>
          ))}
        </div>
      )}

      {report !== null && (
        <div className="grid-2">
          <StatBox
            label="Unique transactions"
            value={report.transactions.length}
          />
          <StatBox
            label="Duplicates removed"
            value={report.duplicates_removed}
          />
          <StatBox
            label="Expected ending"
            value={report.reconciliation.expected_ending_balance}
          />
          <StatBox
            label="Gate delta"
            value={`${report.reconciliation.delta} (${isReconciled ? "LOCKED" : "FIX"})`}
            tone={isReconciled ? "ok" : "warn"}
          />
        </div>
      )}
    </>
  );
}
