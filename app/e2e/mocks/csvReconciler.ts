/** Pure exact-cent CSV statement parser and reconciliation engine for desktop E2E evals. */

export interface MockStatementFile {
  readonly source_file: string;
  readonly content: string;
}

export interface MockTransactionRow {
  readonly posted_date: string;
  readonly raw_description: string;
  readonly amount: string;
  readonly source_file: string;
  readonly source_page: number | null;
  readonly source_line: number | null;
  readonly mcc: string | null;
}

export interface MockIngestReport {
  readonly transactions: readonly MockTransactionRow[];
  readonly duplicates_removed: number;
  readonly reconciliation: {
    readonly beginning_balance: string;
    readonly total_inflows: string;
    readonly total_outflows: string;
    readonly expected_ending_balance: string;
    readonly statement_ending_balance: string;
    readonly delta: string;
  };
}

function formatCents(cents: number): string {
  return (cents / 100).toFixed(2);
}

/** Parses uploaded CSV files and computes exact integer-cent reconciliation totals. */
export function parseMockCsvStatements(
  beginningBalanceStr: string,
  endingBalanceStr: string,
  files: readonly MockStatementFile[],
): MockIngestReport {
  const transactions: MockTransactionRow[] = [];
  let inflowsCents = 0;
  let outflowsCents = 0;

  for (const file of files) {
    const lines = file.content
      .replaceAll("\r\n", "\n")
      .split("\n")
      .map((line) => line.trim())
      .filter((line) => line.length > 0);
    for (let lineIdx = 1; lineIdx < lines.length; lineIdx += 1) {
      const parts = (lines[lineIdx] ?? "")
        .split(",")
        .map((part) => part.trim());
      const amountCents = Math.round(Number(parts[2] ?? "0.00") * 100);
      if (amountCents >= 0) {
        inflowsCents += amountCents;
      } else {
        outflowsCents += Math.abs(amountCents);
      }
      transactions.push({
        posted_date: parts[0] ?? "2025-01-15",
        raw_description: parts[1] ?? "Bank Item",
        amount: formatCents(amountCents),
        source_file: file.source_file,
        source_page: null,
        source_line: lineIdx + 1,
        mcc: null,
      });
    }
  }

  const beginCents = Math.round(Number(beginningBalanceStr) * 100);
  const endCents = Math.round(Number(endingBalanceStr) * 100);
  const expectedEndCents = beginCents + inflowsCents - outflowsCents;
  const deltaCents = endCents - expectedEndCents;

  return {
    transactions,
    duplicates_removed: 0,
    reconciliation: {
      beginning_balance: formatCents(beginCents),
      total_inflows: formatCents(inflowsCents),
      total_outflows: formatCents(outflowsCents),
      expected_ending_balance: formatCents(expectedEndCents),
      statement_ending_balance: formatCents(endCents),
      delta: formatCents(deltaCents),
    },
  };
}
