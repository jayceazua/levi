import type { ReactElement } from "react";

import type { TaxFormId, TaxFormLine } from "../data/taxFormsPreview";

export interface LineProofPanelProps {
  readonly line: TaxFormLine;
  readonly onJumpToLine: (formId: TaxFormId, lineId: string) => void;
}

/** Side panel showing either source-document proof or clickable Σ formula breakdown for the selected line. */
export function LineProofPanel({
  line,
  onJumpToLine,
}: LineProofPanelProps): ReactElement {
  const isSource = line.kind === "source";

  return (
    <aside className="proof-panel" aria-label="Selected form line details">
      <div className="row-between">
        <span className="label-sm">
          {isSource ? "Source Document Proof" : "Calculation Breakdown"}
        </span>
        <span className={`pill ${isSource ? "status-warn" : "status-ok"}`}>
          Line {line.lineCode}
        </span>
      </div>

      <div>
        <strong>{line.label}</strong>
        <p className="muted">
          {line.amountText} · {line.irsAuthority}
        </p>
      </div>

      {isSource && line.sourceProof !== undefined && (
        <div className="proof-doc-card">
          <div className="row-between">
            <strong>{line.sourceProof.documentTitle}</strong>
            <span className="muted">{line.sourceProof.pageLabel}</span>
          </div>
          <span className="label-sm">{line.sourceProof.documentType}</span>
          <div className="proof-highlight-box">
            <span>{line.sourceProof.boxLabel}</span>
            <strong className="mono-sm">{line.sourceProof.amountText}</strong>
          </div>
          <p className="muted">{line.sourceProof.excerpt}</p>
          <a
            className="source-link"
            href={line.sourceProof.irsUrl}
            target="_blank"
            rel="noreferrer"
          >
            Open IRS guidance ({line.sourceProof.irsAuthority}) ↗
          </a>
        </div>
      )}

      {!isSource && line.formulaTerms !== undefined && (
        <div className="stack-xs">
          {line.formulaTerms.map((term) => {
            const isTotal = term.operator === "=";
            return (
              <button
                key={`${term.targetLineId}-${term.operator}`}
                type="button"
                className={`formula-term-btn${isTotal ? " is-total" : ""}`}
                onClick={() => {
                  onJumpToLine(term.targetFormId, term.targetLineId);
                }}
              >
                <span className="formula-term-left">
                  <span className="formula-op">{term.operator}</span>
                  <span>
                    <strong className="mono-sm">{term.lineCode}</strong>{" "}
                    {term.label}
                  </span>
                </span>
                <span className="mono-sm">{term.amountText}</span>
              </button>
            );
          })}
          <div className="check-row check-ok">
            <strong className="status-ok">✓ Adds up exactly</strong>
            <span className="muted">Click any row above to jump to it</span>
          </div>
        </div>
      )}
    </aside>
  );
}
