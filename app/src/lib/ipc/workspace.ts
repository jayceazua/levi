/** Core workspace, ingestion, double-entry ledger, verification, and year-diff IPC wrappers. */

import { invoke } from "@tauri-apps/api/core";

import type {
  ChainOfEvidence,
  IngestReport,
  JournalEntryInput,
  LedgerAccountDef,
  LedgerReport,
  PeerReviewCritique,
  StatementInput,
  UserProfile,
  VerificationReport,
  WorkspaceInitResponse,
} from "../../types/levi";

export interface DiffThresholdsInput {
  readonly min_dollar_delta: string;
  readonly min_pct_delta: string;
}

export interface YearSnapshotPayload {
  readonly tax_year: number;
  readonly routing_last4?: string | null;
  readonly account_last4?: string | null;
  readonly income_forms: readonly string[];
  readonly category_totals: Readonly<Record<string, string>>;
  readonly merchant_totals: Readonly<Record<string, string>>;
  readonly schedule_l_ending?: string | null;
  readonly schedule_l_beginning?: string | null;
  readonly carryforwards_in: Readonly<Record<string, string>>;
  readonly carryforwards_out: Readonly<Record<string, string>>;
}

export interface DriftFindingResponse {
  readonly severity: "info" | "warning" | "critical";
  readonly kind: string;
  readonly key: string;
  readonly prior_value: string | null;
  readonly current_value: string | null;
  readonly delta: string | null;
  readonly pct_delta: string | null;
  readonly message: string;
}

export interface YearDiffReportResponse {
  readonly prior_year: number;
  readonly current_year: number;
  readonly findings: readonly DriftFindingResponse[];
  readonly critical_count: number;
  readonly warning_count: number;
  readonly info_count: number;
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function initWorkspace(
  root: string,
  taxYear: number,
  userProfile: UserProfile,
): Promise<WorkspaceInitResponse> {
  return invoke<WorkspaceInitResponse>("init_workspace", {
    root,
    taxYear,
    userProfile,
  });
}

export function loadWorkspaceProfile(root: string): Promise<UserProfile> {
  return invoke<UserProfile>("load_workspace_profile", { root });
}

export function ingestStatements(
  beginningBalance: string,
  statementEndingBalance: string,
  files: StatementInput[],
): Promise<IngestReport> {
  return invoke<IngestReport>("ingest_statements", {
    beginningBalance,
    statementEndingBalance,
    files,
  });
}

export function computeLedgerReport(
  startDate: string,
  asOfDate: string,
  accounts: LedgerAccountDef[],
  entries: JournalEntryInput[],
): Promise<LedgerReport> {
  return invoke<LedgerReport>("compute_ledger_report", {
    startDate,
    asOfDate,
    accounts,
    entries,
  });
}

export function evaluateEvidencePacket(
  packet: ChainOfEvidence,
  forFiling: boolean,
  critique: PeerReviewCritique | null,
): Promise<VerificationReport> {
  return invoke<VerificationReport>("evaluate_evidence_packet", {
    packet,
    forFiling,
    thresholds: null,
    critique,
  });
}

export function diffTaxYears(
  prior: YearSnapshotPayload,
  current: YearSnapshotPayload,
  thresholds: DiffThresholdsInput | null,
): Promise<YearDiffReportResponse> {
  return invoke<YearDiffReportResponse>("diff_tax_years", {
    prior,
    current,
    thresholds,
  });
}

export function computeSha256Hex(text: string): Promise<string> {
  return invoke<string>("compute_sha256_hex", { text });
}
