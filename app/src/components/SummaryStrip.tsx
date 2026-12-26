import type { ReactElement } from "react";

import { formatCents } from "../data/workspace";

export interface SummaryStripProps {
  readonly conservativeCents: number;
  readonly conservativeCount: number;
  readonly demoRefundDollars: number;
  readonly reconciliationLabel?: string | undefined;
  readonly reconciliationValue?: string | undefined;
  readonly reconciliationDetail?: string | undefined;
  readonly reconciliationTone?: "ok" | "warn" | undefined;
  readonly scheduleCLabel?: string | undefined;
  readonly refundLabel?: string | undefined;
  readonly refundDetail?: string | undefined;
}

/** Factura-inspired single hairline-divided 3-column KPI strip for ledger, review, and export views. */
export function SummaryStrip({
  conservativeCents,
  conservativeCount,
  demoRefundDollars,
  reconciliationLabel = "Reconciliation",
  reconciliationValue = "$0.00 delta",
  reconciliationDetail = "Exact zero-cent tolerance",
  reconciliationTone = "ok",
  scheduleCLabel = "Schedule C Verified",
  refundLabel = "Estimated Impact",
  refundDetail = "Updates live from verified rows",
}: SummaryStripProps): ReactElement {
  return (
    <section className="summary-band" aria-label="Live summary metrics">
      <div className="summary-cell">
        <span className="summary-label">{reconciliationLabel}</span>
        <strong
          className={`summary-value ${reconciliationTone === "warn" ? "status-warn" : "status-ok"}`}
        >
          {reconciliationValue}
        </strong>
        <span className="summary-meta">{reconciliationDetail}</span>
      </div>
      <div className="summary-cell">
        <span className="summary-label">{scheduleCLabel}</span>
        <strong className="summary-value">
          {formatCents(conservativeCents)}
        </strong>
        <span className="summary-meta">
          {conservativeCount} verified groups
        </span>
      </div>
      <div className="summary-cell">
        <span className="summary-label">{refundLabel}</span>
        <strong className="summary-value">
          ${demoRefundDollars.toLocaleString("en-US")}
        </strong>
        <span className="summary-meta">{refundDetail}</span>
      </div>
    </section>
  );
}
