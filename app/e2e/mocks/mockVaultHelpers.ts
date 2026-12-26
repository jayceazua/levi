/** Pure vault scanning and multi-year backfill helpers for the E2E desktop backend mock. */

export interface VaultYearEntry {
  readonly year: number;
  fileCount: number;
  readonly files: string[];
}

export interface BackfillCommitItem {
  readonly source_path: string;
  readonly tax_year: number;
  readonly kind: string;
}

function readDigitRunEnd(text: string, start: number): number {
  let cursor = start;
  while (cursor < text.length) {
    const ch = text[cursor] ?? "";
    if (ch < "0" || ch > "9") {
      break;
    }
    cursor += 1;
  }
  return cursor;
}

export function inferBackfillYear(filePath: string): number | null {
  let idx = 0;
  while (idx < filePath.length) {
    const end = readDigitRunEnd(filePath, idx);
    if (end - idx === 4) {
      const year = Number(filePath.slice(idx, end));
      if (year >= 1950 && year <= 2099) {
        return year;
      }
    }
    idx = end > idx ? end : idx + 1;
  }
  return null;
}

export function inferBackfillKind(filePath: string): string {
  const lower = filePath.toLowerCase();
  if (lower.includes("w2")) {
    return "w2";
  }
  if (lower.includes("1099")) {
    return "form1099_nec";
  }
  if (lower.includes("statement") || lower.endsWith(".csv")) {
    return "bank_statement";
  }
  if (lower.includes("1040") || lower.includes("transcript")) {
    return "prior_year_or_transcript";
  }
  return "receipt";
}

function isTaxFormName(name: string): boolean {
  const lower = name.toLowerCase();
  return (
    lower.includes("w2") || lower.includes("1099") || lower.includes("1040")
  );
}

export function buildMockVaultRecords(
  vaultMap: ReadonlyMap<number, VaultYearEntry>,
): readonly Record<string, unknown>[] {
  const sortedYears = [...vaultMap.keys()].sort(
    (leftYear, rightYear) => rightYear - leftYear,
  );
  return sortedYears.map((year) => {
    const entry = vaultMap.get(year);
    const count = entry?.fileCount ?? 0;
    const hasStatements =
      entry?.files.some((name) => name.toLowerCase().endsWith(".csv")) ?? false;
    const hasForms = entry?.files.some(isTaxFormName) ?? false;
    return {
      year,
      file_count: count,
      statement_pattern: hasStatements ? "CSV / Bank" : "Uploaded records",
      statements_status: hasStatements ? "complete" : "missing",
      books_status: hasStatements ? "partial" : "missing",
      forms_status: hasForms ? "complete" : "missing",
      return_status: "missing",
      transcript_status: "missing",
      authority_docs: `${String(count)} local file(s)`,
      hygiene_flags: [],
    };
  });
}

export function planMockBackfill(
  paths: readonly string[],
  seenHashes: ReadonlySet<string>,
): readonly Record<string, unknown>[] {
  return paths.map((sourcePath) => {
    const fileName = sourcePath.split("/").pop() ?? sourcePath;
    const detectedYear = inferBackfillYear(fileName);
    const sha256 = `sha256-${fileName}`;
    return {
      source_path: sourcePath,
      filename: fileName,
      sha256,
      detected_tax_year: detectedYear,
      year_confidence: detectedYear === null ? "ambiguous" : "high",
      kind: inferBackfillKind(fileName),
      is_duplicate: seenHashes.has(sha256),
      target_relative_path: `${String(detectedYear ?? 2025)} Taxes/${fileName}`,
    };
  });
}

export function commitMockBackfill(
  items: readonly BackfillCommitItem[],
  vaultMap: Map<number, VaultYearEntry>,
  seenHashes: Set<string>,
): Record<string, unknown> {
  const touched = new Set<number>();
  for (const item of items) {
    const fileName = item.source_path.split("/").pop() ?? item.source_path;
    seenHashes.add(`sha256-${fileName}`);
    touched.add(item.tax_year);
    const existing = vaultMap.get(item.tax_year) ?? {
      year: item.tax_year,
      fileCount: 0,
      files: [],
    };
    existing.fileCount += 1;
    existing.files.push(fileName);
    vaultMap.set(item.tax_year, existing);
  }
  return {
    files_copied: items.length,
    duplicates_skipped: 0,
    transcripts_parsed: 0,
    years_touched: [...touched].sort((left, right) => left - right),
  };
}
