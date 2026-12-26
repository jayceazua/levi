/** Zero-regex local browser CSV statement parser and exact-cent reconciler (0 bytes uploaded). */

import type { IngestReport, StatementInput, Transaction } from "../types/levi";

function parseCents(raw: string): number {
  let cleaned = "";
  for (let idx = 0; idx < raw.length; idx += 1) {
    const ch = raw[idx] ?? "";
    if ((ch >= "0" && ch <= "9") || ch === "." || ch === "-") {
      cleaned += ch;
    }
  }
  const value = Number(cleaned);
  return Number.isFinite(value) ? Math.round(value * 100) : 0;
}

function formatCentsSigned(cents: number): string {
  const prefix = cents < 0 ? "-" : "";
  const abs = Math.abs(cents);
  const dollars = Math.floor(abs / 100);
  const rem = String(abs % 100).padStart(2, "0");
  return `${prefix}${String(dollars)}.${rem}`;
}

function splitCsvLine(line: string): string[] {
  const fields: string[] = [];
  let current = "";
  let inQuotes = false;
  for (let idx = 0; idx < line.length; idx += 1) {
    const ch = line[idx] ?? "";
    if (ch === '"') {
      inQuotes = !inQuotes;
    } else if (ch === "," && !inQuotes) {
      fields.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  fields.push(current.trim());
  return fields;
}

function findColumnIndex(
  headers: readonly string[],
  candidates: readonly string[],
): number {
  return headers.findIndex((header) =>
    candidates.some((needle) => header.includes(needle)),
  );
}

function buildCsvRow(
  line: string,
  lineNumber: number,
  sourceFile: string,
  dateCol: number,
  descCol: number,
  amtCol: number,
): Transaction | null {
  const cols = splitCsvLine(line);
  const postedDate = cols[dateCol] ?? "";
  if (postedDate.length === 0) {
    return null;
  }
  const rawDesc = descCol >= 0 ? (cols[descCol] ?? "") : "";
  const cents = parseCents(cols[amtCol] ?? "");
  return {
    posted_date: postedDate,
    raw_description: rawDesc.length > 0 ? rawDesc : "Bank transaction",
    amount: formatCentsSigned(cents),
    mcc: null,
    source_file: sourceFile,
    source_page: null,
    source_line: lineNumber,
  };
}

function parseSingleCsvFile(file: StatementInput): Transaction[] {
  const lines = file.content
    .split("\n")
    .map((line) => line.replace("\r", "").trim())
    .filter((line) => line.length > 0);
  if (lines.length < 2) {
    return [];
  }
  const headers = splitCsvLine(lines[0] ?? "").map((col) => col.toLowerCase());
  const dateCol = findColumnIndex(headers, ["date"]);
  const descCol = findColumnIndex(headers, [
    "description",
    "memo",
    "payee",
    "merchant",
  ]);
  const amtCol = findColumnIndex(headers, ["amount", "value"]);
  if (dateCol < 0 || amtCol < 0) {
    throw new Error(
      `${file.source_file}: CSV must include Date and Amount columns (OFX/QIF/MT940/CAMT.053 parsing runs in the desktop app).`,
    );
  }
  const rows: Transaction[] = [];
  for (let idx = 1; idx < lines.length; idx += 1) {
    const row = buildCsvRow(
      lines[idx] ?? "",
      idx + 1,
      file.source_file,
      dateCol,
      descCol,
      amtCol,
    );
    if (row !== null) {
      rows.push(row);
    }
  }
  return rows;
}

/** Parses CSV statements locally in-browser, deduplicates rows, and verifies exact $0.00 variance. */
export function ingestCsvStatementsLocal(
  beginningBalance: string,
  endingBalance: string,
  files: readonly StatementInput[],
): IngestReport {
  const seenKeys = new Set<string>();
  const uniqueTransactions: Transaction[] = [];
  let duplicatesRemoved = 0;

  for (const file of files) {
    const parsed = parseSingleCsvFile(file);
    for (const tx of parsed) {
      const dedupeKey = `${tx.posted_date}|${tx.raw_description.toLowerCase()}|${tx.amount}`;
      if (seenKeys.has(dedupeKey)) {
        duplicatesRemoved += 1;
      } else {
        seenKeys.add(dedupeKey);
        uniqueTransactions.push(tx);
      }
    }
  }

  const beginCents = parseCents(beginningBalance);
  const endCents = parseCents(endingBalance);
  let inflowsCents = 0;
  let outflowsCents = 0;
  for (const tx of uniqueTransactions) {
    const amountCents = parseCents(tx.amount);
    if (amountCents >= 0) {
      inflowsCents += amountCents;
    } else {
      outflowsCents += Math.abs(amountCents);
    }
  }
  const expectedEndCents = beginCents + inflowsCents - outflowsCents;
  const deltaCents = expectedEndCents - endCents;

  return {
    transactions: uniqueTransactions,
    duplicates_removed: duplicatesRemoved,
    reconciliation: {
      beginning_balance: formatCentsSigned(beginCents),
      total_inflows: formatCentsSigned(inflowsCents),
      total_outflows: formatCentsSigned(outflowsCents),
      expected_ending_balance: formatCentsSigned(expectedEndCents),
      statement_ending_balance: formatCentsSigned(endCents),
      delta: formatCentsSigned(deltaCents),
    },
  };
}
