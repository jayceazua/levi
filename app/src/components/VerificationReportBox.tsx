import type { ReactElement } from "react";

import { humanizeIdentifier } from "../lib/formatLabels";
import type { VerificationReport, VerificationStatus } from "../types/levi";
import { StatusPill, type StatusTone } from "./StatusPill";

export interface VerificationReportBoxProps {
  readonly report: VerificationReport;
}

const STATUS_META: Record<
  VerificationStatus,
  { readonly label: string; readonly tone: StatusTone }
> = {
  evidence_checked: { label: "Evidence Checked", tone: "green" },
  pending_peer_review: { label: "Pending Review", tone: "blue" },
  needs_review: { label: "Needs Review (Red Flag)", tone: "red" },
  rejected: { label: "Rejected", tone: "red" },
};

/** Displays the verification verdict badge, routing outcome, and reasons. */
export function VerificationReportBox({
  report,
}: VerificationReportBoxProps): ReactElement {
  const meta = STATUS_META[report.status];
  const rowClass =
    report.status === "evidence_checked"
      ? "check-row check-ok"
      : "check-row check-warn";

  return (
    <div className={rowClass}>
      <div className="stack-sm">
        <div className="pills">
          <StatusPill tone={meta.tone} label={meta.label} />
          <span className="pill">
            Outcome: {humanizeIdentifier(report.routing)}
          </span>
        </div>
        {report.reasons.length === 0 ? (
          <span className="muted">
            Passed schema rules, tax-year overlap, primacy check, and peer
            review with 0 blocking objections.
          </span>
        ) : (
          <div className="stack-sm">
            {report.reasons.map((reason) => (
              <span key={reason} className="muted">
                • {reason}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
