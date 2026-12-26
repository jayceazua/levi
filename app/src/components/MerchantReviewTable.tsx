import type { ReactElement } from "react";

import { formatCents } from "../data/workspace";
import type { AuditTier, DemoMerchant } from "../types/levi";

export const AUDIT_TIER_OPTIONS: readonly {
  readonly id: AuditTier;
  readonly label: string;
}[] = [
  { id: "tier_a_conservative", label: "Tier A (Conservative)" },
  { id: "tier_b_expanded", label: "Tier B (Expanded)" },
  { id: "needs_receipt", label: "Needs Receipt" },
  { id: "personal", label: "Personal" },
];

export interface MerchantReviewTableProps {
  readonly merchants: readonly DemoMerchant[];
  readonly onTierChange: (merchantId: number, tier: AuditTier) => void;
  readonly onInspectProof: (merchant: DemoMerchant) => void;
}

/** Grouped merchant table allowing inline audit-tier overrides and proof inspection. */
export function MerchantReviewTable({
  merchants,
  onTierChange,
  onInspectProof,
}: MerchantReviewTableProps): ReactElement {
  function handleTierSelect(merchantId: number, rawTierValue: string): void {
    const matchedTier = AUDIT_TIER_OPTIONS.find(
      (tierOption) => tierOption.id === rawTierValue,
    );
    if (matchedTier) {
      onTierChange(merchantId, matchedTier.id);
    }
  }

  return (
    <div className="table-wrap">
      <table className="data-table">
        <thead>
          <tr>
            <th>Merchant (Grouped)</th>
            <th>Schedule C Line</th>
            <th className="num">Amount</th>
            <th>Audit Tier</th>
            <th className="num">Proof</th>
          </tr>
        </thead>
        <tbody>
          {merchants.map((merchant) => (
            <tr key={merchant.id}>
              <td>
                <strong>{merchant.name}</strong>
                <div className="muted">
                  {merchant.transactions}{" "}
                  {merchant.transactions === 1 ? "transaction" : "transactions"}
                </div>
              </td>
              <td>{merchant.line}</td>
              <td className="num mono-sm">
                {formatCents(merchant.amountCents)}
              </td>
              <td>
                <select
                  aria-label={`Audit tier for ${merchant.name}`}
                  className="select-sm"
                  value={merchant.tier}
                  onChange={(event) => {
                    handleTierSelect(merchant.id, event.target.value);
                  }}
                >
                  {AUDIT_TIER_OPTIONS.map((tierOption) => (
                    <option key={tierOption.id} value={tierOption.id}>
                      {tierOption.label}
                    </option>
                  ))}
                </select>
              </td>
              <td className="num">
                <button
                  type="button"
                  className="pill-btn"
                  onClick={() => {
                    onInspectProof(merchant);
                  }}
                >
                  Cite
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
