import { type ReactElement, useState } from "react";

import {
  LANDING_RSI_STEPS,
  resolveSignalBarsForNode,
} from "../data/landingRsi";
import type { AppTab } from "../types/levi";
import { LandingTaxMapPreview } from "./LandingTaxMapPreview";

export interface LandingRsiSpotlightProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Plain-English spotlight explaining Levi's Recursive Self-Improvement (RSI), Knowledge Graph, and Super Learner. */
export function LandingRsiSpotlight({
  onOpenDemo,
}: LandingRsiSpotlightProps): ReactElement {
  const [selectedNodeId, setSelectedNodeId] = useState("cloud");
  const signalBars = resolveSignalBarsForNode(selectedNodeId);

  const handleOpenKnowledgeDemo = (): void => {
    onOpenDemo("knowledge");
  };

  return (
    <section
      id="knowledge-graph"
      className="landing-section"
      aria-labelledby="rsi-spotlight-heading"
    >
      <div className="landing-section-head centered">
        <span className="landing-rsi-eyebrow">
          Tax RSI, Knowledge Graph &amp; Super Learner
        </span>
        <h2 id="rsi-spotlight-heading">
          Recursive Self-Improvement that stays on your device
        </h2>
        <p>
          Other tax apps forget your fixes or lock them inside a hosted model.
          Levi runs Recursive Self-Improvement locally: each fix updates your
          knowledge graph, passes regression checks, and sharpens your local
          Super Learner across any model you pick.
        </p>
      </div>

      <div className="landing-rsi-grid">
        <div className="landing-rsi-pillars">
          {LANDING_RSI_STEPS.map((item) => (
            <article key={item.step} className="landing-rsi-pillar">
              <span className="landing-rsi-pillar-badge">{item.step}</span>
              <h3>{item.title}</h3>
              <p>{item.summary}</p>
            </article>
          ))}
        </div>

        <aside
          className="landing-rsi-card"
          aria-label="Interactive Tax RSI Knowledge Graph and Super Learner preview"
        >
          <div className="landing-mock-header">
            <strong>Tax RSI Knowledge Graph</strong>
            <span>Click any node to inspect</span>
          </div>

          <LandingTaxMapPreview
            selectedId={selectedNodeId}
            onSelectId={setSelectedNodeId}
          />

          <div className="landing-rsi-weights-box">
            <div className="row-between">
              <strong>Example Super Learner decision</strong>
              <span className="mono-sm muted">
                Updates per node · 1-click undo
              </span>
            </div>
            <div className="rsi-weights">
              {signalBars.map((signal) => (
                <div key={signal.label} className="rsi-weight-row">
                  <div className="row-between">
                    <span>{signal.label}</span>
                    <span className="mono-sm muted">
                      {String(signal.percent)}% · {signal.role}
                    </span>
                  </div>
                  <div className="rsi-weight-track">
                    <div
                      className="rsi-weight-fill"
                      style={{ width: `${String(signal.percent)}%` }}
                    />
                  </div>
                </div>
              ))}
            </div>
          </div>

          <button
            type="button"
            className="btn-primary"
            onClick={handleOpenKnowledgeDemo}
          >
            Try Tax RSI &amp; Knowledge Graph →
          </button>
        </aside>
      </div>
    </section>
  );
}
