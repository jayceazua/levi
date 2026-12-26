import type { ReactElement } from "react";

import type { FlagSeverity, ReviewFlag } from "../types/levi";

export type FlagFilter = "all" | FlagSeverity;

export interface FlagSummaryGridProps {
  readonly flags: readonly ReviewFlag[];
  readonly filter: FlagFilter;
  readonly onSelect: (next: FlagFilter) => void;
}

interface SummarySpec {
  readonly id: FlagSeverity;
  readonly label: string;
  readonly className: string;
  readonly countClass: string | undefined;
}

const SUMMARY_SPECS: readonly SummarySpec[] = [
  {
    id: "red",
    label: "Red Flags (Risk / Fix)",
    className: "flag-summary flag-red",
    countClass: "text-red",
  },
  {
    id: "green",
    label: "Green Flags (Savings)",
    className: "flag-summary flag-green",
    countClass: "status-ok",
  },
  {
    id: "cleared",
    label: "Cleared",
    className: "flag-summary flag-cleared",
    countClass: undefined,
  },
];

/** Clickable Red / Green / Cleared summary counters acting as severity filters. */
export function FlagSummaryGrid({
  flags,
  filter,
  onSelect,
}: FlagSummaryGridProps): ReactElement {
  return (
    <div className="grid-3">
      {SUMMARY_SPECS.map((spec) => {
        const count = flags.filter((flag) => flag.severity === spec.id).length;
        const active = filter === spec.id;
        return (
          <button
            key={spec.id}
            type="button"
            className={`${spec.className}${active ? " active" : ""}`}
            onClick={() => {
              onSelect(active ? "all" : spec.id);
            }}
          >
            <span className="muted">{spec.label}</span>
            <strong className={spec.countClass}>{count}</strong>
          </button>
        );
      })}
    </div>
  );
}
