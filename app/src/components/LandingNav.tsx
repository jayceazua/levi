import { type ReactElement, useState } from "react";

import type { ThemeMode } from "../types/levi";
import { LeviBrandLockup } from "./LeviMark";
import { ThemeToggle } from "./ThemeToggle";

export interface LandingNavProps {
  readonly taxYear: number;
  readonly themeMode: ThemeMode;
  readonly onThemeChange: (mode: ThemeMode) => void;
  readonly onOpenDemo: () => void;
}

const LANDING_NAV_ITEMS: readonly {
  readonly href: string;
  readonly label: string;
}[] = [
  { href: "#security-privacy", label: "Security" },
  { href: "#knowledge-graph", label: "Tax RSI & Graph" },
  { href: "#showcase", label: "Tools" },
  { href: "#compare-platforms", label: "Compare" },
  { href: "#download", label: "Desktop App" },
];

/** Top navigation bar for the public landing page with mobile jump menu. */
export function LandingNav({
  taxYear,
  themeMode,
  onThemeChange,
  onOpenDemo,
}: LandingNavProps): ReactElement {
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  const handleCloseMenu = (): void => {
    setMobileMenuOpen(false);
  };

  return (
    <header className="landing-nav">
      <div className="landing-nav-inner">
        <LeviBrandLockup taxYear={taxYear} compact />

        <nav className="landing-nav-links" aria-label="Primary navigation">
          {LANDING_NAV_ITEMS.map((item) => (
            <a key={item.href} className="landing-nav-link" href={item.href}>
              {item.label}
            </a>
          ))}
        </nav>

        <div className="landing-nav-actions">
          <span className="landing-nav-theme">
            <ThemeToggle mode={themeMode} onChange={onThemeChange} />
          </span>
          <button
            type="button"
            className="btn-secondary landing-menu-btn"
            aria-expanded={mobileMenuOpen}
            aria-controls="landing-mobile-menu"
            onClick={() => {
              setMobileMenuOpen((open) => !open);
            }}
          >
            {mobileMenuOpen ? "Close" : "Menu"}
          </button>
          <button type="button" className="btn-primary" onClick={onOpenDemo}>
            Open workspace
          </button>
        </div>
      </div>

      {mobileMenuOpen && (
        <nav
          id="landing-mobile-menu"
          className="landing-mobile-menu"
          aria-label="Mobile section navigation"
        >
          <div className="landing-mobile-menu-links">
            {LANDING_NAV_ITEMS.map((item) => (
              <a
                key={item.href}
                className="landing-nav-link"
                href={item.href}
                onClick={handleCloseMenu}
              >
                {item.label}
              </a>
            ))}
          </div>
          <div className="landing-mobile-menu-theme">
            <span className="muted">Theme</span>
            <ThemeToggle mode={themeMode} onChange={onThemeChange} />
          </div>
        </nav>
      )}
    </header>
  );
}
