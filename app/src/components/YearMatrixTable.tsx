import type { ReactElement } from "react";

import type { CoverageStatus, YearVaultRecord } from "../types/levi";
import { StatusPill, type StatusTone } from "./StatusPill";

export interface YearMatrixTableProps {
  readonly records: readonly YearVaultRecord[];
  readonly selectedYear: number;
  readonly onSelectYear: (year: number) => void;
}

const COVERAGE_META: Record<
  CoverageStatus,
  { readonly label: string; readonly tone: StatusTone }
> = {
  complete: { label: "Done", tone: "green" },
  partial: { label: "Partial", tone: "blue" },
  misplaced: { label: "Misplaced", tone: "red" },
  missing: { label: "Missing", tone: "red" },
};

function CellBadge({
  status,
}: {
  readonly status: CoverageStatus;
}): ReactElement {
  const meta = COVERAGE_META[status];
  return <StatusPill tone={meta.tone} label={meta.label} />;
}

/** 2018–2026 multi-year completeness matrix; clicking a year switches the active workspace. */
export function YearMatrixTable({
  records,
  selectedYear,
  onSelectYear,
}: YearMatrixTableProps): ReactElement {
  return (
    <div className="table-wrap">
      <table className="data-table">
        <thead>
          <tr>
            <th>Year</th>
            <th>Statement Pattern</th>
            <th>Books</th>
            <th>Forms</th>
            <th>Return</th>
            <th>IRS Transcript</th>
            <th>Authority Docs</th>
          </tr>
        </thead>
        <tbody>
          {records.map((vaultRecord) => {
            const isSelected = vaultRecord.year === selectedYear;
            return (
              <tr
                key={vaultRecord.year}
                className={isSelected ? "row-selected" : undefined}
              >
                <td>
                  <button
                    type="button"
                    className={`pill-btn${isSelected ? " active" : ""}`}
                    onClick={() => {
                      onSelectYear(vaultRecord.year);
                    }}
                  >
                    {vaultRecord.year}
                  </button>
                </td>
                <td className="muted">{vaultRecord.statementPattern}</td>
                <td>
                  <CellBadge status={vaultRecord.booksStatus} />
                </td>
                <td>
                  <CellBadge status={vaultRecord.formsStatus} />
                </td>
                <td>
                  <CellBadge status={vaultRecord.returnStatus} />
                </td>
                <td>
                  <CellBadge status={vaultRecord.transcriptStatus} />
                </td>
                <td className="muted">{vaultRecord.authorityDocs}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
