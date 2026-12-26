import type { ReactElement } from "react";

import { PREVIEW_SHORTCUTS } from "../data/landing";
import type { AppTab } from "../types/levi";

export interface LandingHeroProps {
  readonly taxYear: number;
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Plain-English hero with direct demo entry and interactive workspace shortcuts. */
export function LandingHero({
  taxYear,
  onOpenDemo,
}: LandingHeroProps): ReactElement {
  const handleOpenDemo = (): void => {
    onOpenDemo("overview");
  };

  return (
    <section className="landing-hero" aria-labelledby="landing-hero-title">
      <div className="landing-hero-copy">
        <h1 id="landing-hero-title" className="landing-title">
          Private tax prep in a folder you own
        </h1>
        <p className="landing-lead">
          Drop W-2s, Consolidated 1099s, K-1s, and bank statements into a local
          folder on your computer. Levi checks bank totals to the cent, prepares
          Form 1040, Schedule C, and 1120-S / 1065 K-1 worksheets, and learns
          your rules locally through a self-improving knowledge graph (Tax RSI).
        </p>
        <div className="landing-cta-row">
          <button
            type="button"
            className="btn-primary landing-btn-lg"
            onClick={handleOpenDemo}
          >
            Open workspace
          </button>
          <a className="btn-secondary landing-btn-lg" href="#download">
            Private pilot &amp; platforms
          </a>
        </div>
      </div>

      <aside className="landing-preview-card" aria-label="Workspace shortcuts">
        <div className="landing-preview-head">
          <strong>Clean-Slate Workspace</strong>
          <span className="muted">Zero mock data · TY {String(taxYear)}</span>
        </div>

        <div className="landing-shortcut-list">
          {PREVIEW_SHORTCUTS.map((shortcut) => (
            <button
              key={shortcut.tab}
              type="button"
              className="landing-shortcut-btn"
              onClick={() => {
                onOpenDemo(shortcut.tab);
              }}
            >
              <span>
                <strong>{shortcut.label}</strong>
                <span className="landing-shortcut-meta">{shortcut.meta}</span>
              </span>
              <span className="landing-shortcut-arrow" aria-hidden="true">
                →
              </span>
            </button>
          ))}
        </div>
      </aside>
    </section>
  );
}
