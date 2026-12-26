import { type ReactElement, useState } from "react";

import { STANDARD_NEXUS_RULES } from "../data/salesTax";
import type { SalesOrderPayload } from "../lib/ipc";

export interface SalesTaxOrderFormProps {
  readonly hasOrders: boolean;
  readonly onAddOrder: (order: SalesOrderPayload) => void;
  readonly onClearOrders: () => void;
}

/** Form for adding direct or marketplace rolling 12-month state sales totals. */
export function SalesTaxOrderForm({
  hasOrders,
  onAddOrder,
  onClearOrders,
}: SalesTaxOrderFormProps): ReactElement {
  const [stateCode, setStateCode] = useState("CA");
  const [channel, setChannel] = useState<"direct" | "marketplace_facilitator">(
    "direct",
  );
  const [subtotalInput, setSubtotalInput] = useState("25000");
  const [taxInput, setTaxInput] = useState("2000");

  const handleAdd = (): void => {
    const subtotal = Math.max(0, Number(subtotalInput) || 0);
    const tax =
      channel === "marketplace_facilitator"
        ? 0
        : Math.max(0, Number(taxInput) || 0);
    if (subtotal <= 0) {
      return;
    }
    onAddOrder({
      state: stateCode,
      subtotal: subtotal.toFixed(2),
      tax_collected: tax.toFixed(2),
      channel,
    });
  };

  return (
    <div className="preview-box stack-sm">
      <strong>Add State Sales Summary</strong>
      <div className="grid-4">
        <label className="field">
          <span className="muted">State</span>
          <select
            aria-label="Sales tax state"
            value={stateCode}
            onChange={(event) => {
              setStateCode(event.target.value);
            }}
          >
            {STANDARD_NEXUS_RULES.map((rule) => (
              <option key={rule.state} value={rule.state}>
                {rule.state}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span className="muted">Channel</span>
          <select
            aria-label="Sales channel"
            value={channel}
            onChange={(event) => {
              setChannel(
                event.target.value === "marketplace_facilitator"
                  ? "marketplace_facilitator"
                  : "direct",
              );
            }}
          >
            <option value="direct">Direct (You Remit)</option>
            <option value="marketplace_facilitator">
              Marketplace (Amazon / Etsy)
            </option>
          </select>
        </label>
        <label className="field">
          <span className="muted">Gross Sales ($)</span>
          <input
            type="number"
            min={0}
            value={subtotalInput}
            onChange={(event) => {
              setSubtotalInput(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Tax Collected ($)</span>
          <input
            type="number"
            min={0}
            disabled={channel === "marketplace_facilitator"}
            value={channel === "marketplace_facilitator" ? "0" : taxInput}
            onChange={(event) => {
              setTaxInput(event.target.value);
            }}
          />
        </label>
      </div>
      <div className="pills">
        <button type="button" className="btn-primary" onClick={handleAdd}>
          Add State Sales Entry
        </button>
        {hasOrders && (
          <button type="button" className="btn-ghost" onClick={onClearOrders}>
            Clear Entries
          </button>
        )}
      </div>
    </div>
  );
}
