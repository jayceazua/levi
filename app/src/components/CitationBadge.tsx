import type { ReactElement } from "react";

import type { CitationRef } from "../types/levi";

export interface CitationBadgeProps {
  citation: CitationRef;
}

const KIND_LABELS: Record<CitationRef["kind"], string> = {
  statute: "STATUTE",
  regulation: "REGULATION",
  admin: "ADMIN",
};

export function CitationPanel({
  citations,
  onClose,
}: {
  citations: readonly CitationRef[];
  onClose?: (() => void) | undefined;
}): ReactElement {
  return (
    <div className="preview-box" aria-label="Primary authority sources">
      <div className="row-between">
        <strong className="roadmap-title">
          Verifiable Primary Sources ({citations.length})
        </strong>
        {onClose !== undefined && (
          <button type="button" className="pill-btn" onClick={onClose}>
            Close ✕
          </button>
        )}
      </div>
      <div className="stack-sm">
        {citations.map((item) => (
          <div key={`${item.kind}-${item.title}`} className="source-row">
            <div className="source-meta">
              <span className={`auth-pill auth-${item.kind}`}>
                {KIND_LABELS[item.kind]}
              </span>
              <span className="pill">{item.jurisdiction}</span>
              <a
                href={item.url}
                target="_blank"
                rel="noreferrer"
                className="source-link"
              >
                {item.title} ↗
              </a>
            </div>
            <p className="muted">{item.detail}</p>
          </div>
        ))}
      </div>
    </div>
  );
}
