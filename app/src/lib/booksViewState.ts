import { getDemoBookRows } from "../data/books";
import { getYearVaultRecord } from "../data/yearVault";
import { getLocalSnapshot } from "./localSnapshot";
import { mapTransactionsToBookRows } from "./workspaceDataFlow";
import type { BookRow, IngestReport } from "../types/levi";

const LOCAL_SNAPSHOT = getLocalSnapshot();
const CLEAN_PATTERN = "Import bank CSV/OFX or Excel workbook";

export interface BooksViewState {
  readonly rows: readonly BookRow[];
  readonly badgeLabel: string;
  readonly cardTitle: string;
  readonly statementPattern: string;
}

function resolveSampleBooksState(taxYear: number): BooksViewState {
  const yearLabel = String(taxYear);
  const vault =
    LOCAL_SNAPSHOT?.yearVault.find((record) => record.year === taxYear) ??
    getYearVaultRecord(taxYear);
  const localYearRows = LOCAL_SNAPSHOT?.booksByYear[yearLabel];
  if (localYearRows !== undefined && localYearRows.length > 0) {
    const workspaceLabel = LOCAL_SNAPSHOT?.workspaceLabel ?? "Verified Audit";
    return {
      rows: localYearRows,
      badgeLabel: `${workspaceLabel} · ${String(localYearRows.length)} rows`,
      cardTitle: `${yearLabel} Books & Statements`,
      statementPattern: vault.statementPattern,
    };
  }
  return {
    rows: getDemoBookRows(taxYear),
    badgeLabel: "$0.00 delta · Local Snapshot",
    cardTitle: `${yearLabel} Books & Statements (Local Snapshot)`,
    statementPattern: vault.statementPattern,
  };
}

/** Resolves books rows, title, and badge cleanly without nested ternary expressions. */
export function resolveBooksViewState(
  taxYear: number,
  ingestReport: IngestReport | null,
  sampleMode: boolean,
): BooksViewState {
  const yearLabel = String(taxYear);
  if (ingestReport !== null && ingestReport.transactions.length > 0) {
    return {
      rows: mapTransactionsToBookRows(ingestReport.transactions, taxYear),
      badgeLabel: `Live Ingested · ${ingestReport.reconciliation.delta} delta`,
      cardTitle: `${yearLabel} Books & Statements (Live Ingested)`,
      statementPattern: `${String(ingestReport.transactions.length)} imported rows`,
    };
  }
  if (sampleMode) {
    return resolveSampleBooksState(taxYear);
  }
  return {
    rows: [],
    badgeLabel: "Clean Slate · 0 rows",
    cardTitle: `${yearLabel} Books & Statements`,
    statementPattern: CLEAN_PATTERN,
  };
}
