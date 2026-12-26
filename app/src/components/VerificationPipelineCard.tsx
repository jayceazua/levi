import type { ReactElement } from "react";

import { PIPELINE_LAYERS, type PipelineLayerSpec } from "../data/verification";
import { SectionCard } from "./SectionCard";
import { StatusPill } from "./StatusPill";

function rowClassName(tone: PipelineLayerSpec["rowTone"]): string {
  if (tone === "ok") {
    return "check-row check-ok";
  }
  if (tone === "warn") {
    return "check-row check-warn";
  }
  return "check-row";
}

/** Data-driven overview of Levi's 4-layer anti-hallucination pipeline. */
export function VerificationPipelineCard(): ReactElement {
  return (
    <SectionCard
      id="verify-heading"
      title="How Accuracy Checks Work"
      description="Exact tax math first, AI model checks second, official IRS source verification and a second-pass review on anything questionable."
      badge={<span className="pill">Private · No Servers</span>}
    >
      <div className="stack-sm">
        {PIPELINE_LAYERS.map((layer) => (
          <div key={layer.id} className={rowClassName(layer.rowTone)}>
            <div className="flag-row-body">
              <strong>{layer.title}</strong>
              <p className="muted">{layer.description}</p>
            </div>
            <StatusPill tone={layer.statusTone} label={layer.statusLabel} />
          </div>
        ))}
      </div>

      <div className="notice">
        <strong>Privacy default:</strong> Paid zero-training API tiers or local
        models only. Free cloud tiers that log inputs for training are blocked
        by default unless you explicitly opt in.
      </div>
    </SectionCard>
  );
}
