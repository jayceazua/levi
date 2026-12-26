import type { ReactElement } from "react";

import { LEARNER_DISPLAY_LABELS } from "../lib/rsiSampleSeed";
import type { SuperLearnerReport } from "../types/levi";
import { StatBox } from "./StatBox";

export interface SuperLearnerSummaryProps {
  readonly superLearner: SuperLearnerReport;
}

/** Displays plain-English accuracy comparison, auto-tag cutoffs, and source weighting. */
export function SuperLearnerSummary({
  superLearner,
}: SuperLearnerSummaryProps): ReactElement {
  const combinedAccuracy = `${(superLearner.super_learner_accuracy * 100).toFixed(1)}%`;
  const bestMetric = superLearner.learner_metrics.find(
    (metric) => metric.learner === superLearner.best_single_learner,
  );
  const bestSingleAccuracy = `${((bestMetric?.accuracy ?? 1 - superLearner.best_single_brier) * 100).toFixed(1)}%`;
  const gainPct = superLearner.brier_gain * 100;
  const gainText = `${gainPct >= 0 ? "+" : ""}${gainPct.toFixed(1)}%`;
  const highPct = Math.round(
    superLearner.calibrated_thresholds.high_threshold * 100,
  );
  const lowPct = Math.round(
    superLearner.calibrated_thresholds.low_threshold * 100,
  );
  const thresholdLabel = `Auto ≥${String(highPct)}% / Ask <${String(lowPct)}%`;

  return (
    <div className="stack-sm">
      <div className="grid-4">
        <StatBox label="Combined Accuracy" value={combinedAccuracy} tone="ok" />
        <StatBox label="Best Single Source" value={bestSingleAccuracy} />
        <StatBox label="Calibration Gain" value={gainText} tone="ok" />
        <StatBox label="Auto-Tag Rules" value={thresholdLabel} />
      </div>

      <div className="rsi-weights" aria-label="Source weighting">
        {superLearner.learner_metrics.map((metric) => {
          const weightPercent = Math.round(metric.weight * 100);
          const sourceAccuracy = `${(metric.accuracy * 100).toFixed(1)}%`;
          return (
            <div key={metric.learner} className="rsi-weight-row">
              <div className="row-between">
                <span>{LEARNER_DISPLAY_LABELS[metric.learner]}</span>
                <span className="mono-sm muted">
                  {String(weightPercent)}% weight · {sourceAccuracy} accuracy
                </span>
              </div>
              <div className="rsi-weight-track">
                <div
                  className="rsi-weight-fill"
                  style={{ width: `${String(weightPercent)}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
