/** Dynamic tax-year helpers driven by the user's actual vault folders rather than a fixed 2018 floor. */

export const MIN_ARCHIVE_TAX_YEAR = 1950;
export const MAX_ARCHIVE_TAX_YEAR = 2100;
const RECENT_YEAR_SPAN = 4;

/** Returns the current calendar year on the user's machine. */
export function getCurrentCalendarYear(): number {
  return new Date().getFullYear();
}

/** Clamps a user-entered year into the valid U.S. historical/future archive bounds. */
export function clampTaxYear(rawYear: number): number {
  if (!Number.isFinite(rawYear)) {
    return getCurrentCalendarYear() - 1;
  }
  const rounded = Math.trunc(rawYear);
  if (rounded < MIN_ARCHIVE_TAX_YEAR) {
    return MIN_ARCHIVE_TAX_YEAR;
  }
  if (rounded > MAX_ARCHIVE_TAX_YEAR) {
    return MAX_ARCHIVE_TAX_YEAR;
  }
  return rounded;
}

/** Suggests the next prior tax year to add based on the earliest year already in the vault. */
export function suggestNextPriorYear(
  vaultYears: readonly number[],
  activeTaxYear: number,
): number {
  const earliestYear =
    vaultYears.length > 0
      ? Math.min(...vaultYears, activeTaxYear)
      : activeTaxYear;
  return clampTaxYear(earliestYear - 1);
}

/** Builds a sorted descending list of quick-pick recent years plus any uploaded vault years. */
export function buildQuickPickYears(
  vaultYears: readonly number[],
  activeTaxYear: number,
): readonly number[] {
  const currentYear = getCurrentCalendarYear();
  const yearSet = new Set<number>([activeTaxYear]);
  for (let offset = 0; offset <= RECENT_YEAR_SPAN; offset += 1) {
    yearSet.add(currentYear - offset);
  }
  for (const uploadedYear of vaultYears) {
    yearSet.add(uploadedYear);
  }
  return Array.from(yearSet).sort(
    (leftYear, rightYear) => rightYear - leftYear,
  );
}

/** Builds the Topbar year picker from uploaded vault years plus preview years in sample mode. */
export function buildTopbarTaxYears(
  vaultYears: readonly number[],
  activeTaxYear: number,
  sampleMode: boolean,
  demoYears: readonly number[],
): readonly number[] {
  const yearSet = new Set<number>([activeTaxYear]);
  for (const vaultYear of vaultYears) {
    yearSet.add(vaultYear);
  }
  if (sampleMode) {
    for (const demoYear of demoYears) {
      yearSet.add(demoYear);
    }
  }
  return Array.from(yearSet).sort(
    (leftYear, rightYear) => rightYear - leftYear,
  );
}
