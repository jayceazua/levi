import type { ReactElement } from "react";

import type { TaxFormId } from "../data/taxFormsPreview";

export interface EmptyTaxFormsStateProps {
  readonly taxYear: number;
  readonly activeFormId: TaxFormId;
  readonly overrideLabel: string | null;
  readonly onSelectEntityForm: (formId: TaxFormId) => void;
}

const CLEAN_FORM_TABS: readonly {
  readonly id: TaxFormId;
  readonly label: string;
}[] = [
  { id: "1040", label: "Form 1040" },
  { id: "schedule_c", label: "Schedule C" },
  { id: "1120s", label: "Form 1120-S" },
  { id: "1065", label: "Form 1065" },
];

/** Empty state shown on clean-slate workspaces before documents or entity worksheets are opened. */
export function EmptyTaxFormsState({
  taxYear,
  activeFormId,
  overrideLabel,
  onSelectEntityForm,
}: EmptyTaxFormsStateProps): ReactElement {
  return (
    <>
      <div className="row-between">
        <div className="pills" role="tablist" aria-label="Tax form">
          {CLEAN_FORM_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={activeFormId === tab.id}
              className={`pill-btn${activeFormId === tab.id ? " active" : ""}`}
              onClick={() => {
                onSelectEntityForm(tab.id);
              }}
            >
              {tab.label}
            </button>
          ))}
        </div>
        {overrideLabel !== null && (
          <span className="pill status-warn">
            Active Override: {overrideLabel}
          </span>
        )}
      </div>
      <div className="empty-state-box">
        <strong>No {taxYear} tax forms populated yet</strong>
        <p className="muted">
          Drop W-2s, Consolidated 1099s, K-1s, or receipts above, import bank
          statements in Account Ledger, or switch to Form 1120-S / Form 1065.
        </p>
        <div className="prep-checklist">
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              onSelectEntityForm("1120s");
            }}
          >
            Prepare Form 1120-S
          </button>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              onSelectEntityForm("1065");
            }}
          >
            Prepare Form 1065
          </button>
        </div>
      </div>
    </>
  );
}
