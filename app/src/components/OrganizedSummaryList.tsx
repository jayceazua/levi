import type { ReactElement } from "react";

import type { FirstPassSummary, OrganizedDocument } from "../types/firstPass";

function OrganizedDocStatus({
  doc,
}: {
  readonly doc: OrganizedDocument;
}): ReactElement {
  if (doc.is_duplicate) {
    return <span className="pill">Duplicate skipped</span>;
  }
  if (doc.needs_manual_entry) {
    return <span className="pill status-warn">Attention</span>;
  }
  const formatted = Number(doc.extracted_amount ?? 0).toLocaleString("en-US", {
    minimumFractionDigits: 2,
  });
  return (
    <>
      <span className="pill status-ok">Line {doc.target_line_code}</span>
      <span className="mono">${formatted}</span>
    </>
  );
}

export interface OrganizedSummaryListProps {
  readonly summary: FirstPassSummary;
  readonly showFiles: boolean;
  readonly onToggleFiles: () => void;
}

/** Displays organized file counts and folder routing table for messy uploads. */
export function OrganizedSummaryList({
  summary,
  showFiles,
  onToggleFiles,
}: OrganizedSummaryListProps): ReactElement {
  const fileWord = summary.unique_files === 1 ? "file" : "files";
  const dupWord = summary.duplicates_skipped === 1 ? "duplicate" : "duplicates";
  const attentionWord = summary.judgment_calls.length === 1 ? "item" : "items";

  return (
    <div className="organized-summary">
      <div className="row-between">
        <div className="prep-checklist">
          <span className="pill status-ok">
            ✓ {String(summary.unique_files)} {fileWord} organized
          </span>
          {summary.duplicates_skipped > 0 && (
            <span className="pill">
              {String(summary.duplicates_skipped)} {dupWord} skipped
            </span>
          )}
          <span className="pill status-warn">
            {String(summary.judgment_calls.length)} {attentionWord} need
            attention
          </span>
          <span className="pill">0 bytes sent</span>
        </div>
        <button type="button" className="btn-ghost" onClick={onToggleFiles}>
          {showFiles ? "Hide folder routing" : "Show folder routing"}
        </button>
      </div>
      {showFiles && (
        <div className="organized-file-grid">
          {summary.organized_documents.map((doc) => (
            <div
              key={`${doc.filename}-${doc.sha256}`}
              className={`organized-file-row${doc.is_duplicate ? " is-dup" : ""}`}
            >
              <div>
                <strong>{doc.source_badge}</strong>
                <span className="mono muted">
                  {doc.filename} → {doc.target_folder}/
                </span>
              </div>
              <div className="organized-file-meta">
                <OrganizedDocStatus doc={doc} />
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
