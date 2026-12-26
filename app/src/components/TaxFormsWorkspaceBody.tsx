import type { ReactElement } from "react";

import type { TaxFormId, TaxFormSheetData } from "../data/taxFormsPreview";
import type { JudgmentCallFlag } from "../types/firstPass";
import type { K1TransferPayload } from "../types/passthrough";
import { Form1065Panel } from "./Form1065Panel";
import { Form1120SPanel } from "./Form1120SPanel";
import { LineProofPanel } from "./LineProofPanel";
import { TaxFormSheet } from "./TaxFormSheet";

export interface TaxFormsWorkspaceBodyProps {
  readonly taxYear: number;
  readonly sheets: readonly TaxFormSheetData[];
  readonly activeFormId: TaxFormId;
  readonly selectedLineId: string;
  readonly isBalanced: boolean;
  readonly overrideLabel: string | null;
  readonly judgmentCalls: readonly JudgmentCallFlag[];
  readonly callResolutions: Readonly<Record<string, string>>;
  readonly onSelectSheet: (sheetId: TaxFormId, firstLineId?: string) => void;
  readonly onSelectLine: (lineId: string) => void;
  readonly onResolveCall: (callId: string, choice: string) => void;
  readonly onFlowK1To1040: (payload: K1TransferPayload) => void;
}

const ENTITY_TABS: readonly {
  readonly id: TaxFormId;
  readonly label: string;
}[] = [
  { id: "1120s", label: "Form 1120-S" },
  { id: "1065", label: "Form 1065" },
];

function renderActiveReturnBody(
  props: TaxFormsWorkspaceBodyProps,
): ReactElement {
  if (props.activeFormId === "1120s") {
    return (
      <Form1120SPanel
        taxYear={props.taxYear}
        onFlowK1To1040={props.onFlowK1To1040}
      />
    );
  }
  if (props.activeFormId === "1065") {
    return (
      <Form1065Panel
        taxYear={props.taxYear}
        onFlowK1To1040={props.onFlowK1To1040}
      />
    );
  }
  const activeSheet =
    props.sheets.find((sheet) => sheet.id === props.activeFormId) ??
    props.sheets[0];
  const activeLine =
    activeSheet?.lines.find((line) => line.id === props.selectedLineId) ??
    activeSheet?.lines[0];

  return (
    <div className="forms-workspace-grid">
      {activeSheet !== undefined && (
        <TaxFormSheet
          sheet={activeSheet}
          selectedLineId={activeLine?.id ?? ""}
          judgmentCalls={props.judgmentCalls}
          callResolutions={props.callResolutions}
          onSelectLine={props.onSelectLine}
          onResolveCall={props.onResolveCall}
        />
      )}
      {activeLine !== undefined && (
        <LineProofPanel line={activeLine} onJumpToLine={props.onSelectSheet} />
      )}
    </div>
  );
}

/** Renders Form 1040 / Schedule C / Form 1120-S / Form 1065 switcher, form lines, K-1s, and proof drawer. */
export function TaxFormsWorkspaceBody(
  props: TaxFormsWorkspaceBodyProps,
): ReactElement {
  return (
    <>
      <div className="row-between">
        <div className="pills" role="tablist" aria-label="Tax form">
          {props.sheets.map((sheet) => (
            <button
              key={sheet.id}
              type="button"
              role="tab"
              aria-selected={props.activeFormId === sheet.id}
              className={`pill-btn${props.activeFormId === sheet.id ? " active" : ""}`}
              onClick={() => {
                props.onSelectSheet(sheet.id, sheet.lines[0]?.id);
              }}
            >
              {sheet.formNumber}
            </button>
          ))}
          {ENTITY_TABS.map((entityTab) => (
            <button
              key={entityTab.id}
              type="button"
              role="tab"
              aria-selected={props.activeFormId === entityTab.id}
              className={`pill-btn${props.activeFormId === entityTab.id ? " active" : ""}`}
              onClick={() => {
                props.onSelectSheet(entityTab.id);
              }}
            >
              {entityTab.label}
            </button>
          ))}
        </div>

        <div className="prep-checklist">
          <span className="pill status-ok">✓ Sources linked</span>
          <span
            className={`pill ${props.isBalanced ? "status-ok" : "status-warn"}`}
          >
            {props.isBalanced ? "✓ Totals balanced" : "⚠ Out of balance"}
          </span>
          {props.overrideLabel !== null && (
            <span className="pill status-warn">{props.overrideLabel}</span>
          )}
        </div>
      </div>

      {renderActiveReturnBody(props)}
    </>
  );
}
