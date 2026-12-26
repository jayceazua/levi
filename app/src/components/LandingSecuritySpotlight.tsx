import type { ReactElement } from "react";

import {
  LANDING_PRIVACY_TIERS,
  LANDING_SECURITY_STEPS,
} from "../data/landingSecurity";
import type { AppTab } from "../types/levi";

export interface LandingSecuritySpotlightProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Plain-English explanation of how Levi keeps sensitive tax files private and encrypted locally. */
export function LandingSecuritySpotlight({
  onOpenDemo,
}: LandingSecuritySpotlightProps): ReactElement {
  const handleOpenPrivacyDemo = (): void => {
    onOpenDemo("privacy");
  };

  return (
    <section
      id="security-privacy"
      className="landing-section"
      aria-labelledby="security-spotlight-heading"
    >
      <div className="landing-section-head centered">
        <span className="landing-rsi-eyebrow">Security &amp; Privacy</span>
        <h2 id="security-spotlight-heading">
          How your tax records stay private by default
        </h2>
        <p>
          Tax files hold your SSNs, W-2s, and bank history. Levi has no cloud
          servers or accounts, so your records never leave your device unless
          you allow it.
        </p>
      </div>

      <div className="landing-security-grid">
        {LANDING_SECURITY_STEPS.map((item) => (
          <article key={item.step} className="landing-rsi-pillar">
            <span className="landing-rsi-pillar-badge">{item.step}</span>
            <h3>{item.title}</h3>
            <p>{item.summary}</p>
            <span className="landing-security-proof">{item.proof}</span>
          </article>
        ))}
      </div>

      <div className="landing-privacy-strip">
        <div className="landing-privacy-strip-head">
          <div>
            <strong>Pick exactly what any AI model is allowed to see</strong>
            <p className="muted">
              Switch modes anytime. SSNs, EINs, emails, phone numbers, street
              addresses, and bank account numbers are stripped locally.
            </p>
          </div>
          <button
            type="button"
            className="btn-secondary"
            onClick={handleOpenPrivacyDemo}
          >
            Inspect privacy settings →
          </button>
        </div>

        <div className="landing-privacy-tiers">
          {LANDING_PRIVACY_TIERS.map((tier) => (
            <div key={tier.mode} className="landing-privacy-tier">
              <div className="row-between">
                <strong>{tier.mode}</strong>
                <span className={`landing-mock-tag tone-${tier.tone}`}>
                  {tier.outboundBadge}
                </span>
              </div>
              <p className="muted">{tier.detail}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
