/** Tauri v2 IPC wrappers for the local Super Learner and verifier-gated RSI engine. */

import { invoke } from "@tauri-apps/api/core";

import type {
  RsiCycleReport,
  RsiCycleRequest,
  RsiPersistedState,
} from "../../types/levi";

/** Runs a K-fold Super Learner + verifier-gated RSI cycle against `<root>/_levi/`. */
export async function runRsiCycleIpc(
  root: string,
  request: RsiCycleRequest,
): Promise<RsiCycleReport> {
  return invoke<RsiCycleReport>("run_rsi_cycle", { root, request });
}

/** Loads persisted Super Learner weights and latest RSI cycle summary from `<root>/_levi/rsi_state.json`. */
export async function loadRsiStateIpc(
  root: string,
): Promise<RsiPersistedState | null> {
  return invoke<RsiPersistedState | null>("load_rsi_state", { root });
}

/** Rolls back promoted vendor knowledge nodes from a specific RSI cycle and rebuilds `index.md`. */
export async function rollbackRsiCycleIpc(
  root: string,
  cycleId: string,
): Promise<number> {
  return invoke<number>("rollback_rsi_cycle", { root, cycleId });
}
