/** Workspace navigation, workflows, review flags, knowledge graph, and tax law summary types. */

import type { AuditTier } from "./profile";
import type { CitationRef } from "./verification";

export type AppTab =
  | "overview"
  | "workflows"
  | "books"
  | "forms"
  | "credits"
  | "vault"
  | "diff"
  | "knowledge"
  | "calculators"
  | "sales_tax"
  | "workspace"
  | "merchants"
  | "projections"
  | "verify"
  | "export"
  | "onboarding"
  | "storage"
  | "privacy";

export type DriftSeverity = "info" | "warning" | "critical";

export interface DriftFinding {
  readonly severity: DriftSeverity;
  readonly kind: string;
  readonly key: string;
  readonly priorValue: string | null;
  readonly currentValue: string | null;
  readonly deltaLabel: string | null;
  readonly message: string;
}

export type NexusStatus = "safe" | "approaching" | "triggered";

export interface StateNexusSummary {
  readonly state: string;
  readonly grossSales: string;
  readonly directSales: string;
  readonly marketplaceSales: string;
  readonly directTaxCollected: string;
  readonly orderCount: number;
  readonly maxThresholdPct: number;
  readonly status: NexusStatus;
  readonly thresholdNote: string;
  readonly dorPortalUrl: string;
}

export type ReturnStatus = "draft" | "reviewed" | "approved";

export type KnowledgeNodeKind =
  "merchant" | "policy" | "category" | "entity" | "year_rule";

export interface KnowledgeNode {
  readonly id: string;
  readonly kind: KnowledgeNodeKind;
  readonly title: string;
  readonly taxYear: number | null;
  readonly timeless: boolean;
  readonly category: string | null;
  readonly sourceRef: string | null;
  readonly relativePath: string;
  readonly summary: string;
}

export interface KnowledgeEdge {
  readonly fromId: string;
  readonly toId: string;
  readonly relation: string;
}

export interface KnowledgeWarning {
  readonly kind: "year_mismatch" | "dangling_link";
  readonly fromId: string;
  readonly targetId: string;
  readonly message: string;
}

export interface KnowledgeStats {
  readonly nodeCount: number;
  readonly edgeCount: number;
  readonly timelessCount: number;
  readonly warningCount: number;
  readonly estimatedTokensSaved: number;
}

export type ThemeMode = "light" | "dark" | "system";

export interface YearLawSummary {
  readonly year: number;
  readonly standardDeduction: {
    readonly single: number;
    readonly married_filing_jointly: number;
    readonly married_filing_separately: number;
    readonly head_of_household: number;
    readonly qualifying_surviving_spouse?: number | undefined;
  };
  readonly mileageLabel: string;
  readonly ssWageBase: number;
  readonly sourceLabel: string;
  readonly sourceUrl: string;
  readonly note: string;
  readonly isDraft: boolean;
}

export type CreditEligibility = "qualified" | "check" | "ineligible";

export interface CreditWriteOffItem {
  readonly id: string;
  readonly title: string;
  readonly formRef: string;
  readonly status: CreditEligibility;
  readonly summary: string;
  readonly citation: string;
  readonly url: string;
}

export type WorkflowCategory = "Returns" | "Entities" | "Notices" | "Planning";

export interface WorkflowStep {
  readonly title: string;
  readonly detail: string;
  readonly needsJudgment: boolean;
  readonly citations: readonly CitationRef[];
}

export interface WorkflowTemplate {
  readonly id: string;
  readonly title: string;
  readonly category: WorkflowCategory;
  readonly forms: string;
  readonly description: string;
  readonly deliverable: string;
  readonly steps: readonly WorkflowStep[];
}

export type FlagSeverity = "red" | "green" | "cleared";

export interface ReviewFlag {
  readonly id: string;
  severity: FlagSeverity;
  readonly formRef: string;
  readonly title: string;
  readonly summary: string;
  readonly impact: string;
  readonly citations: readonly CitationRef[];
}

export type StorageChoice = "local" | "synced_cloud";

export type AiProvider = "ollama" | "gemini" | "anthropic" | "openai" | "none";

export interface DemoMerchant {
  readonly id: number;
  readonly name: string;
  readonly transactions: number;
  readonly line: string;
  readonly amountCents: number;
  tier: AuditTier;
  readonly changed: boolean;
  readonly source: string;
  readonly note: string;
}
