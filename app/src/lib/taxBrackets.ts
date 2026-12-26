/** Official IRS ordinary federal income tax brackets (2018–2026) synced with rules/*.json. */

import type { FilingStatus } from "../types/levi";

const RATES: readonly number[] = [0.1, 0.12, 0.22, 0.24, 0.32, 0.35, 0.37];

type BracketKey =
  | "single"
  | "married_filing_jointly"
  | "married_filing_separately"
  | "head_of_household";

type YearCaps = Readonly<Record<BracketKey, readonly number[]>>;

const BRACKET_CAPS: Readonly<Record<number, YearCaps>> = {
  2018: {
    single: [9525, 38700, 82500, 157500, 200000, 500000],
    married_filing_separately: [9525, 38700, 82500, 157500, 200000, 300000],
    married_filing_jointly: [19050, 77400, 165000, 315000, 400000, 600000],
    head_of_household: [13600, 51800, 82500, 157500, 200000, 500000],
  },
  2019: {
    single: [9700, 39475, 84200, 160725, 204100, 510300],
    married_filing_separately: [9700, 39475, 84200, 160725, 204100, 306175],
    married_filing_jointly: [19400, 78950, 168400, 321450, 408200, 612350],
    head_of_household: [13850, 52850, 84200, 160700, 204100, 510300],
  },
  2020: {
    single: [9875, 40125, 85525, 163300, 207350, 518400],
    married_filing_separately: [9875, 40125, 85525, 163300, 207350, 311025],
    married_filing_jointly: [19750, 80250, 171050, 326600, 414700, 622050],
    head_of_household: [14100, 53700, 85500, 163300, 207350, 518400],
  },
  2021: {
    single: [9950, 40525, 86375, 164925, 209425, 523600],
    married_filing_separately: [9950, 40525, 86375, 164925, 209425, 314150],
    married_filing_jointly: [19900, 81050, 172750, 329850, 418850, 628300],
    head_of_household: [14200, 54200, 86350, 164900, 209400, 523600],
  },
  2022: {
    single: [10275, 41775, 89075, 170050, 215950, 539900],
    married_filing_separately: [10275, 41775, 89075, 170050, 215950, 323925],
    married_filing_jointly: [20550, 83550, 178150, 340100, 431900, 647850],
    head_of_household: [14650, 55900, 89050, 170050, 215950, 539900],
  },
  2023: {
    single: [11000, 44725, 95375, 182100, 231250, 578125],
    married_filing_separately: [11000, 44725, 95375, 182100, 231250, 346875],
    married_filing_jointly: [22000, 89450, 190750, 364200, 462500, 693750],
    head_of_household: [15700, 59850, 95350, 182100, 231250, 578100],
  },
  2024: {
    single: [11600, 47150, 100525, 191950, 243725, 609350],
    married_filing_separately: [11600, 47150, 100525, 191950, 243725, 365600],
    married_filing_jointly: [23200, 94300, 201050, 383900, 487450, 731200],
    head_of_household: [16550, 63100, 100500, 191950, 243700, 609350],
  },
  2025: {
    single: [11925, 48475, 103350, 197300, 250525, 626350],
    married_filing_separately: [11925, 48475, 103350, 197300, 250525, 375800],
    married_filing_jointly: [23850, 96950, 206700, 394600, 501050, 751600],
    head_of_household: [17000, 64850, 103350, 197300, 250500, 626350],
  },
  2026: {
    single: [12400, 50400, 105700, 201775, 256225, 640600],
    married_filing_separately: [12400, 50400, 105700, 201775, 256225, 384350],
    married_filing_jointly: [24800, 100800, 211400, 403550, 512450, 768700],
    head_of_household: [17700, 67450, 105700, 201750, 256200, 640600],
  },
};

const DEFAULT_YEAR_CAPS: YearCaps = {
  single: [12400, 50400, 105700, 201775, 256225, 640600],
  married_filing_separately: [12400, 50400, 105700, 201775, 256225, 384350],
  married_filing_jointly: [24800, 100800, 211400, 403550, 512450, 768700],
  head_of_household: [17700, 67450, 105700, 201750, 256200, 640600],
};

function resolveBracketKey(filing: FilingStatus): BracketKey {
  if (filing === "qualifying_surviving_spouse") {
    return "married_filing_jointly";
  }
  return filing;
}

/** Computes exact progressive federal ordinary income tax and marginal rate for a given year. */
export function computeProgressiveFederalTax(
  taxYear: number,
  filing: FilingStatus,
  taxableIncome: number,
): { readonly tax: number; readonly marginalRate: number } {
  const yearCaps = BRACKET_CAPS[taxYear] ?? DEFAULT_YEAR_CAPS;
  const caps = yearCaps[resolveBracketKey(filing)];
  let remaining = Math.max(0, taxableIncome);
  let prevCap = 0;
  let tax = 0;
  let marginalRate = RATES[0] ?? 0.1;

  for (let idx = 0; idx < RATES.length; idx += 1) {
    if (remaining <= 0) {
      break;
    }
    const rate = RATES[idx] ?? 0.37;
    const cap = caps[idx] ?? Number.POSITIVE_INFINITY;
    const span = Math.min(remaining, cap - prevCap);
    tax += span * rate;
    marginalRate = rate;
    remaining -= span;
    prevCap = cap;
  }
  return { tax: Math.round(tax * 100) / 100, marginalRate };
}
