import type { ReactElement } from "react";

import { HUB_SUBTABS } from "../lib/workspaceShell";
import type { AppTab } from "../types/levi";

export interface WorkspaceSubnavProps {
  readonly activeTab: AppTab;
  readonly onSelect: (tab: AppTab) => void;
}

/** Segmented sub-navigation rendered cleanly inside multi-view hubs (Books, Forms, Review, Settings). */
export function WorkspaceSubnav({
  activeTab,
  onSelect,
}: WorkspaceSubnavProps): ReactElement | null {
  const matchedHub = HUB_SUBTABS.find((hub) => hub.members.includes(activeTab));
  if (matchedHub === undefined) {
    return null;
  }

  return (
    <nav className="subnav-bar" aria-label="Section views">
      {matchedHub.items.map((item) => (
        <button
          key={item.id}
          type="button"
          className={`subnav-tab${activeTab === item.id ? " active" : ""}`}
          aria-current={activeTab === item.id ? "page" : undefined}
          onClick={() => {
            onSelect(item.id);
          }}
        >
          {item.label}
        </button>
      ))}
    </nav>
  );
}
