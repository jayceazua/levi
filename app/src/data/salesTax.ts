import type {
  SalesOrderPayload,
  StateNexusRulePayload,
  StateNexusSummaryResponse,
} from "../lib/ipc";
import type { NexusStatus, StateNexusSummary } from "../types/levi";

/** Purely synthetic e-commerce sales-tax nexus dataset for preview mode only. */
export const DEMO_NEXUS_SUMMARIES: readonly StateNexusSummary[] = [
  {
    state: "CA",
    grossSales: "$85,400.00",
    directSales: "$60,400.00",
    marketplaceSales: "$25,000.00",
    directTaxCollected: "$4,983.00",
    orderCount: 412,
    maxThresholdPct: 85.4,
    status: "approaching",
    thresholdNote: "$500k CA sales threshold",
    dorPortalUrl: "https://www.cdtfa.ca.gov/",
  },
];

export const DEMO_SALES_ORDERS: readonly SalesOrderPayload[] = [
  {
    state: "CA",
    subtotal: "60400.00",
    tax_collected: "4983.00",
    channel: "direct",
  },
  {
    state: "WA",
    subtotal: "31200.00",
    tax_collected: "2808.00",
    channel: "direct",
  },
];

export const STANDARD_NEXUS_RULES: readonly StateNexusRulePayload[] = [
  {
    state: "CA",
    sales_threshold: "500000.00",
    txn_threshold: null,
    dor_portal_url: "https://www.cdtfa.ca.gov/",
  },
  {
    state: "WA",
    sales_threshold: "100000.00",
    txn_threshold: 200,
    dor_portal_url: "https://dor.wa.gov/",
  },
  {
    state: "TX",
    sales_threshold: "500000.00",
    txn_threshold: null,
    dor_portal_url: "https://comptroller.texas.gov/taxes/sales/",
  },
  {
    state: "NY",
    sales_threshold: "500000.00",
    txn_threshold: 100,
    dor_portal_url: "https://www.tax.ny.gov/",
  },
  {
    state: "FL",
    sales_threshold: "100000.00",
    txn_threshold: null,
    dor_portal_url:
      "https://floridarevenue.com/taxes/taxesfees/Pages/sales_tax.aspx",
  },
  {
    state: "IL",
    sales_threshold: "100000.00",
    txn_threshold: 200,
    dor_portal_url: "https://tax.illinois.gov/",
  },
];

export const DEMO_NEXUS_RULES = STANDARD_NEXUS_RULES;

function formatUsd(amount: number): string {
  return `$${amount.toLocaleString("en-US", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

function resolveNexusStatus(pct: number): NexusStatus {
  if (pct >= 100) {
    return "triggered";
  }
  return pct >= 75 ? "approaching" : "safe";
}

function summarizeStateOrders(
  state: string,
  stateOrders: readonly SalesOrderPayload[],
  rule: StateNexusRulePayload | undefined,
): StateNexusSummary {
  const salesThreshold = Number(rule?.sales_threshold ?? "100000");
  let directSales = 0;
  let marketplaceSales = 0;
  let directTax = 0;
  for (const order of stateOrders) {
    const subtotal = Number(order.subtotal) || 0;
    if (order.channel === "marketplace_facilitator") {
      marketplaceSales += subtotal;
    } else {
      directSales += subtotal;
      directTax += Number(order.tax_collected) || 0;
    }
  }
  const grossSales = directSales + marketplaceSales;
  const pct =
    salesThreshold > 0
      ? Math.min(999, Math.round((grossSales / salesThreshold) * 1000) / 10)
      : 0;
  return {
    state,
    grossSales: formatUsd(grossSales),
    directSales: formatUsd(directSales),
    marketplaceSales: formatUsd(marketplaceSales),
    directTaxCollected: formatUsd(directTax),
    orderCount: stateOrders.length,
    maxThresholdPct: pct,
    status: resolveNexusStatus(pct),
    thresholdNote: `${String(stateOrders.length)} orders reviewed locally · $${salesThreshold.toLocaleString("en-US")} threshold`,
    dorPortalUrl: rule?.dor_portal_url ?? "https://www.taxadmin.org/",
  };
}

/** Deterministic local fallback evaluator when running outside Tauri desktop. */
export function evaluateSalesTaxLocal(
  orders: readonly SalesOrderPayload[],
  rules: readonly StateNexusRulePayload[],
): readonly StateNexusSummary[] {
  const byState = new Map<string, SalesOrderPayload[]>();
  for (const order of orders) {
    const list = byState.get(order.state) ?? [];
    list.push(order);
    byState.set(order.state, list);
  }
  return Array.from(byState.entries()).map(([state, stateOrders]) =>
    summarizeStateOrders(
      state,
      stateOrders,
      rules.find((candidate) => candidate.state === state),
    ),
  );
}

export function mapSalesTaxSummaries(
  rows: readonly StateNexusSummaryResponse[],
): readonly StateNexusSummary[] {
  return rows.map((row) => ({
    state: row.state,
    grossSales: `$${row.gross_sales}`,
    directSales: `$${row.direct_sales}`,
    marketplaceSales: `$${row.marketplace_sales}`,
    directTaxCollected: `$${row.direct_tax_collected}`,
    orderCount: row.order_count,
    maxThresholdPct: Number(row.max_threshold_pct),
    status: row.status,
    thresholdNote: `${String(row.order_count)} orders reviewed locally`,
    dorPortalUrl: row.dor_portal_url,
  }));
}
