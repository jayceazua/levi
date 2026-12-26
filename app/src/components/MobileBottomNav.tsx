import { type ReactElement, useState } from "react";

import type { AppTab, ThemeMode } from "../types/levi";
import { MobileNavSheet } from "./MobileNavSheet";

export interface MobileBottomNavProps {
  readonly activeTab: AppTab;
  readonly redFlagCount: number;
  readonly showSalesTax: boolean;
  readonly themeMode: ThemeMode;
  readonly onThemeChange: (mode: ThemeMode) => void;
  readonly onSelect: (tab: AppTab) => void;
  readonly onGoHome?: (() => void) | undefined;
}

const PRIMARY_TABS: readonly {
  readonly id: AppTab;
  readonly label: string;
  readonly icon: string;
}[] = [
  {
    id: "overview",
    label: "Overview",
    icon: "M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z",
  },
  {
    id: "vault",
    label: "Vault",
    icon: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
  },
  { id: "books", label: "Books", icon: "M4 6h16M4 12h16M4 18h10" },
  {
    id: "forms",
    label: "Forms",
    icon: "M7 3h7l5 5v13a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zm7 0v5h5M9 13h6M9 17h4",
  },
];

const PRIMARY_TAB_IDS = new Set<AppTab>(PRIMARY_TABS.map((tab) => tab.id));

/** Fixed bottom tab bar with a More drawer exposing every workspace view on mobile. */
export function MobileBottomNav({
  activeTab,
  redFlagCount,
  showSalesTax,
  themeMode,
  onThemeChange,
  onSelect,
  onGoHome,
}: MobileBottomNavProps): ReactElement {
  const [isSheetOpen, setIsSheetOpen] = useState(false);
  const isSecondaryActive = !PRIMARY_TAB_IDS.has(activeTab);

  return (
    <>
      <nav className="mobile-nav" aria-label="Mobile navigation">
        {PRIMARY_TABS.map((item) => {
          const isActive = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className={`mobile-nav-btn${isActive ? " active" : ""}`}
              onClick={() => {
                setIsSheetOpen(false);
                onSelect(item.id);
              }}
            >
              <svg
                width="20"
                height="20"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.9"
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <path d={item.icon} />
              </svg>
              <span>{item.label}</span>
              {item.id === "merchants" && redFlagCount > 0 && (
                <span className="mobile-dot">{redFlagCount}</span>
              )}
            </button>
          );
        })}

        <button
          type="button"
          className={`mobile-nav-btn${isSecondaryActive || isSheetOpen ? " active" : ""}`}
          aria-expanded={isSheetOpen}
          onClick={() => {
            setIsSheetOpen((currentlyOpen) => !currentlyOpen);
          }}
        >
          <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.9"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="M4 7h16M4 12h16M4 17h16" />
          </svg>
          <span>More</span>
          {redFlagCount > 0 && (
            <span className="mobile-dot">{redFlagCount}</span>
          )}
        </button>
      </nav>

      {isSheetOpen && (
        <MobileNavSheet
          activeTab={activeTab}
          redFlagCount={redFlagCount}
          showSalesTax={showSalesTax}
          themeMode={themeMode}
          onThemeChange={onThemeChange}
          onSelect={onSelect}
          onClose={() => {
            setIsSheetOpen(false);
          }}
          onGoHome={onGoHome}
        />
      )}
    </>
  );
}
