import type { ReactElement } from "react";

import type { BookFilter, OwnerFilter } from "../lib/books";

const BOOK_FILTERS: readonly {
  readonly id: BookFilter;
  readonly label: string;
}[] = [
  { id: "all", label: "All" },
  { id: "tier_a", label: "Tier A" },
  { id: "personal", label: "Personal" },
  { id: "needs_proof", label: "Needs Proof" },
];

const OWNER_FILTERS: readonly {
  readonly id: OwnerFilter;
  readonly label: string;
}[] = [
  { id: "combined", label: "Combined" },
  { id: "primary", label: "Primary" },
  { id: "spouse", label: "Spouse" },
];

export interface BooksFilterToolbarProps {
  readonly query: string;
  readonly owner: OwnerFilter;
  readonly filter: BookFilter;
  readonly onQueryChange: (query: string) => void;
  readonly onOwnerChange: (owner: OwnerFilter) => void;
  readonly onFilterChange: (filter: BookFilter) => void;
}

/** Search input plus taxpayer and category pill filters for the Books ledger. */
export function BooksFilterToolbar({
  query,
  owner,
  filter,
  onQueryChange,
  onOwnerChange,
  onFilterChange,
}: BooksFilterToolbarProps): ReactElement {
  return (
    <div className="wf-toolbar">
      <input
        type="search"
        className="wf-search"
        placeholder="Search merchant, category, or PDF…"
        value={query}
        onChange={(event) => {
          onQueryChange(event.target.value);
        }}
      />
      <div
        className="pills pills-nowrap"
        role="group"
        aria-label="Taxpayer filter"
      >
        {OWNER_FILTERS.map((ownerOption) => (
          <button
            key={ownerOption.id}
            type="button"
            className={`pill-btn${owner === ownerOption.id ? " active" : ""}`}
            onClick={() => {
              onOwnerChange(ownerOption.id);
            }}
          >
            {ownerOption.label}
          </button>
        ))}
      </div>
      <div
        className="pills pills-nowrap"
        role="group"
        aria-label="Category filter"
      >
        {BOOK_FILTERS.map((filterOption) => (
          <button
            key={filterOption.id}
            type="button"
            className={`pill-btn${filter === filterOption.id ? " active" : ""}`}
            onClick={() => {
              onFilterChange(filterOption.id);
            }}
          >
            {filterOption.label}
          </button>
        ))}
      </div>
    </div>
  );
}
