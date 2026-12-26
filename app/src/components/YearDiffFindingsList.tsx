import type { ReactElement } from "react";

import {
  DIFF_SEVERITY_BORDER,
  DIFF_SEVERITY_CLASS,
  formatDiffKey,
} from "../lib/priorYearDiffDisplay";
import type { DriftFinding } from "../types/levi";

export interface YearDiffFindingsListProps {
  readonly findings: readonly DriftFinding[];
  readonly priorYear: number;
  readonly taxYear: number;
}

/** Renders prior-year drift findings or a clean empty state when no prior return is uploaded. */
export function YearDiffFindingsList({
  findings,
  priorYear,
  taxYear,
}: YearDiffFindingsListProps): ReactElement {
  if (findings.length === 0) {
    return (
      <div className="empty-state-box">
        <strong>No prior-year comparison data yet</strong>
        <p className="muted">
          Whenever you find last year&apos;s filed Form 1040 or IRS transcript,
          drop it into <strong>Year Vault</strong> to unlock automatic rollover
          and drift checks here.
        </p>
      </div>
    );
  }

  return (
    <div className="stack-sm">
      {findings.map((finding) => (
        <article
          key={`${finding.kind}-${finding.key}`}
          className="flag-row flag-border-red"
          style={{
            borderLeftColor: DIFF_SEVERITY_BORDER[finding.severity],
          }}
        >
          <div className="flag-row-body">
            <div className="source-meta">
              <span className={DIFF_SEVERITY_CLASS[finding.severity]}>
                {finding.severity}
              </span>
              <strong>{formatDiffKey(finding.key)}</strong>
              {finding.deltaLabel !== null && (
                <span className="pill mono-sm">{finding.deltaLabel}</span>
              )}
            </div>
            <p className="muted">{finding.message}</p>
            {(finding.priorValue !== null || finding.currentValue !== null) && (
              <p className="mono-sm">
                TY {priorYear}: {finding.priorValue ?? "—"} → TY {taxYear}:{" "}
                {finding.currentValue ?? "—"}
              </p>
            )}
          </div>
        </article>
      ))}
    </div>
  );
}
