/** Audit sign-offs, carryforwards, PDF/XFDF/Excel exports, and transcript IPC wrappers. */

import { invoke } from "@tauri-apps/api/core";

import type { IngestReport } from "../../types/levi";

export interface AuditEventPayload {
  readonly timestamp: string;
  readonly tax_year: number;
  readonly actor: string;
  readonly role: "taxpayer_self" | "preparer" | "cpa_ea";
  readonly status: "draft" | "reviewed" | "approved";
  readonly input_sha256: string;
  readonly note: string | null;
}

export interface AuditSignOffStateResponse {
  readonly effective_status: "draft" | "reviewed" | "approved";
  readonly events: readonly AuditEventPayload[];
}

export interface CarryforwardLedgerPayload {
  readonly schema_version: number;
  readonly through_tax_year: number;
  readonly balances: Readonly<Record<string, string>>;
  readonly shareholder_basis: readonly unknown[];
  readonly fixed_assets: readonly unknown[];
}

export interface PdfInboxItemPayload {
  readonly filename: string;
  readonly extracted_text: string;
}

export interface InboxItemPlanResponse {
  readonly filename: string;
  readonly sha256: string;
  readonly kind: string;
  readonly target_subdir: string;
  readonly is_duplicate: boolean;
  readonly needs_manual_entry: boolean;
  readonly confidence: string;
}

export interface XfdfFieldPayload {
  readonly name: string;
  readonly value: string;
}

export interface PdfFillSummary {
  readonly output_path: string;
  readonly fields_filled: number;
  readonly unmatched_fields: readonly string[];
}

export interface IrsTranscriptSummaryResponse {
  readonly tax_year: number;
  readonly filing_status: string | null;
  readonly adjusted_gross_income: string | null;
  readonly taxable_income: string | null;
  readonly total_tax: string | null;
  readonly withholding_and_payments: string | null;
  readonly transaction_codes: readonly {
    readonly code: string;
    readonly description: string;
    readonly amount: string;
  }[];
}

export function loadAuditSignOffs(
  root: string,
  taxYear: number,
  currentInputSha256: string,
): Promise<AuditSignOffStateResponse> {
  return invoke<AuditSignOffStateResponse>("load_audit_sign_offs", {
    root,
    taxYear,
    currentInputSha256,
  });
}

export function recordAuditSignOff(
  root: string,
  event: AuditEventPayload,
): Promise<AuditSignOffStateResponse> {
  return invoke<AuditSignOffStateResponse>("record_audit_sign_off", {
    root,
    event,
  });
}

export function loadCarryforwardLedger(
  root: string,
): Promise<CarryforwardLedgerPayload> {
  return invoke<CarryforwardLedgerPayload>("load_carryforward_ledger", {
    root,
  });
}

export function saveCarryforwardLedger(
  root: string,
  ledger: CarryforwardLedgerPayload,
): Promise<string> {
  return invoke<string>("save_carryforward_ledger", { root, ledger });
}

export function loadClassifierPolicies(
  root: string,
): Promise<readonly string[]> {
  return invoke<readonly string[]>("load_classifier_policies", { root });
}

export function planPdfInbox(
  items: readonly PdfInboxItemPayload[],
  alreadySeenHashes: readonly string[],
): Promise<readonly InboxItemPlanResponse[]> {
  return invoke<readonly InboxItemPlanResponse[]>("plan_pdf_inbox", {
    items,
    alreadySeenHashes,
  });
}

export function exportXfdfBinderPrefill(params: {
  readonly root: string;
  readonly taxYear: number;
  readonly outputFilename: string;
  readonly pdfHref: string;
  readonly fields: readonly XfdfFieldPayload[];
}): Promise<string> {
  return invoke<string>("export_xfdf_binder_prefill", {
    root: params.root,
    taxYear: params.taxYear,
    outputFilename: params.outputFilename,
    pdfHref: params.pdfHref,
    fields: params.fields,
  });
}

export function fillIrsPdfForm(params: {
  readonly root: string;
  readonly taxYear: number;
  readonly templatePath: string;
  readonly outputFilename: string;
  readonly fields: readonly XfdfFieldPayload[];
}): Promise<PdfFillSummary> {
  return invoke<PdfFillSummary>("fill_irs_pdf_form", {
    root: params.root,
    taxYear: params.taxYear,
    templatePath: params.templatePath,
    outputFilename: params.outputFilename,
    fields: params.fields,
  });
}

export function scanAndRouteWorkspaceInbox(
  root: string,
  taxYear: number,
): Promise<readonly InboxItemPlanResponse[]> {
  return invoke<readonly InboxItemPlanResponse[]>(
    "scan_and_route_workspace_inbox",
    { root, taxYear },
  );
}

export function parseIrsTranscript(
  rawText: string,
): Promise<IrsTranscriptSummaryResponse> {
  return invoke<IrsTranscriptSummaryResponse>("parse_irs_transcript", {
    rawText,
  });
}

export function exportAuditWorkbook(params: {
  readonly root: string;
  readonly taxYear: number;
  readonly report: IngestReport;
  readonly categoryTotals: Readonly<Record<string, string>>;
  readonly sourceBasis: string;
}): Promise<string> {
  return invoke<string>("export_audit_workbook", {
    root: params.root,
    taxYear: params.taxYear,
    report: params.report,
    categoryTotals: params.categoryTotals,
    sourceBasis: params.sourceBasis,
  });
}
