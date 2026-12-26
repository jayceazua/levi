/** Pure zero-regex helpers deriving live Review Flags and grouped merchants from real books & first-pass docs. */

import type { FirstPassSummary } from "../types/firstPass";
import type {
  AuditTier,
  DemoMerchant,
  IngestReport,
  ReviewFlag,
} from "../types/levi";

const MIXED_RETAIL_TOKENS: readonly string[] = [
  "amazon",
  "amzn",
  "target",
  "walmart",
  "costco",
  "venmo",
  "zelle",
  "paypal",
  "cash app",
  "apple.com/bill",
];

function normalizeMerchantName(raw: string): string {
  const tokens = raw
    .trim()
    .split(" ")
    .filter((token) => token.length > 0);
  const cleaned: string[] = [];
  for (const token of tokens) {
    if (token.startsWith("#") || token.startsWith("*")) {
      continue;
    }
    const allDigits =
      token.length >= 4 &&
      Array.from(token).every((ch) => ch >= "0" && ch <= "9");
    if (allDigits) {
      continue;
    }
    cleaned.push(token);
    if (cleaned.length >= 4) {
      break;
    }
  }
  return cleaned.length > 0 ? cleaned.join(" ") : raw.trim() || "Unknown";
}

function isMixedRetailer(name: string): boolean {
  const lower = name.toLowerCase();
  return MIXED_RETAIL_TOKENS.some((token) => lower.includes(token));
}

function formatDollarsFromCents(cents: number): string {
  return `$${(Math.abs(cents) / 100).toLocaleString("en-US", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

/** Groups imported ledger transactions into audit-tiered merchants cleanly without regex. */
export function deriveLiveMerchants(
  ingestReport: IngestReport | null,
): readonly DemoMerchant[] {
  if (ingestReport === null || ingestReport.transactions.length === 0) {
    return [];
  }
  const grouped = new Map<
    string,
    { count: number; cents: number; source: string }
  >();
  for (const tx of ingestReport.transactions) {
    const amount = Number(tx.amount);
    if (!Number.isFinite(amount) || amount >= 0) {
      continue;
    }
    const key = normalizeMerchantName(tx.raw_description);
    const existing = grouped.get(key) ?? {
      count: 0,
      cents: 0,
      source: tx.source_file,
    };
    existing.count += 1;
    existing.cents += Math.round(Math.abs(amount) * 100);
    grouped.set(key, existing);
  }
  return Array.from(grouped.entries())
    .sort((left, right) => right[1].cents - left[1].cents)
    .map(([name, entry], index): DemoMerchant => {
      const mixed = isMixedRetailer(name);
      const tier: AuditTier = mixed ? "needs_receipt" : "tier_a_conservative";
      return {
        id: index + 1,
        name,
        transactions: entry.count,
        line: mixed
          ? "Needs Receipt · Mixed Vendor"
          : "Sch C · Operating Expense",
        amountCents: entry.cents,
        tier,
        changed: false,
        source: entry.source,
        note: mixed
          ? "Mixed retailer or P2P transfer — keep itemized business receipt before deducting."
          : "Imported directly from your local ledger.",
      };
    });
}

/** Builds live Review Flags from reconciliation breaks, mixed/large expenses, and first-pass Attention items. */
export function deriveLiveReviewFlags(
  ingestReport: IngestReport | null,
  firstPass: FirstPassSummary | null,
  merchants: readonly DemoMerchant[],
): readonly ReviewFlag[] {
  const flags: ReviewFlag[] = [];
  if (ingestReport !== null) {
    const delta = Number(ingestReport.reconciliation.delta);
    if (Number.isFinite(delta) && Math.abs(delta) > 0) {
      flags.push({
        id: "live-reconcile-delta",
        severity: "red",
        formRef: "Books · Trial Balance",
        title: `Statement reconciliation off by $${Math.abs(delta).toFixed(2)}`,
        summary:
          "Beginning balance plus imported transactions does not match the statement ending balance. Check for missing pages or duplicate imports.",
        impact: `$${Math.abs(delta).toFixed(2)} unexplained delta`,
        citations: [],
      });
    }
  }
  for (const call of firstPass?.judgment_calls ?? []) {
    flags.push({
      id: `live-call-${call.id}`,
      severity: "red",
      formRef: call.attached_line_id.toUpperCase(),
      title: call.title,
      summary: call.reason,
      impact: "Decision required",
      citations: [],
    });
  }
  for (const merchant of merchants) {
    if (merchant.tier === "needs_receipt" || merchant.amountCents >= 250_000) {
      flags.push({
        id: `live-merchant-${String(merchant.id)}`,
        severity: merchant.tier === "needs_receipt" ? "red" : "green",
        formRef: merchant.line,
        title:
          merchant.tier === "needs_receipt"
            ? `Verify itemized receipts for ${merchant.name}`
            : `Large expense check: ${merchant.name}`,
        summary: `${String(merchant.transactions)} imported transactions totaling ${formatDollarsFromCents(merchant.amountCents)} from ${merchant.source}.`,
        impact: formatDollarsFromCents(merchant.amountCents),
        citations: [],
      });
    }
  }
  return flags;
}
