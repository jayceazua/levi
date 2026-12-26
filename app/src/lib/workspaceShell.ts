import type { AppTab, LifestyleItem } from "../types/levi";

export const DEFAULT_TAX_YEAR = 2024;
export const DEMO_BASE_REFUND_DOLLARS = 4820;
export const DEMO_MARGINAL_TAX_RATE = 0.22;
export const CENTS_PER_DOLLAR = 100;
export const DEFAULT_DEMO_STREET = "742 Evergreen Terrace";

export const INITIAL_LIFESTYLE_ITEMS: readonly LifestyleItem[] = [
  "w2",
  "schedule_c",
  "entity_corp_partnership",
  "stocks_rsus",
];

export const PAGE_TITLES: Record<AppTab, string> = {
  overview: "Overview",
  workflows: "Cited Research",
  books: "Books",
  forms: "Tax Forms",
  credits: "Credits & Tax Laws",
  vault: "Year Vault",
  diff: "Prior-Year Check",
  knowledge: "Tax RSI Intel",
  calculators: "Calculators",
  sales_tax: "Sales Tax",
  workspace: "Account Ledger",
  merchants: "Review Flags",
  projections: "Tax Projections",
  verify: "Accuracy Check",
  export: "Check & Export",
  onboarding: "Guided Setup",
  storage: "Workspace Folder",
  privacy: "Privacy & AI",
};

export interface HubSubtab {
  readonly id: AppTab;
  readonly label: string;
}

export const HUB_SUBTABS: readonly {
  readonly members: readonly AppTab[];
  readonly items: readonly HubSubtab[];
}[] = [
  {
    members: ["books", "workspace"],
    items: [
      { id: "books", label: "Transactions" },
      { id: "workspace", label: "Account Ledger" },
    ],
  },
  {
    members: ["forms", "projections", "calculators"],
    items: [
      { id: "forms", label: "IRS Forms" },
      { id: "projections", label: "Projections" },
      { id: "calculators", label: "Calculators" },
    ],
  },
  {
    members: [
      "merchants",
      "diff",
      "credits",
      "verify",
      "knowledge",
      "workflows",
    ],
    items: [
      { id: "merchants", label: "Review Flags" },
      { id: "diff", label: "Prior-Year Check" },
      { id: "credits", label: "Credits & Laws" },
      { id: "verify", label: "Accuracy Check" },
      { id: "knowledge", label: "Tax RSI Intel" },
      { id: "workflows", label: "Cited Research" },
    ],
  },
  {
    members: ["storage", "privacy"],
    items: [
      { id: "storage", label: "Folder" },
      { id: "privacy", label: "Privacy, AI & MCP" },
    ],
  },
];

const DEEP_LINKABLE_TABS: ReadonlySet<string> = new Set<AppTab>([
  "overview",
  "workflows",
  "books",
  "forms",
  "credits",
  "vault",
  "diff",
  "knowledge",
  "calculators",
  "sales_tax",
  "workspace",
  "merchants",
  "projections",
  "verify",
  "export",
  "onboarding",
  "storage",
  "privacy",
]);

function isDeepLinkableTab(slug: string): slug is AppTab {
  return DEEP_LINKABLE_TABS.has(slug);
}

function stripHashPrefix(hash: string): string {
  let rest = hash.trim();
  if (rest.startsWith("#")) {
    rest = rest.slice(1);
  }
  if (rest.startsWith("/")) {
    rest = rest.slice(1);
  }
  return rest.trim();
}

/** Reads an optional `#/<tab>` URL hash so deep links open directly to that workspace view. */
export function readInitialTab(defaultTab: AppTab = "overview"): AppTab {
  if (typeof window === "undefined") {
    return defaultTab;
  }
  const hashSlug = stripHashPrefix(window.location.hash);
  return isDeepLinkableTab(hashSlug) ? hashSlug : defaultTab;
}

/** Determines whether initial render should display the public landing page instead of the workspace. */
export function shouldStartOnLanding(inTauriRuntime: boolean): boolean {
  if (inTauriRuntime || typeof window === "undefined") {
    return false;
  }
  const hashSlug = stripHashPrefix(window.location.hash);
  return !isDeepLinkableTab(hashSlug);
}

/** Returns true when a URL hash explicitly targets a workspace tab (e.g. `#/books`). */
export function isWorkspaceRouteHash(hash: string): boolean {
  const hashSlug = stripHashPrefix(hash);
  return isDeepLinkableTab(hashSlug);
}

export interface SummaryStripCopy {
  readonly reconciliationLabel: string | undefined;
  readonly reconciliationValue: string | undefined;
  readonly reconciliationDetail: string | undefined;
  readonly reconciliationTone?: "ok" | "warn" | undefined;
  readonly scheduleCLabel: string | undefined;
  readonly refundLabel: string | undefined;
  readonly refundDetail: string | undefined;
}

function resolveLiveSummaryStrip(
  reconciliationDelta: string | null,
  transactionCount: number,
): SummaryStripCopy {
  if (reconciliationDelta === null) {
    return {
      reconciliationLabel: "Reconciliation",
      reconciliationValue: "$0.00 variance",
      reconciliationDetail: "Exact zero-cent tolerance",
      reconciliationTone: "ok",
      scheduleCLabel: undefined,
      refundLabel: undefined,
      refundDetail: undefined,
    };
  }
  const deltaNum = Math.abs(Number(reconciliationDelta));
  const isOutOfBalance = !Number.isFinite(deltaNum) || deltaNum > 0;
  const rowWord = transactionCount === 1 ? "row" : "rows";
  return {
    reconciliationLabel: "Reconciliation",
    reconciliationValue: `${reconciliationDelta} variance`,
    reconciliationDetail: `${String(transactionCount)} live ${rowWord} ingested`,
    reconciliationTone: isOutOfBalance ? "warn" : "ok",
    scheduleCLabel: undefined,
    refundLabel: undefined,
    refundDetail: undefined,
  };
}

/** Resolves summary strip copy from local snapshot or live statement reconciliation report. */
export function resolveSummaryStripCopy(
  sampleMode: boolean,
  snapshotStrip: SummaryStripCopy | undefined,
  reconciliationDelta: string | null,
  transactionCount: number,
): SummaryStripCopy {
  if (!sampleMode) {
    return resolveLiveSummaryStrip(reconciliationDelta, transactionCount);
  }
  return {
    reconciliationLabel: snapshotStrip?.reconciliationLabel,
    reconciliationValue: snapshotStrip?.reconciliationValue,
    reconciliationDetail: snapshotStrip?.reconciliationDetail,
    reconciliationTone: "ok",
    scheduleCLabel: snapshotStrip?.scheduleCLabel,
    refundLabel: snapshotStrip?.refundLabel,
    refundDetail: snapshotStrip?.refundDetail,
  };
}
