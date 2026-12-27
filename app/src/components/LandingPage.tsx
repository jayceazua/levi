import type { ReactElement } from "react";

import type { AppTab, ThemeMode } from "../types/levi";
import { LandingDownload } from "./LandingDownload";
import { LandingFeatures } from "./LandingFeatures";
import { LandingHero } from "./LandingHero";
import { LandingNav } from "./LandingNav";
import { LandingSecuritySpotlight } from "./LandingSecuritySpotlight";
import { ThemeToggle } from "./ThemeToggle";

export interface LandingPageProps {
  readonly taxYear: number;
  readonly themeMode: ThemeMode;
  readonly onThemeChange: (mode: ThemeMode) => void;
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

/** Public responsive landing page introducing Levi with direct download and workspace entry. */
export function LandingPage({
  taxYear,
  themeMode,
  onThemeChange,
  onOpenDemo,
}: LandingPageProps): ReactElement {
  const handleOpenWorkspace = (): void => {
    onOpenDemo("overview");
  };

  return (
    <div className="landing-page">
      <LandingNav
        taxYear={taxYear}
        themeMode={themeMode}
        onThemeChange={onThemeChange}
        onOpenDemo={handleOpenWorkspace}
      />

      <main className="landing-main">
        <LandingHero onOpenDemo={onOpenDemo} />
        <LandingSecuritySpotlight />
        <LandingFeatures onOpenDemo={onOpenDemo} />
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
