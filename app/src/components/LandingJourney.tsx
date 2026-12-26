import type { ReactElement } from "react";

import { JOURNEY_STEPS } from "../data/landing";
import type { AppTab } from "../types/levi";

export interface LandingJourneyProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Spacious editorial 5-step walkthrough showing how a filer starts clean and exports a binder. */
export function LandingJourney({
  onOpenDemo,
}: LandingJourneyProps): ReactElement {
  return (
    <section
      id="onboarding-journey"
      className="landing-section"
      aria-labelledby="journey-heading"
    >
      <div className="landing-section-head">
        <h2 id="journey-heading">How you get from bank statements to filing</h2>
        <p>
          Five clear steps from a blank folder to a verified, citation-backed
          filing binder on your own computer.
        </p>
      </div>

      <div className="landing-journey-list">
        {JOURNEY_STEPS.map((step) => (
          <article key={step.number} className="landing-journey-row">
            <span className="landing-step-num">{step.number}</span>
            <h3>{step.title}</h3>
            <p className="landing-step-detail-col">
              {step.summary} {step.detail}
            </p>
            <button
              type="button"
              className="landing-step-link"
              onClick={() => {
                onOpenDemo(step.targetTab);
              }}
            >
              Preview →
            </button>
          </article>
        ))}
      </div>
    </section>
  );
}
