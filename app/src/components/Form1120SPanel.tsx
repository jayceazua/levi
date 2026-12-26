import { type ReactElement, useMemo, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import { evaluateForm1120SIpc } from "../lib/ipc";
import {
  computeForm1120SLocal,
  formatEntityUsd,
} from "../lib/passthroughEngine";
import { buildForm1120SInput } from "../lib/passthroughInputs";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { K1TransferPayload } from "../types/passthrough";
import { EntityKvBox, EntityNumberField } from "./EntityFormFields";

export interface Form1120SPanelProps {
  readonly taxYear: number;
  readonly onFlowK1To1040: (payload: K1TransferPayload) => void;
}

/** Interactive Form 1120-S (S-Corp) workspace backed by Rust IPC on desktop and clean-slate defaults. */
export function Form1120SPanel({
  taxYear,
  onFlowK1To1040,
}: Form1120SPanelProps): ReactElement {
  const sampleMode = isSamplePreviewMode();
  const [entityName, setEntityName] = useState(
    sampleMode ? "Northwind Advisory Inc." : "",
  );
  const [grossReceipts, setGrossReceipts] = useState(sampleMode ? 240_000 : 0);
  const [officerComp, setOfficerComp] = useState(sampleMode ? 80_000 : 0);
  const [otherDeductions, setOtherDeductions] = useState(
    sampleMode ? 30_000 : 0,
  );
  const [distributions, setDistributions] = useState(sampleMode ? 60_000 : 0);
  const [beginningBasis, setBeginningBasis] = useState(sampleMode ? 20_000 : 0);
  const [beginningAaa, setBeginningAaa] = useState(sampleMode ? 25_000 : 0);

  const input = useMemo(
    () =>
      buildForm1120SInput({
        taxYear,
        entityName,
        grossReceipts,
        officerComp,
        otherDeductions,
        distributions,
        beginningBasis,
        beginningAaa,
      }),
    [
      taxYear,
      entityName,
      grossReceipts,
      officerComp,
      otherDeductions,
      distributions,
      beginningBasis,
      beginningAaa,
    ],
  );
  const localResult = useMemo(() => computeForm1120SLocal(input), [input]);
  const { data: result } = useTauriQuery({
    enabled: true,
    fallback: localResult,
    dependencies: [input],
    query: () => evaluateForm1120SIpc(input),
  });

  const ownerK1 = result.shareholder_k1s[0];
  const compBoxClass =
    result.reasonable_comp_status === "ok"
      ? "entity-ok-box"
      : "entity-alert-box";

  return (
    <div
      className="entity-return-stack"
      role="region"
      aria-label="Form 1120-S S-Corporation Return"
    >
      <div className="entity-inputs-grid">
        <label className="entity-field">
          <span>S-Corp Entity Name</span>
          <input
            type="text"
            value={entityName}
            placeholder="e.g. Acme Advisory Inc."
            onChange={(event) => {
              setEntityName(event.target.value);
            }}
          />
        </label>
        <EntityNumberField
          label="Gross Receipts (Line 1c)"
          value={grossReceipts}
          onChange={setGrossReceipts}
        />
        <EntityNumberField
          label="Officer W-2 Salary (Line 7)"
          value={officerComp}
          onChange={setOfficerComp}
        />
        <EntityNumberField
          label="Other Deductions (Line 20)"
          value={otherDeductions}
          onChange={setOtherDeductions}
        />
        <EntityNumberField
          label="Distributions (Box 16D)"
          value={distributions}
          onChange={setDistributions}
        />
        <EntityNumberField
          label="Beginning Stock Basis"
          value={beginningBasis}
          onChange={setBeginningBasis}
        />
        <EntityNumberField
          label="Beginning AAA (Sch M-2)"
          value={beginningAaa}
          onChange={setBeginningAaa}
        />
      </div>

      <div className="entity-two-col">
        <div className="entity-k1-card">
          <div className="row-between">
            <strong>Form 1120-S Page 1 &amp; Schedule M-2 ({taxYear})</strong>
            <span className="pill">IRC §1363 · §1366</span>
          </div>
          <div className="entity-kv-grid">
            <EntityKvBox
              label="Line 3 · Gross Profit"
              value={formatEntityUsd(result.gross_profit)}
            />
            <EntityKvBox
              label="Line 7 · Officer Comp (W-2)"
              value={formatEntityUsd(result.officer_compensation)}
            />
            <EntityKvBox
              label="Line 22 · Ordinary Income"
              value={formatEntityUsd(result.ordinary_business_income)}
            />
            <EntityKvBox
              label="Schedule M-2 · Ending AAA"
              value={formatEntityUsd(result.ending_aaa)}
            />
          </div>
          <div className={compBoxClass}>{result.reasonable_comp_note}</div>
          <EntityKvBox
            label="Schedule C vs. S-Corp Est. Payroll Tax Savings"
            value={formatEntityUsd(
              result.scorp_comparison.estimated_payroll_tax_savings,
            )}
            note={result.scorp_comparison.summary_note}
          />
        </div>

        {ownerK1 !== undefined && (
          <div className="entity-k1-card">
            <div className="row-between">
              <strong>Schedule K-1 &amp; Form 7203 Stock Basis</strong>
              <span className="pill status-ok">
                {String(ownerK1.ownership_pct)}% Owner
              </span>
            </div>
            <div className="entity-kv-grid">
              <EntityKvBox
                label="K-1 Box 1 · Ordinary Income"
                value={formatEntityUsd(ownerK1.box1_ordinary_income)}
              />
              <EntityKvBox
                label="K-1 Box 16D · Distributions"
                value={formatEntityUsd(ownerK1.box16d_distributions)}
              />
              <EntityKvBox
                label="K-1 Box 17A · §199A QBI"
                value={formatEntityUsd(ownerK1.box17a_qbi_income)}
              />
              <EntityKvBox
                label="Form 7203 · Ending Stock Basis"
                value={formatEntityUsd(ownerK1.ending_stock_basis)}
              />
            </div>
            {result.alerts.map((alert) => (
              <div key={alert} className="entity-alert-box">
                {alert}
              </div>
            ))}
            <button
              type="button"
              className="btn-primary"
              onClick={() => {
                onFlowK1To1040({
                  entityName: entityName.trim() || "S-Corporation",
                  sourceForm: "1120-S",
                  box1Amount: ownerK1.box1_ordinary_income,
                });
              }}
            >
              Flow K-1 Box 1 → Form 1040 Line 8
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
