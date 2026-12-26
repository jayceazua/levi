import { type ReactElement, useState } from "react";

import type {
  MissingDocItem,
  PbcItemStatus,
} from "../lib/missingDocsChecklist";
import type { AppTab } from "../types/levi";

export interface MissingDocsChecklistProps {
  readonly items: readonly MissingDocItem[];
  readonly onSelectTab: (tab: AppTab) => void;
}

function resolveStatusPill(
  status: PbcItemStatus,
  dismissed: boolean,
): {
  readonly className: string;
  readonly text: string;
} {
  if (dismissed) {
    return { className: "pill", text: "Not applicable" };
  }
  if (status === "received") {
    return { className: "pill status-ok", text: "✓ Ready" };
  }
  if (status === "review") {
    return { className: "pill status-warn", text: "Attention" };
  }
  return { className: "pill status-warn", text: "Missing" };
}

/** Single-household Missing Docs ("PBC") & Pending Approvals card inside Overview. */
export function MissingDocsChecklist({
  items,
  onSelectTab,
}: MissingDocsChecklistProps): ReactElement {
  const [dismissedIds, setDismissedIds] = useState<ReadonlySet<string>>(
    () => new Set(),
  );

  const toggleDismiss = (id: string): void => {
    setDismissedIds((previous) => {
      const next = new Set(previous);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const openCount = items.filter(
    (item) => item.status !== "received" && !dismissedIds.has(item.id),
  ).length;

  return (
    <section
      className="pbc-checklist-card"
      aria-label="Missing documents and pending decisions"
    >
      <div className="row-between">
        <div>
          <strong>Missing Documents &amp; Pending Decisions</strong>
          <p className="muted">
            Track what you still need to gather or approve before exporting your
            filing binder.
          </p>
        </div>
        <span
          className={`pill${openCount === 0 ? " status-ok" : " status-warn"}`}
        >
          {openCount === 0 ? "✓ All caught up" : `${String(openCount)} open`}
        </span>
      </div>

      <div className="pbc-list">
        {items.map((item) => {
          const isDismissed = dismissedIds.has(item.id);
          const badge = resolveStatusPill(item.status, isDismissed);
          return (
            <div key={item.id} className="pbc-row">
              <div className="pbc-row-text">
                <strong>{item.label}</strong>
                <span className="muted">{item.detail}</span>
              </div>
              <div className="pbc-row-actions">
                <span className={badge.className}>{badge.text}</span>
                {item.status === "missing" && (
                  <button
                    type="button"
                    className="pbc-dismiss-btn"
                    onClick={() => {
                      toggleDismiss(item.id);
                    }}
                  >
                    {isDismissed ? "Restore" : "N/A"}
                  </button>
                )}
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => {
                    onSelectTab(item.targetTab);
                  }}
                >
                  Open →
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
