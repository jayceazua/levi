import type { ReactElement } from "react";

import type { BackfillDocumentKind } from "../types/levi";
import { BackfillPlanRow, type EditablePlanRow } from "./BackfillPlanRow";

export type { EditablePlanRow };

export interface BackfillPlanTableProps {
  readonly rows: readonly EditablePlanRow[];
  readonly isBusy: boolean;
  readonly onToggleRow: (index: number, included: boolean) => void;
  readonly onChangeYear: (index: number, year: number) => void;
  readonly onChangeKind: (index: number, kind: BackfillDocumentKind) => void;
  readonly onCancel: () => void;
  readonly onCommit: () => void;
}

/** Preview and confirmation table for mixed multi-year backfill files before read-only copy. */
export function BackfillPlanTable({
  rows,
  isBusy,
  onToggleRow,
  onChangeYear,
  onChangeKind,
  onCancel,
  onCommit,
}: BackfillPlanTableProps): ReactElement {
  return (
    <div className="stack-sm">
      <div className="table-wrap">
        <table className="data-table">
          <thead>
            <tr>
              <th>Import</th>
              <th>File</th>
              <th>Tax Year</th>
              <th>Document Type</th>
              <th>Check</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row, rowIndex) => (
              <BackfillPlanRow
                key={row.item.source_path}
                row={row}
                onToggle={(included) => {
                  onToggleRow(rowIndex, included);
                }}
                onChangeYear={(year) => {
                  onChangeYear(rowIndex, year);
                }}
                onChangeKind={(kind) => {
                  onChangeKind(rowIndex, kind);
                }}
              />
            ))}
          </tbody>
        </table>
      </div>
      <div className="row-between">
        <button type="button" className="btn-secondary" onClick={onCancel}>
          Cancel
        </button>
        <button
          type="button"
          className="btn-primary"
          disabled={isBusy}
          onClick={onCommit}
        >
          {isBusy ? "Copying…" : "Copy Read-Only to Vault"}
        </button>
      </div>
    </div>
  );
}
