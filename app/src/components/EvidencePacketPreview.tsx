import type { ReactElement } from "react";

import type { DemoEvidenceCase } from "../data/verification";
import { humanizeIdentifier } from "../lib/formatLabels";

export interface EvidencePacketPreviewProps {
  readonly item: DemoEvidenceCase;
}

/** Compact metadata preview for a ChainOfEvidence synthetic test case. */
export function EvidencePacketPreview({
  item,
}: EvidencePacketPreviewProps): ReactElement {
  return (
    <div className="preview-box">
      <div className="pills">
        <span className="pill">
          Status: {humanizeIdentifier(item.packet.law_status)}
        </span>
        <span className="pill">TY {item.packet.tax_year}</span>
        <span className="pill">
          Source match:{" "}
          {String(
            Math.round(item.packet.decision_scores.entailment_yes_prob * 100),
          )}
          %
        </span>
      </div>
      <strong>{item.packet.claim}</strong>
      <span className="muted">{item.trapNote}</span>
    </div>
  );
}
