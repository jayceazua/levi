import type { ReactElement } from "react";

import type { TaxFormSheetData } from "../data/taxFormsPreview";
import type { JudgmentCallFlag } from "../types/firstPass";
import { JudgmentCallList } from "./JudgmentCallList";

export interface TaxFormSheetProps {
  readonly sheet: TaxFormSheetData;
  readonly selectedLineId: string;
  readonly judgmentCalls?: readonly JudgmentCallFlag[] | undefined;
  readonly callResolutions?: Readonly<Record<string, string>> | undefined;
  readonly onSelectLine: (lineId: string) => void;
  readonly onResolveCall?:
    ((callId: string, choice: string) => void) | undefined;
}

/** Interactive IRS form sheet with verified green source badges and inline "Your call" flags. */
export function TaxFormSheet({
  sheet,
  selectedLineId,
  judgmentCalls = [],
  callResolutions = {},
  onSelectLine,
  onResolveCall,
}: TaxFormSheetProps): ReactElement {
  return (
    <div className="form-sheet" role="region" aria-label={sheet.title}>
      <div className="form-sheet-head">
        <div>
          <strong>
            {sheet.formNumber} — {sheet.title}
          </strong>
          <span className="muted">{sheet.subtitle}</span>
        </div>
        <span className="pill">{sheet.lineCountLabel}</span>
      </div>

      {sheet.lines.map((line, lineIndex) => {
        const previousLine =
          lineIndex > 0 ? sheet.lines[lineIndex - 1] : undefined;
        const showSectionHeader = previousLine?.section !== line.section;
        const isSelected = line.id === selectedLineId;
        const pillClass =
          line.kind === "source"
            ? "form-amount-pill kind-source"
            : "form-amount-pill kind-calculated";
        const badgeText = line.sourceBadge ?? line.sourceProof?.documentType;

        return (
          <div key={line.id}>
            {showSectionHeader && (
              <div className="form-sheet-section">{line.section}</div>
            )}
            <button
              type="button"
              className={`form-line-row${isSelected ? " active" : ""}`}
              onClick={() => {
                onSelectLine(line.id);
              }}
            >
              <span className="form-line-code">{line.lineCode}</span>
              <span className="form-line-label">
                <span>{line.label}</span>
                {badgeText !== undefined && (
                  <span className="form-source-badge">
                    <span className="form-source-check" aria-hidden="true">
                      ✓
                    </span>
                    <span>{badgeText}</span>
                  </span>
                )}
                {line.note !== undefined && badgeText === undefined && (
                  <span className="muted">{line.note}</span>
                )}
              </span>
              <span className={pillClass}>{line.amountText}</span>
            </button>
          </div>
        );
      })}

      {sheet.id === "1040" &&
        judgmentCalls.length > 0 &&
        onResolveCall !== undefined && (
          <JudgmentCallList
            calls={judgmentCalls}
            resolutions={callResolutions}
            onResolve={onResolveCall}
            onFocusLine={onSelectLine}
          />
        )}
    </div>
  );
}
