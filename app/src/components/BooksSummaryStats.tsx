import type { ReactElement } from "react";

import { formatCents } from "../data/workspace";
import type { BooksSummary } from "../lib/books";
import { StatBox } from "./StatBox";

export interface BooksSummaryStatsProps {
  readonly summary: BooksSummary;
}

/** Four-box summary metrics strip for the visible bookkeeping ledger rows. */
export function BooksSummaryStats({
  summary,
}: BooksSummaryStatsProps): ReactElement {
  return (
    <div className="grid-4">
      <StatBox label="Visible Rows" value={summary.count} />
      <StatBox
        label="Business Inflows"
        value={formatCents(summary.inflowCents)}
        tone="ok"
      />
      <StatBox
        label="Business Expenses"
        value={formatCents(summary.businessOutflowCents)}
      />
      <StatBox
        label="Needs Proof"
        value={summary.needsProofCount}
        tone={summary.needsProofCount > 0 ? "warn" : "ok"}
      />
    </div>
  );
}
