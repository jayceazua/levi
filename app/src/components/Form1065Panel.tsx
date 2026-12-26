import { type ReactElement, useMemo, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import { evaluateForm1065Ipc } from "../lib/ipc";
import {
  computeForm1065Local,
  formatEntityUsd,
} from "../lib/passthroughEngine";
import { buildForm1065Input } from "../lib/passthroughInputs";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { K1TransferPayload } from "../types/passthrough";
import { EntityKvBox, EntityNumberField } from "./EntityFormFields";

export interface Form1065PanelProps {
  readonly taxYear: number;
  readonly onFlowK1To1040: (payload: K1TransferPayload) => void;
}

/** Interactive Form 1065 (Partnership / Multi-Member LLC) workspace backed by Rust IPC. */
export function Form1065Panel({
  taxYear,
  onFlowK1To1040,
}: Form1065PanelProps): ReactElement {
  const sampleMode = isSamplePreviewMode();
  const [entityName, setEntityName] = useState(
    sampleMode ? "Ridge Ventures LLC" : "",
  );
  const [grossReceipts, setGrossReceipts] = useState(sampleMode ? 300_000 : 0);
  const [otherDeductions, setOtherDeductions] = useState(
    sampleMode ? 120_000 : 0,
  );
  const [managingPct, setManagingPct] = useState(sampleMode ? 60 : 50);
  const [guaranteedPayment, setGuaranteedPayment] = useState(
    sampleMode ? 40_000 : 0,
  );
  const [managingDist, setManagingDist] = useState(sampleMode ? 30_000 : 0);

  const input = useMemo(
    () =>
      buildForm1065Input({
        taxYear,
        entityName,
        grossReceipts,
        otherDeductions,
        managingPct,
        guaranteedPayment,
        managingDist,
        sampleMode,
      }),
    [
      taxYear,
      entityName,
      grossReceipts,
      otherDeductions,
      managingPct,
      guaranteedPayment,
      managingDist,
      sampleMode,
    ],
  );
  const localResult = useMemo(() => computeForm1065Local(input), [input]);
  const { data: result } = useTauriQuery({
    enabled: true,
    fallback: localResult,
    dependencies: [input],
    query: () => evaluateForm1065Ipc(input),
  });

  const managingK1 = result.partner_k1s[0];

  return (
    <div
      className="entity-return-stack"
      role="region"
      aria-label="Form 1065 Partnership Return"
    >
      <div className="entity-inputs-grid">
        <label className="entity-field">
          <span>Partnership / LLC Name</span>
          <input
            type="text"
            value={entityName}
            placeholder="e.g. Summit Partners LLC"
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
          label="Other Deductions"
          value={otherDeductions}
          onChange={setOtherDeductions}
        />
        <EntityNumberField
          label="Managing Partner Share (%)"
          value={managingPct}
          max={100}
          onChange={setManagingPct}
        />
        <EntityNumberField
          label="Guaranteed Payment (§707c)"
          value={guaranteedPayment}
          onChange={setGuaranteedPayment}
        />
        <EntityNumberField
          label="Managing Distributions"
          value={managingDist}
          onChange={setManagingDist}
        />
      </div>

      <div className="entity-k1-card">
        <div className="row-between">
          <strong>Form 1065 Page 1 Summary ({taxYear})</strong>
          <span className="pill">IRC §702 · §704(b) · §707(c)</span>
        </div>
        <div className="entity-kv-grid">
          <EntityKvBox
            label="Line 10 · Guaranteed Payments"
            value={formatEntityUsd(result.total_guaranteed_payments)}
          />
          <EntityKvBox
            label="Line 23 · Ordinary Business Income"
            value={formatEntityUsd(result.ordinary_business_income)}
          />
        </div>
      </div>

      <div className="entity-two-col">
        {result.partner_k1s.map((partner, idx) => (
          <div key={partner.name} className="entity-k1-card">
            <div className="row-between">
              <strong>{partner.name}</strong>
              <span className="pill">{String(partner.profit_pct)}% Share</span>
            </div>
            <div className="entity-kv-grid">
              <EntityKvBox
                label="K-1 Box 1 · Ordinary Income"
                value={formatEntityUsd(partner.box1_ordinary_income)}
              />
              <EntityKvBox
                label="K-1 Box 4c · Guaranteed Pmts"
                value={formatEntityUsd(partner.box4c_guaranteed_payments)}
              />
              <EntityKvBox
                label="K-1 Box 14A · SE Earnings"
                value={formatEntityUsd(partner.box14a_self_employment_earnings)}
              />
              <EntityKvBox
                label="Item L · Ending Capital"
                value={formatEntityUsd(partner.ending_capital)}
              />
            </div>
            {idx === 0 && managingK1 !== undefined && (
              <button
                type="button"
                className="btn-primary"
                onClick={() => {
                  onFlowK1To1040({
                    entityName: entityName.trim() || "Partnership LLC",
                    sourceForm: "1065",
                    box1Amount: managingK1.box1_ordinary_income,
                    guaranteedPayment: managingK1.box4c_guaranteed_payments,
                  });
                }}
              >
                Flow Managing K-1 → Form 1040 Line 8
              </button>
            )}
          </div>
        ))}
      </div>

      {result.alerts.map((alert) => (
        <div key={alert} className="entity-alert-box">
          {alert}
        </div>
      ))}
    </div>
  );
}
