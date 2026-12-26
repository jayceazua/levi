import type { YearVaultRecord } from "../types/levi";

export function countArchivedTranscripts(
  records: readonly YearVaultRecord[],
): number {
  return records.filter((record) => record.transcriptStatus === "complete")
    .length;
}

export function countTotalHygieneFlags(
  records: readonly YearVaultRecord[],
): number {
  return records.reduce((sum, record) => sum + record.hygieneFlags.length, 0);
}
