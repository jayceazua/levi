import {
  downloadBrowserFilingSummary,
  downloadBrowserLedgerCsv,
} from "./browserDownload";
import {
  exportAuditWorkbook,
  exportXfdfBinderPrefill,
  fillIrsPdfForm,
} from "./ipc";
import { type ExportBinderInput, buildForm1040Fields } from "./binderFields";
import type { ReturnStatus } from "../types/levi";
import { sumExactDecimalStrings } from "./workspaceDataFlow";

export async function runExportBinderAction(
  input: ExportBinderInput,
  status: ReturnStatus,
  canPersist: boolean,
  trimmedRoot: string,
): Promise<string> {
  if (!canPersist) {
    return downloadBrowserFilingSummary(input, status);
  }
  return exportXfdfBinderPrefill({
    root: trimmedRoot,
    taxYear: input.taxYear,
    outputFilename: `Form_1040_${String(input.taxYear)}_prefill.xfdf`,
    pdfHref: `f1040_${String(input.taxYear)}.pdf`,
    fields: buildForm1040Fields(input),
  });
}

export async function runFillPdfFormAction(
  input: ExportBinderInput,
  trimmedRoot: string,
  templatePath: string,
): Promise<string> {
  const summary = await fillIrsPdfForm({
    root: trimmedRoot,
    taxYear: input.taxYear,
    templatePath,
    outputFilename: `Form_1040_${String(input.taxYear)}_PREFILLED.pdf`,
    fields: buildForm1040Fields(input),
  });
  const unmatchedNote =
    summary.unmatched_fields.length > 0
      ? ` (${String(summary.unmatched_fields.length)} unmatched)`
      : "";
  return `${summary.output_path} — ${String(summary.fields_filled)} fields filled${unmatchedNote}`;
}

export async function runExportWorkbookAction(
  input: ExportBinderInput,
  canPersist: boolean,
  trimmedRoot: string,
): Promise<string> {
  if (
    input.ingestReport === null ||
    input.ingestReport.transactions.length === 0
  ) {
    throw new Error(
      "Import a bank statement in Account Ledger first to export a verified ledger.",
    );
  }
  if (!canPersist) {
    return downloadBrowserLedgerCsv(
      input.taxYear,
      input.ingestReport.transactions,
    );
  }
  const totalAmount = sumExactDecimalStrings(
    input.ingestReport.transactions.map((tx) => tx.amount),
  );
  return exportAuditWorkbook({
    root: trimmedRoot,
    taxYear: input.taxYear,
    report: input.ingestReport,
    categoryTotals: { net_statement_flow: totalAmount },
    sourceBasis: "verified_ledger",
  });
}
