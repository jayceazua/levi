/** Stateful Node-side mock for Tax RSI Intel Super Learner & verifier-gated RSI IPC commands. */

import type { RsiCycleReport, RsiPersistedState } from "../../src/types/levi";
import { buildWebPreviewRsiReport } from "../../src/lib/rsiSampleSeed";

export class MockRsiStore {
  private state: RsiPersistedState | null = null;

  loadState(): RsiPersistedState | null {
    return this.state;
  }

  runCycle(taxYear: number): RsiCycleReport {
    const report = buildWebPreviewRsiReport(taxYear);
    const totalCycles = (this.state?.total_cycles ?? 0) + 1;
    this.state = {
      schema_version: 1,
      total_cycles: totalCycles,
      total_eval_cases: report.total_eval_cases,
      latest_super_learner: report.super_learner,
      latest_cycle: report,
    };
    return report;
  }

  rollbackCycle(cycleId: string): number {
    if (this.state?.latest_cycle?.cycle_id !== cycleId) {
      return 0;
    }
    return this.state.latest_cycle.promoted_node_paths.length;
  }
}
