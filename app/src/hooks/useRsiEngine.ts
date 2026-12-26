import { useEffect, useState } from "react";

import { formatErrorMessage } from "../lib/errors";
import {
  isTauriRuntime,
  loadRsiStateIpc,
  rollbackRsiCycleIpc,
  runRsiCycleIpc,
} from "../lib/ipc";
import { buildLiveRsiRequest } from "../lib/rsiLiveRequest";
import { buildWebPreviewRsiReport } from "../lib/rsiSampleSeed";
import type { IngestReport, RsiCycleReport } from "../types/levi";

export interface UseRsiEngineState {
  readonly report: RsiCycleReport | null;
  readonly totalCycles: number;
  readonly busy: boolean;
  readonly statusMessage: string | null;
  readonly runCycle: () => Promise<void>;
  readonly rollbackLastCycle: () => Promise<void>;
}

function checkRsiPreconditions(
  inDesktopVault: boolean,
  hasRealBooks: boolean,
  sampleMode: boolean,
): string | null {
  if (inDesktopVault && !hasRealBooks) {
    return "Import bank statements or Excel books in Books first so Tax RSI Intel can learn from your real transactions without writing sample data.";
  }
  if (!inDesktopVault && !sampleMode && !hasRealBooks) {
    return "Import bank CSV statements in Books first to run a learning check on your transactions.";
  }
  return null;
}

/** Manages live Tauri Super Learner + RSI state loading, cycle execution from real books, and rollback. */
export function useRsiEngine(
  taxYear: number,
  workspaceRoot: string | null,
  sampleMode: boolean,
  ingestReport: IngestReport | null = null,
  onGraphChanged?: () => void,
): UseRsiEngineState {
  const [report, setReport] = useState<RsiCycleReport | null>(
    sampleMode ? buildWebPreviewRsiReport(taxYear) : null,
  );
  const [totalCycles, setTotalCycles] = useState(sampleMode ? 1 : 0);
  const [busy, setBusy] = useState(false);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime() || workspaceRoot === null || workspaceRoot === "") {
      return;
    }
    let active = true;
    void loadRsiStateIpc(workspaceRoot)
      .then((persisted) => {
        if (!active || persisted === null) {
          return;
        }
        setTotalCycles(persisted.total_cycles);
        if (persisted.latest_cycle !== null) {
          setReport(persisted.latest_cycle);
        }
      })
      .catch(() => {
        // Clean-slate workspace has no rsi_state.json yet.
      });
    return () => {
      active = false;
    };
  }, [workspaceRoot]);

  const runCycle = async (): Promise<void> => {
    const hasRealBooks =
      ingestReport !== null && ingestReport.transactions.length > 0;
    const inDesktopVault =
      isTauriRuntime() && workspaceRoot !== null && workspaceRoot.trim() !== "";
    const blockedMsg = checkRsiPreconditions(
      inDesktopVault,
      hasRealBooks,
      sampleMode,
    );
    if (blockedMsg !== null) {
      setStatusMessage(blockedMsg);
      return;
    }

    setBusy(true);
    setStatusMessage(null);
    try {
      const nextReport =
        inDesktopVault && ingestReport !== null
          ? await runRsiCycleIpc(
              workspaceRoot.trim(),
              buildLiveRsiRequest(taxYear, ingestReport),
            )
          : buildWebPreviewRsiReport(taxYear);
      setReport(nextReport);
      setTotalCycles((previous) => previous + 1);
      if (inDesktopVault) {
        onGraphChanged?.();
      }
      setStatusMessage(
        `Cycle ${nextReport.cycle_id} complete: ${String(nextReport.promoted_count)} promoted, ${String(nextReport.rejected_count)} blocked.`,
      );
    } catch (error: unknown) {
      setStatusMessage(`RSI cycle error: ${formatErrorMessage(error)}`);
    } finally {
      setBusy(false);
    }
  };

  const rollbackLastCycle = async (): Promise<void> => {
    if (report === null) {
      return;
    }
    if (!isTauriRuntime() || workspaceRoot === null || workspaceRoot === "") {
      const removedCount = report.promoted_count;
      setReport(null);
      setTotalCycles((previous) => Math.max(0, previous - 1));
      const ruleWord = removedCount === 1 ? "rule" : "rules";
      setStatusMessage(
        `Undid ${String(removedCount)} promoted ${ruleWord} from ${report.cycle_id}.`,
      );
      return;
    }
    setBusy(true);
    setStatusMessage(null);
    try {
      const removed = await rollbackRsiCycleIpc(workspaceRoot, report.cycle_id);
      const nodeWord = removed === 1 ? "rule" : "rules";
      setReport(null);
      onGraphChanged?.();
      setStatusMessage(
        `Undid ${String(removed)} promoted ${nodeWord} from ${report.cycle_id}.`,
      );
    } catch (error: unknown) {
      setStatusMessage(`Undo failed: ${formatErrorMessage(error)}`);
    } finally {
      setBusy(false);
    }
  };

  return {
    report,
    totalCycles,
    busy,
    statusMessage,
    runCycle,
    rollbackLastCycle,
  };
}
