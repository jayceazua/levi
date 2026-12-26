import { type ReactElement, useState } from "react";

import {
  COMPARISON_ROWS,
  SHOWCASE_TABS,
  type ShowcaseTabItem,
} from "../data/landing";
import type { AppTab } from "../types/levi";

export interface LandingFeaturesProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Interactive 4-tab product showcase and honest side-by-side comparison table. */
export function LandingFeatures({
  onOpenDemo,
}: LandingFeaturesProps): ReactElement {
  const [activeTabId, setActiveTabId] =
    useState<ShowcaseTabItem["id"]>("firstpass");
  const activeTab =
    SHOWCASE_TABS.find((tabItem) => tabItem.id === activeTabId) ??
    SHOWCASE_TABS[0];

  return (
    <>
      <section
        id="showcase"
        className="landing-section"
        aria-labelledby="showcase-heading"
      >
        <div className="landing-section-head centered">
          <h2 id="showcase-heading">Review, compare, and cite every line</h2>
          <p>
            Check what needs attention, spot changes from prior returns, and
            look up IRS rules offline before exporting your filing binder.
          </p>
        </div>

        <div
          className="landing-tab-track"
          role="tablist"
          aria-label="Product features"
        >
          {SHOWCASE_TABS.map((tabItem) => (
            <button
              key={tabItem.id}
              type="button"
              role="tab"
              aria-selected={activeTabId === tabItem.id}
              className={`landing-tab-btn${activeTabId === tabItem.id ? " active" : ""}`}
              onClick={() => {
                setActiveTabId(tabItem.id);
              }}
            >
              {tabItem.tabLabel}
            </button>
          ))}
        </div>

        {activeTab !== undefined && (
          <div className="landing-showcase-grid" role="tabpanel">
            <div className="landing-showcase-copy">
              <div>
                <h3>{activeTab.heading}</h3>
                <p>{activeTab.description}</p>
                <ul className="landing-checklist">
                  {activeTab.bullets.map((bullet) => (
                    <li key={bullet}>{bullet}</li>
                  ))}
                </ul>
              </div>
              <div>
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => {
                    onOpenDemo(activeTab.targetTab);
                  }}
                >
                  {activeTab.ctaLabel} →
                </button>
              </div>
            </div>

            <div className="landing-showcase-visual">
              <div className="landing-mock-header">
                <strong>{activeTab.previewTitle}</strong>
                <span>{activeTab.previewMeta}</span>
              </div>
              {activeTab.previewRows.map((row) => (
                <div key={row.title} className="landing-mock-row">
                  <div>
                    <strong>{row.title}</strong>
                    <span className="muted">{row.meta}</span>
                  </div>
                  <span className={`landing-mock-tag tone-${row.tone}`}>
                    {row.tag}
                  </span>
                </div>
              ))}
            </div>
          </div>
        )}
      </section>

      <section
        id="compare-platforms"
        className="landing-section"
        aria-labelledby="compare-heading"
      >
        <div className="landing-section-head centered">
          <h2 id="compare-heading">How Levi compares</h2>
          <p>
            A plain comparison of where Levi gives you local control and where
            cloud services handle direct IRS e-filing.
          </p>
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
