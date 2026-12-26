import { PRIVACY_OPTIONS } from "../data/onboarding";
import {
  type NetworkAuditSummaryResponse,
  getNetworkAuditSummary,
} from "../lib/ipc";
import { getLocalSnapshot } from "../lib/localSnapshot";
import {
  CENTS_PER_DOLLAR,
  DEMO_BASE_REFUND_DOLLARS,
  DEMO_MARGINAL_TAX_RATE,
} from "../lib/workspaceShell";
import type {
  AppTab,
  DemoMerchant,
  IngestReport,
  PrivacyMode,
  ReviewFlag,
} from "../types/levi";
import { useTauriQuery } from "./useTauriQuery";

const LOCAL_SNAPSHOT = getLocalSnapshot();

function resolvePrivacyBadge(
  isNetworkLogLive: boolean,
  networkSummary: NetworkAuditSummaryResponse | null,
  privacyMode: PrivacyMode,
): string {
  if (isNetworkLogLive && networkSummary !== null) {
    if (networkSummary.total_bytes_sent === 0) {
      return "Stays on device";
    }
    return `${String(networkSummary.total_bytes_sent)} bytes sent`;
  }
  const matchedOption = PRIVACY_OPTIONS.find(
    (privacyOption) => privacyOption.id === privacyMode,
  );
  return matchedOption?.badge ?? "Offline";
}

export interface WorkspaceMetrics {
  readonly activePrivacyBadge: string;
  readonly redFlagCount: number;
  readonly conservativeCents: number;
  readonly conservativeCount: number;
  readonly demoRefundDollars: number;
  readonly showSummaryStrip: boolean;
}

/** Computes privacy badge, review counters, and summary KPIs cleanly without nested ternaries. */
export function useWorkspaceMetrics(
  workspaceRoot: string,
  privacyMode: PrivacyMode,
  activeTab: AppTab,
  sampleMode: boolean,
  merchants: readonly DemoMerchant[],
  reviewFlags: readonly ReviewFlag[],
  ingestReport: IngestReport | null,
): WorkspaceMetrics {
  const trimmedRoot = workspaceRoot.trim();
  const { data: networkSummary, isLive: isNetworkLogLive } = useTauriQuery({
    enabled: trimmedRoot.length > 0,
    fallback: null,
    dependencies: [trimmedRoot, privacyMode],
    query: () => getNetworkAuditSummary(trimmedRoot),
  });

  const activePrivacyBadge = resolvePrivacyBadge(
    isNetworkLogLive,
    networkSummary,
    privacyMode,
  );
  const redFlagCount = reviewFlags.filter(
    (flag) => flag.severity === "red",
  ).length;
  const conservativeItems = merchants.filter(
    (merchant) => merchant.tier === "tier_a_conservative",
  );
  const conservativeCents = conservativeItems.reduce(
    (runningTotal, merchant) => runningTotal + merchant.amountCents,
    0,
  );

  const baseRefundDollars =
    LOCAL_SNAPSHOT?.summaryStrip.baseRefundDollars ?? DEMO_BASE_REFUND_DOLLARS;
  const marginalTaxRate =
    LOCAL_SNAPSHOT?.summaryStrip.marginalTaxRate ?? DEMO_MARGINAL_TAX_RATE;
  const demoRefundDollars =
    LOCAL_SNAPSHOT !== null
      ? baseRefundDollars
      : baseRefundDollars +
        Math.round((conservativeCents / CENTS_PER_DOLLAR) * marginalTaxRate);

  const isMetricsTab =
    activeTab === "workspace" ||
    activeTab === "merchants" ||
    activeTab === "export";
  const hasAnyRows =
    sampleMode || merchants.length > 0 || ingestReport !== null;

  return {
    activePrivacyBadge,
    redFlagCount,
    conservativeCents,
    conservativeCount: conservativeItems.length,
    demoRefundDollars: sampleMode ? demoRefundDollars : 0,
    showSummaryStrip: isMetricsTab && hasAnyRows,
  };
}
