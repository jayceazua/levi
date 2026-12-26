import type { ReactElement } from "react";

import type { AppTab, ThemeMode } from "../types/levi";
import { LandingDownload } from "./LandingDownload";
import { LandingFeatures } from "./LandingFeatures";
import { LandingHero } from "./LandingHero";
import { LandingJourney } from "./LandingJourney";
import { LandingNav } from "./LandingNav";
import { LandingRsiSpotlight } from "./LandingRsiSpotlight";
import { LandingSavingsEstimator } from "./LandingSavingsEstimator";
import { LandingSecuritySpotlight } from "./LandingSecuritySpotlight";
import { ThemeToggle } from "./ThemeToggle";

export interface LandingPageProps {
  readonly taxYear: number;
  readonly themeMode: ThemeMode;
  readonly onThemeChange: (mode: ThemeMode) => void;
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Public responsive landing page introducing Levi with direct demo entry. */
export function LandingPage({
  taxYear,
  themeMode,
  onThemeChange,
  onOpenDemo,
}: LandingPageProps): ReactElement {
  const handleOpenDemo = (): void => {
    onOpenDemo("overview");
  };

  return (
    <div className="landing-page">
      <LandingNav
        taxYear={taxYear}
        themeMode={themeMode}
        onThemeChange={onThemeChange}
        onOpenDemo={handleOpenDemo}
      />

      <main className="landing-main">
        <LandingHero taxYear={taxYear} onOpenDemo={onOpenDemo} />
        <LandingSecuritySpotlight onOpenDemo={onOpenDemo} />
        <LandingRsiSpotlight onOpenDemo={onOpenDemo} />
        <LandingFeatures onOpenDemo={onOpenDemo} />
        <LandingJourney onOpenDemo={onOpenDemo} />
        <LandingSavingsEstimator onOpenDemo={onOpenDemo} />
        <LandingDownload onOpenDemo={onOpenDemo} />
      </main>

      <footer className="landing-footer">
        <div className="landing-mobile-theme">
          <ThemeToggle mode={themeMode} onChange={onThemeChange} />
        </div>
        <div className="landing-footer-inner">
          <span>levi</span>
          <span>Not tax or legal advice.</span>
        </div>
      </footer>
    </div>
  );
}
