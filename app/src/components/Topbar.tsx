import type { ReactElement } from "react";

import { TAX_YEARS } from "../data/yearLaws";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import { buildTopbarTaxYears } from "../lib/taxYears";
import type { ThemeMode } from "../types/levi";
import { LEVI_TAGLINE, LeviBrandLockup } from "./LeviMark";
import { ThemeToggle } from "./ThemeToggle";

export interface TopbarProps {
  readonly title: string;
  readonly privacyBadge: string;
  readonly taxYear: number;
  readonly vaultYears?: readonly number[] | undefined;
  readonly themeMode: ThemeMode;
  readonly onThemeChange: (mode: ThemeMode) => void;
  readonly onOpenPrivacy: () => void;
  readonly onTaxYearChange: (year: number) => void;
  readonly onGoHome?: (() => void) | undefined;
}

/** Main workspace header bar with Levi mobile brand lockup, theme switcher, and dynamic year picker. */
export function Topbar({
  title,
  privacyBadge,
  taxYear,
  vaultYears = [],
  themeMode,
  onThemeChange,
  onOpenPrivacy,
  onTaxYearChange,
  onGoHome,
}: TopbarProps): ReactElement {
  const selectableYears = buildTopbarTaxYears(
    vaultYears,
    taxYear,
    isSamplePreviewMode(),
    TAX_YEARS,
  );

  return (
    <header className="topbar">
      <div className="topbar-title-group">
        <span className="mobile-brand">
          {onGoHome !== undefined ? (
            <button
              type="button"
              className="sidebar-home-link"
              aria-label="Back to Levi home"
              onClick={onGoHome}
            >
              <LeviBrandLockup taxYear={taxYear} compact />
            </button>
          ) : (
            <LeviBrandLockup taxYear={taxYear} compact />
          )}
        </span>
        <div>
          <h1>{title}</h1>
          <p className="subtitle">{LEVI_TAGLINE}</p>
        </div>
      </div>
      <div className="header-controls">
        <ThemeToggle mode={themeMode} onChange={onThemeChange} />
        <button
          type="button"
          className="badge badge-btn badge-network"
          onClick={onOpenPrivacy}
        >
          {privacyBadge}
        </button>
        <select
          aria-label="Select tax year"
          className="badge select-pill"
          value={taxYear}
          onChange={(event) => {
            onTaxYearChange(Number(event.target.value));
          }}
        >
          {selectableYears.map((yearOption) => (
            <option key={yearOption} value={yearOption}>
              Tax Year {yearOption}
            </option>
          ))}
        </select>
      </div>
    </header>
  );
}
