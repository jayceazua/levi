import { invoke } from "@tauri-apps/api/core";

import type { FirstPassSummary } from "../../types/firstPass";
import type { YearDiffReportResponse } from "./workspace";

/** Runs Rust messy-upload organizing, vault copying, and Form 1040 box extraction on desktop. */
export async function prepareFirstPassReturnIpc(
  root: string,
  sourcePaths: readonly string[],
  taxYear: number,
  standardDeductionDollars: number,
  hasDependentsInProfile: boolean,
): Promise<FirstPassSummary> {
  return invoke<FirstPassSummary>("prepare_first_pass_return", {
    root,
    sourcePaths,
    taxYear,
    standardDeduction: standardDeductionDollars.toFixed(2),
    hasDependentsInProfile,
  });
}

/** Loads a previously persisted `03_working/first_pass_return.json` on desktop startup. */
export async function loadFirstPassReturnIpc(
  root: string,
  taxYear: number,
): Promise<FirstPassSummary | null> {
  return invoke<FirstPassSummary | null>("load_first_pass_return", {
    root,
    taxYear,
  });
}

/** Compares two real vault years on disk via Rust prior-year drift engine. */
export async function compareVaultYearsIpc(
  root: string,
  priorYear: number,
  currentYear: number,
): Promise<YearDiffReportResponse> {
  return invoke<YearDiffReportResponse>("compare_vault_years", {
    root,
    priorYear,
    currentYear,
  });
}
