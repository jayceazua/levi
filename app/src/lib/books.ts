import type { BookRow, OwnerRole } from "../types/levi";

export type OwnerFilter = "combined" | OwnerRole;
export type BookFilter = "all" | "tier_a" | "personal" | "needs_proof";

function matchesBookFilter(row: BookRow, filter: BookFilter): boolean {
  if (filter === "all") {
    return true;
  }
  if (filter === "tier_a") {
    return row.tier === "tier_a_conservative";
  }
  return row.verification === filter;
}

function matchesBookQuery(row: BookRow, normalizedQuery: string): boolean {
  if (normalizedQuery.length === 0) {
    return true;
  }
  return (
    row.merchant.toLowerCase().includes(normalizedQuery) ||
    row.category.toLowerCase().includes(normalizedQuery) ||
    row.sourcePdf.toLowerCase().includes(normalizedQuery)
  );
}

export function filterBookRows(
  rows: readonly BookRow[],
  owner: OwnerFilter,
  filter: BookFilter,
  query: string,
): BookRow[] {
  const normalizedQuery = query.trim().toLowerCase();
  return rows.filter(
    (row) =>
      (owner === "combined" || row.owner === owner) &&
      matchesBookFilter(row, filter) &&
      matchesBookQuery(row, normalizedQuery),
  );
}

export interface BooksSummary {
  readonly count: number;
  readonly inflowCents: number;
  readonly businessOutflowCents: number;
  readonly needsProofCount: number;
}

export function summarizeBooks(rows: readonly BookRow[]): BooksSummary {
  let inflowCents = 0;
  let businessOutflowCents = 0;
  let needsProofCount = 0;
  for (const row of rows) {
    if (row.amountCents > 0) {
      inflowCents += row.amountCents;
    } else if (row.tier !== "personal") {
      businessOutflowCents += Math.abs(row.amountCents);
    }
    if (row.verification === "needs_proof") {
      needsProofCount += 1;
    }
  }
  return {
    count: rows.length,
    inflowCents,
    businessOutflowCents,
    needsProofCount,
  };
}
