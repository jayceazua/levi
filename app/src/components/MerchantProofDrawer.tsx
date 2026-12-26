import type { ReactElement } from "react";

import type { DemoMerchant } from "../types/levi";

export interface MerchantProofDrawerProps {
  readonly merchant: DemoMerchant;
  readonly onClose: () => void;
}

/** Citation drawer displaying source provenance and notes for one grouped merchant. */
export function MerchantProofDrawer({
  merchant,
  onClose,
}: MerchantProofDrawerProps): ReactElement {
  return (
    <div className="preview-box">
      <div className="row-between">
        <strong>{merchant.name}</strong>
        <button type="button" className="pill-btn" onClick={onClose}>
          Close ✕
        </button>
      </div>
      <code className="mono-sm">{merchant.source}</code>
      <p className="muted">{merchant.note}</p>
    </div>
  );
}
