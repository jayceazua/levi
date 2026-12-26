import { type ReactElement, useState } from "react";

import {
  MAX_ARCHIVE_TAX_YEAR,
  MIN_ARCHIVE_TAX_YEAR,
  suggestNextPriorYear,
} from "../lib/taxYears";

export interface BackfillAddYearBarProps {
  readonly vaultYears: readonly number[];
  readonly activeTaxYear: number;
  readonly isBusy: boolean;
  readonly onAddYear: (yearToCreate: number) => void;
}

/** Dynamic prior-year creator letting users enter any historical or current tax year. */
export function BackfillAddYearBar({
  vaultYears,
  activeTaxYear,
  isBusy,
  onAddYear,
}: BackfillAddYearBarProps): ReactElement {
  const suggestedYear = suggestNextPriorYear(vaultYears, activeTaxYear);
  const [customYearInput, setCustomYearInput] = useState<string | null>(null);
  const displayedYear = customYearInput ?? String(suggestedYear);

  const parsedYear = Number(displayedYear);
  const isValidYear =
    Number.isInteger(parsedYear) &&
    parsedYear >= MIN_ARCHIVE_TAX_YEAR &&
    parsedYear <= MAX_ARCHIVE_TAX_YEAR;

  return (
    <div className="row-between">
      <span className="muted">
        Or add any tax year folder manually (no year limit):
      </span>
      <div className="pills">
        <input
          type="number"
          aria-label="Tax year to add"
          className="year-number-input"
          min={MIN_ARCHIVE_TAX_YEAR}
          max={MAX_ARCHIVE_TAX_YEAR}
          value={displayedYear}
          onChange={(event) => {
            setCustomYearInput(event.target.value);
          }}
        />
        <button
          type="button"
          className="btn-secondary"
          disabled={isBusy || !isValidYear}
          onClick={() => {
            setCustomYearInput(null);
            onAddYear(parsedYear);
          }}
        >
          + Add Year
        </button>
      </div>
    </div>
  );
}
