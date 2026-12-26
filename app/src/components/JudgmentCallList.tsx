import { type ReactElement, useState } from "react";

import type { JudgmentCallFlag } from "../types/firstPass";

export interface JudgmentCallListProps {
  readonly calls: readonly JudgmentCallFlag[];
  readonly resolutions: Readonly<Record<string, string>>;
  readonly onResolve: (callId: string, choice: string) => void;
  readonly onFocusLine: (lineId: string) => void;
}

function resolveChevronLabel(isExpanded: boolean, isResolved: boolean): string {
  if (isExpanded) {
    return "Hide";
  }
  return isResolved ? "Change" : "Decide";
}

/** Inline "Your call" judgment bars rendered directly inside the prepared Form 1040 sheet. */
export function JudgmentCallList({
  calls,
  resolutions,
  onResolve,
  onFocusLine,
}: JudgmentCallListProps): ReactElement | null {
  const [expandedId, setExpandedId] = useState<string | null>(null);

  if (calls.length === 0) {
    return null;
  }

  return (
    <div className="judgment-call-list" aria-label="Judgment calls to confirm">
      {calls.map((call) => {
        const chosen = resolutions[call.id];
        const isResolved = chosen !== undefined;
        const isExpanded = expandedId === call.id;

        return (
          <div
            key={call.id}
            className={`judgment-call-item${isResolved ? " is-resolved" : ""}`}
          >
            <button
              type="button"
              className="judgment-call-bar"
              aria-expanded={isExpanded}
              onClick={() => {
                setExpandedId(isExpanded ? null : call.id);
                onFocusLine(call.attached_line_id);
              }}
            >
              <span className="judgment-call-icon" aria-hidden="true">
                {isResolved ? "✓" : "!"}
              </span>
              <span className="judgment-call-title">
                {isResolved ? `${call.title} — ${chosen}` : call.title}
              </span>
              <span className="judgment-call-chevron">
                {resolveChevronLabel(isExpanded, isResolved)}
              </span>
            </button>

            {isExpanded && (
              <div className="judgment-call-body">
                <p>{call.reason}</p>
                <span className="mono muted">{call.irs_authority}</span>
                <div className="judgment-call-actions">
                  {call.options.map((option) => (
                    <button
                      key={option}
                      type="button"
                      className={`pill-btn${chosen === option ? " active" : ""}`}
                      onClick={() => {
                        onResolve(call.id, option);
                        setExpandedId(null);
                      }}
                    >
                      {option}
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
}
