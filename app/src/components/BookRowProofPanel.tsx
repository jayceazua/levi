import type { ReactElement } from "react";

import { formatCents } from "../data/workspace";
import type { BookRow } from "../types/levi";

export interface BookRowProofPanelProps {
  readonly row: BookRow;
  readonly onClose: () => void;
}

/** Inline click-to-source proof card opened from any row in BooksTable. */
export function BookRowProofPanel({
  row,
  onClose,
}: BookRowProofPanelProps): ReactElement {
  const isCsv = row.sourcePdf.toLowerCase().endsWith(".csv");
  const locationLabel = isCsv
    ? `Row ${String(row.sourcePage)}`
    : `Page ${String(row.sourcePage)}`;

  return (
    <div className="proof-doc-card" role="region" aria-label="Row source proof">
      <div className="row-between">
        <div>
          <strong>{row.merchant}</strong>
          <p className="muted">
            {row.date} · {row.category} ·{" "}
            {row.owner === "primary" ? "Primary" : "Spouse"}
          </p>
        </div>
        <button type="button" className="btn-secondary" onClick={onClose}>
          Close
        </button>
      </div>
      <div className="proof-highlight-box">
        <span>
          Source: <strong>{row.sourcePdf}</strong> · {locationLabel}
        </span>
        <strong className="mono-sm">{formatCents(row.amountCents)}</strong>
      </div>
    </div>
  );
}
