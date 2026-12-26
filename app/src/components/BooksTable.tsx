import type { ReactElement } from "react";

import { formatCents } from "../data/workspace";
import type { BookRow, BookVerification } from "../types/levi";
import { StatusPill, type StatusTone } from "./StatusPill";

export interface BooksTableProps {
  readonly rows: readonly BookRow[];
  readonly selectedRowId?: string | undefined;
  readonly onSelectRow?: ((row: BookRow) => void) | undefined;
}

const VERIFICATION_META: Record<
  BookVerification,
  { readonly label: string; readonly tone: StatusTone }
> = {
  verified: { label: "Verified", tone: "green" },
  needs_proof: { label: "Needs Proof", tone: "red" },
  personal: { label: "Personal", tone: "blue" },
};

const TIER_LABELS: Record<BookRow["tier"], string> = {
  tier_a_conservative: "Tier A",
  tier_b_expanded: "Tier B",
  needs_receipt: "Receipt?",
  personal: "Personal",
};

function formatSourceLocation(row: BookRow): string {
  const isCsv = row.sourcePdf.toLowerCase().endsWith(".csv");
  return isCsv
    ? `${row.sourcePdf} · row ${String(row.sourcePage)}`
    : `${row.sourcePdf} · p.${String(row.sourcePage)}`;
}

/** Spreadsheet-style categorized transaction table linking each row to its source file and page or row. */
export function BooksTable({
  rows,
  selectedRowId,
  onSelectRow,
}: BooksTableProps): ReactElement {
  return (
    <div className="table-wrap">
      <table className="data-table">
        <thead>
          <tr>
            <th>Date</th>
            <th>Merchant &amp; Owner</th>
            <th>Category</th>
            <th>Tier</th>
            <th className="num">Amount</th>
            <th>Source &amp; Location</th>
            <th>Status</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => {
            const meta = VERIFICATION_META[row.verification];
            const sourceLabel = formatSourceLocation(row);
            const isSelected = selectedRowId === row.id;
            return (
              <tr key={row.id}>
                <td className="mono-sm">{row.date}</td>
                <td>
                  <strong>{row.merchant}</strong>
                  <div className="muted">
                    {row.owner === "primary" ? "Primary" : "Spouse"}
                  </div>
                </td>
                <td>{row.category}</td>
                <td>
                  <span className="pill">{TIER_LABELS[row.tier]}</span>
                </td>
                <td className="num mono-sm">{formatCents(row.amountCents)}</td>
                <td className="mono-sm source-cell" title={sourceLabel}>
                  {onSelectRow !== undefined ? (
                    <button
                      type="button"
                      className={`pill-btn${isSelected ? " active" : ""}`}
                      onClick={() => {
                        onSelectRow(row);
                      }}
                    >
                      {sourceLabel}
                    </button>
                  ) : (
                    sourceLabel
                  )}
                </td>
                <td>
                  <StatusPill tone={meta.tone} label={meta.label} />
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
