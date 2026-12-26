/** Bookkeeping, statement ingestion, double-entry ledger, and multi-year vault types. */

import type { AuditTier } from "./profile";

export type CoverageStatus = "complete" | "partial" | "missing" | "misplaced";

export type BackfillDocumentKind =
  | "w2"
  | "form1099_nec"
  | "form1099_broker"
  | "schedule_k1"
  | "form1098"
  | "bank_statement"
  | "receipt"
  | "prior_year_or_transcript"
  | "filed_return"
  | "bookkeeping_workbook"
  | "unknown";

export interface BackfillPlanItem {
  readonly source_path: string;
  readonly filename: string;
  readonly sha256: string;
  readonly kind: BackfillDocumentKind;
  readonly target_subdir: string;
  readonly detected_tax_year: number | null;
  readonly is_duplicate: boolean;
  readonly needs_manual_entry: boolean;
}

export interface ConfirmedBackfillItem {
  readonly source_path: string;
  readonly tax_year: number;
  readonly kind: BackfillDocumentKind;
}

export interface BackfillCommitSummary {
  readonly files_copied: number;
  readonly duplicates_skipped: number;
  readonly transcripts_parsed: number;
  readonly years_touched: readonly number[];
}

export interface LiveYearVaultRecord {
  readonly year: number;
  readonly file_count: number;
  readonly statement_pattern: string;
  readonly statements_status: CoverageStatus;
  readonly books_status: CoverageStatus;
  readonly forms_status: CoverageStatus;
  readonly return_status: CoverageStatus;
  readonly transcript_status: CoverageStatus;
  readonly authority_docs: string;
  readonly hygiene_flags: readonly string[];
}

export interface YearVaultRecord {
  readonly year: number;
  readonly statementPattern: string;
  readonly statementsStatus: CoverageStatus;
  readonly booksStatus: CoverageStatus;
  readonly formsStatus: CoverageStatus;
  readonly returnStatus: CoverageStatus;
  readonly transcriptStatus: CoverageStatus;
  readonly authorityDocs: string;
  readonly hygieneFlags: readonly string[];
}

export interface Transaction {
  posted_date: string;
  raw_description: string;
  /** Exact decimal string (never JS floating point). */
  amount: string;
  source_file: string;
  source_page: number | null;
  source_line: number | null;
  mcc: string | null;
}

export interface ReconciliationResult {
  beginning_balance: string;
  total_inflows: string;
  total_outflows: string;
  expected_ending_balance: string;
  statement_ending_balance: string;
  delta: string;
}

export interface MerchantLookupPayload {
  merchant: string;
  mcc: string | null;
}

export interface AggregatesPayload {
  tax_year: number;
  category_totals: Record<string, string>;
}

export interface StatementInput {
  source_file: string;
  content: string;
}

export interface IngestReport {
  transactions: Transaction[];
  duplicates_removed: number;
  reconciliation: ReconciliationResult;
}

export interface WorkspaceInitResponse {
  profile_path: string;
  classifier_memory_path: string;
  knowledge_dir: string;
  active_forms: string[];
  scope_warnings: string[];
}

export type AccountKind =
  "asset" | "liability" | "equity" | "income" | "expense";

export interface LedgerAccountDef {
  id: string;
  name: string;
  kind: AccountKind;
}

export interface JournalLineInput {
  account_id: string;
  debit: string | null;
  credit: string | null;
  memo: string | null;
}

export interface JournalEntryInput {
  id: string;
  date: string;
  description: string;
  lines: JournalLineInput[];
}

export interface TrialBalanceLine {
  account_id: string;
  account_name: string;
  kind: AccountKind;
  debit: string;
  credit: string;
}

export interface ScheduleLSummary {
  as_of_date: string;
  total_assets: string;
  total_liabilities: string;
  total_equity: string;
  net_income: string;
  is_balanced: boolean;
}

export interface IncomeStatementSummary {
  start_date: string;
  end_date: string;
  total_revenue: string;
  total_expenses: string;
  net_income: string;
}

export interface LedgerReport {
  as_of_date: string;
  trial_balance: TrialBalanceLine[];
  total_debits: string;
  total_credits: string;
  trial_balanced: boolean;
  schedule_l: ScheduleLSummary;
  income_statement: IncomeStatementSummary;
}

export type OwnerRole = "primary" | "spouse";

export type BookVerification = "verified" | "needs_proof" | "personal";

export interface BookRow {
  readonly id: string;
  readonly taxYear: number;
  readonly date: string;
  readonly owner: OwnerRole;
  readonly merchant: string;
  readonly category: string;
  readonly tier: AuditTier;
  readonly amountCents: number;
  readonly sourcePdf: string;
  readonly sourcePage: number;
  readonly verification: BookVerification;
}
