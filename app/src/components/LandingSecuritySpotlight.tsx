import type { ReactElement } from "react";

import { LANDING_SECURITY_STEPS } from "../data/landingSecurity";

/** Plain-English overview of how Levi keeps sensitive tax files private on your machine. */
export function LandingSecuritySpotlight(): ReactElement {
  return (
    <section
      id="privacy"
      className="landing-section"
      aria-labelledby="privacy-heading"
    >
      <div className="landing-section-head centered">
        <span className="landing-eyebrow">Privacy</span>
        <h2 id="privacy-heading">Your tax records never leave your device</h2>
        <p>
          Tax files hold your SSNs, W-2s, and bank history. Levi has no cloud
          servers or accounts, so your records stay on your computer.
        </p>
      </div>

      <div className="landing-security-grid">
        {LANDING_SECURITY_STEPS.map((item) => (
          <article key={item.label} className="landing-pillar-card">
            <span className="landing-pillar-label">{item.label}</span>
            <h3>{item.title}</h3>
            <p>{item.summary}</p>
            <span className="landing-security-proof">{item.note}</span>
          </article>
        ))}
      </div>
    </section>
  );
}
