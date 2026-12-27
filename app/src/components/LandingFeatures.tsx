import type { ReactElement } from "react";

import { COMPARISON_ROWS, LANDING_FEATURES } from "../data/landing";
import type { AppTab } from "../types/levi";

export interface LandingFeaturesProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Focused 4-card feature overview and factual side-by-side comparison table. */
export function LandingFeatures({
  onOpenDemo,
}: LandingFeaturesProps): ReactElement {
  return (
    <>
      <section
        id="features"
        className="landing-section"
        aria-labelledby="features-heading"
      >
        <div className="landing-section-head centered">
          <span className="landing-eyebrow">Features</span>
          <h2 id="features-heading">Built for real tax prep on your machine</h2>
          <p>
            Reconcile statements, prepare federal forms, save your own tax
            rules, and export a cited binder for free filing or your CPA.
          </p>
        </div>

        <div className="landing-feature-grid">
          {LANDING_FEATURES.map((feature) => (
            <article key={feature.id} className="landing-feature-card">
              <div className="stack-xs">
                <span className="landing-pillar-label">{feature.label}</span>
                <h3>{feature.title}</h3>
                <p>{feature.description}</p>
              </div>
              <div>
                <button
                  type="button"
                  className="landing-feature-link"
                  onClick={() => {
                    onOpenDemo(feature.targetTab);
                  }}
                >
                  {feature.ctaLabel} →
                </button>
              </div>
            </article>
          ))}
        </div>
      </section>

      <section
        id="compare"
        className="landing-section"
        aria-labelledby="compare-heading"
      >
        <div className="landing-section-head centered">
          <span className="landing-eyebrow">Compare</span>
          <h2 id="compare-heading">How Levi compares</h2>
          <p>How Levi stacks up against Blue J, TurboTax, and TaxGPT.</p>
        </div>

        <div className="landing-table-wrap">
          <table className="landing-table">
            <thead>
              <tr>
                <th>What matters</th>
                <th className="col-levi">levi</th>
                <th>Blue J</th>
                <th>TurboTax</th>
                <th>TaxGPT</th>
              </tr>
            </thead>
            <tbody>
              {COMPARISON_ROWS.map((row) => (
                <tr key={row.capability}>
                  <td>{row.capability}</td>
                  <td className="landing-col-levi">{row.levi}</td>
                  <td>{row.blueJ}</td>
                  <td>{row.turboTax}</td>
                  <td>{row.taxGpt}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </>
  );
}
