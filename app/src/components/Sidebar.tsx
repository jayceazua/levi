import type { ReactElement } from "react";

import type { AppTab } from "../types/levi";
import { LeviBrandLockup } from "./LeviMark";

interface NavItem {
  readonly id: AppTab;
  readonly label: string;
  readonly iconPath: string;
  readonly matchTabs: readonly AppTab[];
  readonly badge?: string | undefined;
}

export interface SidebarProps {
  readonly activeTab: AppTab;
  readonly taxYear: number;
  readonly redFlagCount: number;
  readonly privacyBadge: string;
  readonly showSalesTax: boolean;
  readonly onSelect: (tab: AppTab) => void;
  readonly onGoHome?: (() => void) | undefined;
}

/** Primary 6-item navigation rail with bottom setup and settings links. */
export function Sidebar({
  activeTab,
  taxYear,
  redFlagCount,
  privacyBadge,
  showSalesTax,
  onSelect,
  onGoHome,
}: SidebarProps): ReactElement {
  const coreItems: readonly NavItem[] = [
    {
      id: "overview",
      label: "Overview",
      iconPath:
        "M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z",
      matchTabs: ["overview"],
    },
    {
      id: "vault",
      label: "Vault",
      iconPath:
        "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
      matchTabs: ["vault"],
    },
    {
      id: "books",
      label: "Books",
      iconPath: "M4 6h16M4 12h16M4 18h10",
      matchTabs: ["books", "workspace"],
    },
    {
      id: "forms",
      label: "Forms",
      iconPath:
        "M7 3h7l5 5v13a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zm7 0v5h5M9 13h6M9 17h4",
      matchTabs: ["forms", "projections", "calculators"],
    },
    {
      id: "merchants",
      label: "Review",
      iconPath: "M9 12l2 2 4-4m6 2a9 9 0 1 1-18 0 9 9 0 0 1 18 0z",
      matchTabs: [
        "merchants",
        "diff",
        "credits",
        "verify",
        "knowledge",
        "workflows",
      ],
      badge: redFlagCount > 0 ? String(redFlagCount) : undefined,
    },
    {
      id: "export",
      label: "Export",
      iconPath:
        "M12 3v12m0 0l-4-4m4 4l4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2",
      matchTabs: ["export"],
    },
    ...(showSalesTax
      ? [
          {
            id: "sales_tax" as const,
            label: "Sales Tax",
            iconPath: "M4 7h16M4 17h16M7 4v16M17 4v16",
            matchTabs: ["sales_tax" as const],
          },
        ]
      : []),
  ];

  const utilityItems: readonly NavItem[] = [
    {
      id: "onboarding",
      label: "Guided Setup",
      iconPath: "M12 6v6l4 2m6-2a10 10 0 1 1-20 0 10 10 0 0 1 20 0z",
      matchTabs: ["onboarding"],
    },
    {
      id: "storage",
      label: "Settings",
      iconPath:
        "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zm7.4-3a7.5 7.5 0 0 0-.1-1l2-1.5-2-3.5-2.3.9a7.3 7.3 0 0 0-1.7-1L15 3.5h-6l-.3 2.4a7.3 7.3 0 0 0-1.7 1l-2.3-.9-2 3.5 2 1.5a7.5 7.5 0 0 0 0 2l-2 1.5 2 3.5 2.3-.9a7.3 7.3 0 0 0 1.7 1L9 20.5h6l.3-2.4a7.3 7.3 0 0 0 1.7-1l2.3.9 2-3.5-2-1.5c.1-.3.1-.7.1-1z",
      matchTabs: ["storage", "privacy"],
    },
  ];

  const renderButton = (item: NavItem): ReactElement => {
    const isActive = item.matchTabs.includes(activeTab);
    return (
      <button
        key={item.id}
        type="button"
        className={`sidebar-item${isActive ? " active" : ""}`}
        aria-current={isActive ? "page" : undefined}
        onClick={() => {
          onSelect(item.id);
        }}
      >
        <span className="sidebar-item-label">
          <svg
            className="sidebar-icon"
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.75"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d={item.iconPath} />
          </svg>
          <span>{item.label}</span>
        </span>
        {item.badge !== undefined && (
          <span className="sidebar-count">{item.badge}</span>
        )}
      </button>
    );
  };

  return (
    <aside className="sidebar" aria-label="Levi navigation">
      {onGoHome !== undefined ? (
        <button
          type="button"
          className="sidebar-home-link"
          aria-label="Back to Levi home"
          onClick={onGoHome}
        >
          <LeviBrandLockup taxYear={taxYear} />
        </button>
      ) : (
        <LeviBrandLockup taxYear={taxYear} />
      )}

      <nav className="sidebar-group" aria-label="Primary workspace views">
        <span className="sidebar-heading">Workspace</span>
        {coreItems.map(renderButton)}
      </nav>

      <div className="sidebar-bottom">
        <nav className="sidebar-group" aria-label="Setup and settings">
          {utilityItems.map(renderButton)}
        </nav>

        <div className="sidebar-footer">
          <span>● Local-first</span>
          <span className="mono-sm">{privacyBadge}</span>
        </div>
      </div>
    </aside>
  );
}
