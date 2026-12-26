import { type ReactElement, useMemo, useState } from "react";

import {
  DEMO_NEXUS_SUMMARIES,
  DEMO_SALES_ORDERS,
  STANDARD_NEXUS_RULES,
  evaluateSalesTaxLocal,
  mapSalesTaxSummaries,
} from "../data/salesTax";
import { useTauriQuery } from "../hooks/useTauriQuery";
import { type SalesOrderPayload, evaluateSalesTaxNexus } from "../lib/ipc";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { NexusStatus, StateNexusSummary } from "../types/levi";
import { ProgressMeter } from "./ProgressMeter";
import { SalesTaxOrderForm } from "./SalesTaxOrderForm";
import { SectionCard } from "./SectionCard";
import { StatBox } from "./StatBox";
import { StepNavFooter } from "./StepNavFooter";

export interface SalesTaxCardProps {
  readonly onBack: () => void;
}

const NEXUS_BADGE: Record<NexusStatus, string> = {
  safe: "sev-pill sev-green",
  approaching: "sev-pill sev-warn",
  triggered: "sev-pill sev-red",
};

function resolveSalesTaxFallback(
  orders: readonly SalesOrderPayload[],
  sampleMode: boolean,
): readonly StateNexusSummary[] {
  if (orders.length > 0) {
    return evaluateSalesTaxLocal(orders, STANDARD_NEXUS_RULES);
  }
  return sampleMode ? DEMO_NEXUS_SUMMARIES : [];
}

/** Opt-in 50-state sales-tax nexus tracker & marketplace/direct splitter backed by Rust IPC. */
export function SalesTaxCard({ onBack }: SalesTaxCardProps): ReactElement {
  const sampleMode = isSamplePreviewMode();
  const [orders, setOrders] = useState<readonly SalesOrderPayload[]>(
    sampleMode ? DEMO_SALES_ORDERS : [],
  );

  const localFallback = useMemo(
    () => resolveSalesTaxFallback(orders, sampleMode),
    [orders, sampleMode],
  );

  const { data: summaries } = useTauriQuery({
    enabled: orders.length > 0,
    fallback: localFallback,
    dependencies: [orders],
    query: async () => {
      const responseRows = await evaluateSalesTaxNexus(
        orders,
        STANDARD_NEXUS_RULES,
      );
      return mapSalesTaxSummaries(responseRows);
    },
  });

  const triggeredCount = summaries.filter(
    (summary) => summary.status === "triggered",
  ).length;
  const approachingCount = summaries.filter(
    (summary) => summary.status === "approaching",
  ).length;

  return (
    <SectionCard
      id="sales-tax-heading"
      title="Sales Tax Nexus & Worksheets (Opt-In · Free)"
      description="Tracks rolling 12-month economic nexus thresholds and separates marketplace-facilitator sales (Amazon/Etsy) from direct sales you remit."
      badge={
        <span className="badge">
          {sampleMode ? "Sample Preview" : "No Auto-File Fees"}
        </span>
      }
    >
      <SalesTaxOrderForm
        hasOrders={orders.length > 0}
        onAddOrder={(order) => {
          setOrders((previous) => [...previous, order]);
        }}
        onClearOrders={() => {
          setOrders([]);
        }}
      />

      {summaries.length === 0 ? (
        <div className="empty-state-box">
          <strong>No store sales entries added yet</strong>
          <p className="muted">
            Add your rolling 12-month direct or marketplace sales by state above
            to calculate economic nexus thresholds locally via Rust.
          </p>
        </div>
      ) : (
        <>
          <div className="grid-4">
            <StatBox label="States Monitored" value={summaries.length} />
            <StatBox
              label="Nexus Triggered"
              value={triggeredCount}
              tone={triggeredCount > 0 ? "warn" : "ok"}
            />
            <StatBox
              label="Approaching (≥75%)"
              value={approachingCount}
              tone={approachingCount > 0 ? "warn" : "ok"}
            />
            <StatBox label="Auto-File Fees" value="$0" tone="ok" />
          </div>
          <div className="stack-sm">
            {summaries.map((summary) => (
              <article key={summary.state} className="preview-box">
                <div className="row-between">
                  <div className="source-meta">
                    <strong>{summary.state}</strong>
                    <span className={NEXUS_BADGE[summary.status]}>
                      {summary.status}
                    </span>
                    <span className="muted">{summary.thresholdNote}</span>
                  </div>
                  <a
                    className="source-link"
                    href={summary.dorPortalUrl}
                    target="_blank"
                    rel="noreferrer"
                  >
                    Free DOR Portal ↗
                  </a>
                </div>
                <ProgressMeter
                  label="Highest threshold utilization"
                  valueText={`${String(summary.maxThresholdPct)}%`}
                  percent={summary.maxThresholdPct}
                  tone={summary.status === "safe" ? "ok" : "warn"}
                  boxed={false}
                />
                <div className="grid-4">
                  <StatBox label="Gross Sales" value={summary.grossSales} />
                  <StatBox
                    label="Direct (You Remit)"
                    value={summary.directSales}
                  />
                  <StatBox
                    label="Marketplace (Facilitator)"
                    value={summary.marketplaceSales}
                  />
                  <StatBox
                    label="Direct Tax Collected"
                    value={summary.directTaxCollected}
                  />
                </div>
              </article>
            ))}
          </div>
        </>
      )}

      <StepNavFooter backLabel="Back: Guided Setup" onBack={onBack} />
    </SectionCard>
  );
}
