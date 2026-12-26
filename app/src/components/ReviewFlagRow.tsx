import type { ReactElement } from "react";

import type { FlagSeverity, ReviewFlag } from "../types/levi";
import { CitationPanel } from "./CitationBadge";
import { StatusPill, type StatusTone } from "./StatusPill";

export interface ReviewFlagRowProps {
  readonly flag: ReviewFlag;
  readonly expanded: boolean;
  readonly onToggleCitations: () => void;
  readonly onToggleCleared: () => void;
}

const FLAG_META: Record<
  FlagSeverity,
  { readonly label: string; readonly tone: StatusTone }
> = {
  red: { label: "Red Flag", tone: "red" },
  green: { label: "Green Flag", tone: "green" },
  cleared: { label: "Cleared", tone: "blue" },
};

/** Single severity-coded review flag with inline expandable primary citations. */
export function ReviewFlagRow({
  flag,
  expanded,
  onToggleCitations,
  onToggleCleared,
}: ReviewFlagRowProps): ReactElement {
  const meta = FLAG_META[flag.severity];
  return (
    <article className={`flag-row flag-border-${flag.severity}`}>
      <div className="flag-row-body">
        <div className="pills">
          <StatusPill tone={meta.tone} label={meta.label} />
          <span className="pill">{flag.formRef}</span>
          <span className="mono-sm muted-inline">{flag.impact}</span>
        </div>
        <strong>{flag.title}</strong>
        <p className="muted">{flag.summary}</p>
        <div className="pills">
          {flag.citations.map((citation) => (
            <button
              key={citation.id}
              type="button"
              className={`cite-chip${expanded ? " active" : ""}`}
              aria-expanded={expanded}
              onClick={onToggleCitations}
            >
              [{citation.id}] {citation.title}
            </button>
          ))}
        </div>
      </div>
      <button type="button" className="btn-secondary" onClick={onToggleCleared}>
        {flag.severity === "cleared" ? "Reopen" : "Mark Cleared"}
      </button>
      {expanded && (
        <div className="flag-citations-panel">
          <CitationPanel
            citations={flag.citations}
            onClose={onToggleCitations}
          />
        </div>
      )}
    </article>
  );
}
