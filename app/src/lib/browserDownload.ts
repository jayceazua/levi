import type { ExportBinderInput } from "./binderFields";
import type { Transaction } from "../types/levi";

/** Triggers a local browser file download (zero network upload) for workspace exports. */
export function triggerBrowserDownload(
  filename: string,
  content: string,
  mimeType: string,
): void {
  if (typeof document === "undefined" || typeof URL === "undefined") {
    return;
  }
  const blob = new Blob([content], { type: mimeType });
  const objectUrl = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = objectUrl;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(objectUrl);
}

function formatBinderAddressLine(input: ExportBinderInput): string {
  const streetPart = `${input.street} ${input.aptUnit}`.trim();
  const cityState = [input.city.trim(), input.mailingState.trim()]
    .filter((part) => part.length > 0)
    .join(", ");
  return [streetPart, cityState, input.postalCode.trim()]
    .filter((part) => part.length > 0)
    .join(" ");
}

/** Downloads a plain-text filing summary strictly from real workspace fields (zero dummy data). */
export function downloadBrowserFilingSummary(
  input: ExportBinderInput,
  status: string,
): string {
  const filename = `Levi_TY${String(input.taxYear)}_Filing_Packet_Summary.txt`;
  const addressLine = formatBinderAddressLine(input);
  const txCount = input.ingestReport?.transactions.length ?? 0;
  const varianceLabel =
    input.ingestReport !== null
      ? `${input.ingestReport.reconciliation.delta} variance`
      : "no statement imported";
  const content = [
    `Levi Federal Tax Filing Summary (Tax Year ${String(input.taxYear)})`,
    `Status: ${status.toUpperCase()}`,
    `Address: ${addressLine.length > 0 ? addressLine : "Not entered yet"}`,
    `Imported Transactions: ${String(txCount)} (${varianceLabel})`,
    `Generated 100% locally in your browser — 0 bytes uploaded.`,
  ].join("\n");
  triggerBrowserDownload(filename, content, "text/plain;charset=utf-8");
  return `Downloaded ${filename} locally (0 bytes uploaded).`;
}

function escapeCsvCell(value: string): string {
  const needsQuotes =
    value.includes(",") || value.includes('"') || value.includes("\n");
  if (!needsQuotes) {
    return value;
  }
  return `"${value.replaceAll('"', '""')}"`;
}

/** Downloads a verified CSV ledger strictly from imported transactions (zero dummy rows). */
export function downloadBrowserLedgerCsv(
  taxYear: number,
  transactions: readonly Transaction[],
): string {
  const filename = `Levi_TY${String(taxYear)}_Verified_Ledger.csv`;
  const header = "date,description,amount,source_file,source_line";
  const rows = transactions.map((tx) =>
    [
      escapeCsvCell(tx.posted_date),
      escapeCsvCell(tx.raw_description),
      escapeCsvCell(tx.amount),
      escapeCsvCell(tx.source_file),
      String(tx.source_line ?? ""),
    ].join(","),
  );
  triggerBrowserDownload(
    filename,
    [header, ...rows].join("\n"),
    "text/csv;charset=utf-8",
  );
  return `Downloaded ${filename} (${String(transactions.length)} verified rows, 0 bytes uploaded).`;
}
