import type { ReactElement } from "react";

import type { AppTab } from "../types/levi";

export interface LandingHeroProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Focused plain-English hero with direct desktop download and web workspace entry. */
export function LandingHero({ onOpenDemo }: LandingHeroProps): ReactElement {
  const handleOpenWorkspace = (): void => {
    onOpenDemo("overview");
  };

  return (
    <section className="landing-hero" aria-labelledby="landing-hero-title">
      <div className="landing-hero-copy">
        <h1 id="landing-hero-title" className="landing-title">
          Private tax prep in a folder you own
        </h1>
        <p className="landing-lead">
          Drop in your W-2s, 1099s, K-1s, and bank statements. Levi reconciles
          your books to the penny, prepares Form 1040, Schedule C, 1120-S, and
          1065 worksheets, and runs locally on your computer.
        </p>
        <div className="landing-cta-row centered">
          <a className="btn-primary landing-btn-lg" href="#download">
            Download desktop app
          </a>
          <button
            type="button"
            className="btn-secondary landing-btn-lg"
            onClick={handleOpenWorkspace}
          >
            Open web workspace
          </button>
        </div>
        <p className="landing-meta-note">
          Free · macOS, Windows &amp; Linux · No account required
        </p>
      </div>
    </section>
  );
}
