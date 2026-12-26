import type {
  BookRow,
  DemoMerchant,
  DriftFinding,
  KnowledgeEdge,
  KnowledgeNode,
  ReviewFlag,
  YearVaultRecord,
} from "../types/levi";

export interface LocalSummaryStripConfig {
  readonly reconciliationLabel: string;
  readonly reconciliationValue: string;
  readonly reconciliationDetail: string;
  readonly scheduleCLabel: string;
  readonly refundLabel: string;
  readonly refundDetail: string;
  readonly baseRefundDollars: number;
  readonly marginalTaxRate: number;
}

export interface LocalWorkspaceSnapshot {
  readonly workspaceLabel: string;
  readonly defaultTaxYear: number;
  readonly hasDependents: boolean;
  readonly street: string;
  readonly aptUnit: string;
  readonly booksByYear: Readonly<Record<string, readonly BookRow[]>>;
  readonly yearVault: readonly YearVaultRecord[];
  readonly knowledgeNodes: readonly KnowledgeNode[];
  readonly knowledgeEdges: readonly KnowledgeEdge[];
  readonly yearDiffByPair: Readonly<Record<string, readonly DriftFinding[]>>;
  readonly merchants: readonly DemoMerchant[];
  readonly reviewFlags: readonly ReviewFlag[];
  readonly carryforwards: Readonly<Record<string, string>>;
  readonly summaryStrip: LocalSummaryStripConfig;
  readonly creditsDescription: string;
  readonly vaultDescription: string;
  readonly reconcileNote: string;
  readonly binderFeedDetail: string;
  readonly binderFeedBadge: string;
}

const LOCAL_SNAPSHOT_MODULES = import.meta.glob("../data/localSnapshot.json", {
  eager: true,
  import: "default",
});

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

const REQUIRED_STRING_KEYS = ["workspaceLabel", "street", "aptUnit"] as const;
const REQUIRED_RECORD_KEYS = [
  "booksByYear",
  "yearDiffByPair",
  "carryforwards",
  "summaryStrip",
] as const;
const REQUIRED_ARRAY_KEYS = [
  "yearVault",
  "knowledgeNodes",
  "knowledgeEdges",
  "merchants",
  "reviewFlags",
] as const;

function isLocalWorkspaceSnapshot(
  value: unknown,
): value is LocalWorkspaceSnapshot {
  if (!isRecord(value) || typeof value["defaultTaxYear"] !== "number") {
    return false;
  }
  const hasStrings = REQUIRED_STRING_KEYS.every(
    (key) => typeof value[key] === "string",
  );
  const hasRecords = REQUIRED_RECORD_KEYS.every((key) => isRecord(value[key]));
  const hasArrays = REQUIRED_ARRAY_KEYS.every((key) =>
    Array.isArray(value[key]),
  );
  return hasStrings && hasRecords && hasArrays;
}

/** Loads the optional gitignored `localSnapshot.json` bundled locally at build time (`connect-src 'none'` safe). */
export function getLocalSnapshot(): LocalWorkspaceSnapshot | null {
  const entries = Object.values(LOCAL_SNAPSHOT_MODULES);
  const candidate = entries[0];
  return isLocalWorkspaceSnapshot(candidate) ? candidate : null;
}
