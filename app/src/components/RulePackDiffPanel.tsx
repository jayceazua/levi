import type { ReactElement } from "react";

import type { RuleChangeResponse } from "../lib/ipc";

const MAX_DIFF_ROWS = 8;

export interface RulePackDiffPanelProps {
  readonly priorYear: number;
  readonly taxYear: number;
  readonly changes: readonly RuleChangeResponse[];
}

/** Shows year-over-year changes computed between two federal tax rule packs. */
export function RulePackDiffPanel({
  priorYear,
  taxYear,
  changes,
}: RulePackDiffPanelProps): ReactElement | null {
  if (changes.length === 0) {
    return null;
  }

  return (
    <div className="preview-box stack-xs">
      <div className="row-between">
        <strong>
          Year-Over-Year Rule Changes ({String(priorYear)} → {String(taxYear)})
        </strong>
        <span className="pill">
          {String(changes.length)} {changes.length === 1 ? "change" : "changes"}
        </span>
      </div>
      {changes.slice(0, MAX_DIFF_ROWS).map((change) => (
        <div key={change.field} className="row-between">
          <span className="mono-sm">{change.field}</span>
          <span className="mono-sm muted">
            {change.prior_value ?? "—"} → {change.current_value ?? "—"}
          </span>
        </div>
      ))}
    </div>
  );
}
