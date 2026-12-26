import type { ReactElement } from "react";

import { useRsiEngine } from "../hooks/useRsiEngine";
import type { IngestReport, RsiProposal } from "../types/levi";
import { StatusPill } from "./StatusPill";
import { SuperLearnerSummary } from "./SuperLearnerSummary";

export interface RsiEnginePanelProps {
  readonly taxYear: number;
  readonly workspaceRoot: string | null;
  readonly sampleMode: boolean;
  readonly ingestReport?: IngestReport | null | undefined;
  readonly onGraphChanged?: (() => void) | undefined;
}

function RsiProposalsList({
  proposals,
}: {
  readonly proposals: readonly RsiProposal[];
}): ReactElement {
  return (
    <div className="stack-sm">
      {proposals.map((proposal) => {
        const promoted = proposal.status === "promoted";
        return (
          <div
            key={proposal.proposal_id}
            className={`check-row${promoted ? " check-ok" : " check-warn"}`}
          >
            <div className="flag-row-body">
              <strong>{proposal.title}</strong>
              <p className="muted">{proposal.rationale}</p>
            </div>
            <StatusPill
              tone={promoted ? "green" : "red"}
              label={promoted ? "Saved" : "Blocked"}
            />
          </div>
        );
      })}
    </div>
  );
}

/** Interactive self-learning panel showing source weights, safety checks, and 1-click undo. */
export function RsiEnginePanel({
  taxYear,
  workspaceRoot,
  sampleMode,
  ingestReport = null,
  onGraphChanged,
}: RsiEnginePanelProps): ReactElement {
  const engine = useRsiEngine(
    taxYear,
    workspaceRoot,
    sampleMode,
    ingestReport,
    onGraphChanged,
  );
  const canRollback =
    engine.report !== null &&
    (engine.report.promoted_count > 0 ||
      engine.report.promoted_node_paths.length > 0);

  const handleRunCycle = (): void => {
    void engine.runCycle();
  };

  const handleRollbackLastCycle = (): void => {
    void engine.rollbackLastCycle();
  };

  return (
    <section className="rsi-panel" aria-label="Self-Learning Tax Engine">
      <div className="row-between">
        <div>
          <strong>Self-Learning Tax Engine</strong>
          <p className="muted">
            Balances your saved notes, IRS category rules, and your chosen AI
            model. Every new rule is tested against past verified items first,
            and mixed stores like Amazon or Venmo stay receipt-required.
          </p>
        </div>
        <div className="pills">
          <button
            type="button"
            className="btn-primary"
            disabled={engine.busy}
            onClick={handleRunCycle}
          >
            {engine.busy ? "Checking Rules…" : "Run Learning Check"}
          </button>
          {canRollback && (
            <button
              type="button"
              className="btn-secondary"
              disabled={engine.busy}
              onClick={handleRollbackLastCycle}
            >
              Undo Last Update
            </button>
          )}
        </div>
      </div>

      {engine.statusMessage !== null && (
        <p className="muted mono-sm" role="status">
          {engine.statusMessage}
        </p>
      )}

      {engine.report === null ? (
        <p className="muted">
          No learning checks run yet ({String(engine.totalCycles)} runs). Click{" "}
          <strong>Run Learning Check</strong> to weigh your saved notes, IRS
          rules, and AI model, and test any new vendor rules safely.
        </p>
      ) : (
        <div className="stack-sm">
          {engine.report.super_learner !== null && (
            <SuperLearnerSummary superLearner={engine.report.super_learner} />
          )}
          <RsiProposalsList proposals={engine.report.proposals} />
        </div>
      )}
    </section>
  );
}
