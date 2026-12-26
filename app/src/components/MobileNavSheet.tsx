import type { ReactElement } from "react";

import type { AppTab, ThemeMode } from "../types/levi";
import { ThemeToggle } from "./ThemeToggle";

interface SheetNavItem {
  readonly id: AppTab;
  readonly label: string;
}

export interface MobileNavSheetProps {
  readonly activeTab: AppTab;
  readonly redFlagCount: number;
  readonly showSalesTax: boolean;
  readonly themeMode: ThemeMode;
  readonly onThemeChange: (mode: ThemeMode) => void;
  readonly onSelect: (tab: AppTab) => void;
  readonly onClose: () => void;
  readonly onGoHome?: (() => void) | undefined;
}

const SECONDARY_GROUPS: readonly {
  readonly heading: string;
  readonly items: readonly SheetNavItem[];
}[] = [
  {
    heading: "Review",
    items: [
      { id: "merchants", label: "Review Flags" },
      { id: "diff", label: "Prior-Year Check" },
      { id: "credits", label: "Credits & Laws" },
      { id: "verify", label: "Accuracy Check" },
      { id: "knowledge", label: "Tax RSI Intel" },
      { id: "workflows", label: "Cited Research" },
    ],
  },
  {
    heading: "Tools & Filing",
    items: [
      { id: "workspace", label: "Account Ledger" },
      { id: "projections", label: "Projections" },
      { id: "calculators", label: "Calculators" },
      { id: "export", label: "Check & Export" },
    ],
  },
  {
    heading: "Setup & Settings",
    items: [
      { id: "onboarding", label: "Guided Setup" },
      { id: "storage", label: "Folder" },
      { id: "privacy", label: "Privacy, AI & MCP" },
    ],
  },
];

/** Slide-up mobile sheet giving access to all workspace pages, theme toggle, and home link. */
export function MobileNavSheet({
  activeTab,
  redFlagCount,
  showSalesTax,
  themeMode,
  onThemeChange,
  onSelect,
  onClose,
  onGoHome,
}: MobileNavSheetProps): ReactElement {
  const handleChooseTab = (tab: AppTab): void => {
    onSelect(tab);
    onClose();
  };

  return (
    <div
      className="mobile-sheet-backdrop"
      role="presentation"
      onClick={onClose}
    >
      <div
        className="mobile-sheet"
        role="dialog"
        aria-modal="true"
        aria-label="More pages"
        onClick={(event) => {
          event.stopPropagation();
        }}
      >
        <div className="mobile-sheet-head">
          <strong>All Pages</strong>
          <button
            type="button"
            className="btn-secondary mobile-sheet-close"
            onClick={onClose}
          >
            Done
          </button>
        </div>

        <div className="mobile-sheet-body">
          {SECONDARY_GROUPS.map((group) => {
            const visibleItems =
              group.heading === "Tools & Filing" && showSalesTax
                ? [
                    ...group.items,
                    { id: "sales_tax" as const, label: "Sales Tax" },
                  ]
                : group.items;
            return (
              <div key={group.heading} className="mobile-sheet-group">
                <span className="sidebar-heading">{group.heading}</span>
                <div className="mobile-sheet-grid">
                  {visibleItems.map((item) => (
                    <button
                      key={item.id}
                      type="button"
                      className={`mobile-sheet-item${activeTab === item.id ? " active" : ""}`}
                      onClick={() => {
                        handleChooseTab(item.id);
                      }}
                    >
                      <span>{item.label}</span>
                      {item.id === "merchants" && redFlagCount > 0 && (
                        <span className="sidebar-count">{redFlagCount}</span>
                      )}
                    </button>
                  ))}
                </div>
              </div>
            );
          })}
        </div>

        <div className="mobile-sheet-footer">
          <ThemeToggle mode={themeMode} onChange={onThemeChange} />
          {onGoHome !== undefined && (
            <button
              type="button"
              className="btn-secondary"
              onClick={() => {
                onClose();
                onGoHome();
              }}
            >
              Home
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
