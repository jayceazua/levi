/** Multi-year vault scanning, historical backfill, and Excel bookkeeping IPC wrappers. */

import { invoke } from "@tauri-apps/api/core";

import type {
  BackfillCommitSummary,
  BackfillPlanItem,
  ConfirmedBackfillItem,
  LiveYearVaultRecord,
  Transaction,
} from "../../types/levi";

export function scanVaultYears(
  root: string,
): Promise<readonly LiveYearVaultRecord[]> {
  return invoke<readonly LiveYearVaultRecord[]>("scan_vault_years", { root });
}

export function createTaxYearFolder(
  root: string,
  taxYear: number,
): Promise<string> {
  return invoke<string>("create_tax_year_folder", { root, taxYear });
}

export function planBackfillImport(
  root: string,
  sourcePaths: readonly string[],
): Promise<readonly BackfillPlanItem[]> {
  return invoke<readonly BackfillPlanItem[]>("plan_backfill_import", {
    root,
    sourcePaths,
  });
}

export function commitBackfillImport(
  root: string,
  items: readonly ConfirmedBackfillItem[],
): Promise<BackfillCommitSummary> {
  return invoke<BackfillCommitSummary>("commit_backfill_import", {
    root,
    items,
  });
}

export function parseXlsxBookkeepingFile(
  filePath: string,
): Promise<readonly Transaction[]> {
  return invoke<readonly Transaction[]>("parse_xlsx_bookkeeping_file", {
    filePath,
  });
}
