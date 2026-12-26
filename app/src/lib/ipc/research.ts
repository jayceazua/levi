/** Tauri v2 IPC wrapper for Levi's grounded, IRC-cited Tax Research Q&A engine. */

import { invoke } from "@tauri-apps/api/core";

import type { TaxResearchAnswer, TaxResearchRequest } from "../../types/levi";

/** Runs a year-scoped, IRC-cited tax research query through levi_core::research. */
export async function runTaxResearchIpc(
  workspaceRoot: string | null,
  request: TaxResearchRequest,
): Promise<TaxResearchAnswer> {
  return invoke<TaxResearchAnswer>("run_tax_research", {
    workspaceRoot,
    rulesDir: null,
    request,
  });
}
