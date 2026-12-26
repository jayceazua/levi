import type { CreditWriteOffItem, YearLawSummary } from "../types/levi";

/** Official verified U.S. federal parameters for tax years 2018–2026. */
export const TAX_YEARS: readonly number[] = [
  2018, 2019, 2020, 2021, 2022, 2023, 2024, 2025, 2026,
];

const YEAR_LAWS: Record<number, YearLawSummary> = {
  2018: {
    year: 2018,
    standardDeduction: {
      single: 12000,
      married_filing_jointly: 24000,
      married_filing_separately: 12000,
      head_of_household: 18000,
    },
    mileageLabel: "$0.545/mi",
    ssWageBase: 128400,
    sourceLabel: "Pub. 554 (2018) · TCJA",
    sourceUrl: "https://www.irs.gov/pub/irs-prior/p554--2018.pdf",
    note: "First year of doubled standard deduction and §199A QBI deduction under TCJA.",
    isDraft: false,
  },
  2019: {
    year: 2019,
    standardDeduction: {
      single: 12200,
      married_filing_jointly: 24400,
      married_filing_separately: 12200,
      head_of_household: 18350,
    },
    mileageLabel: "$0.58/mi",
    ssWageBase: 132900,
    sourceLabel: "Rev. Proc. 2018-57 · IR-2018-222",
    sourceUrl: "https://www.irs.gov/pub/irs-prior/p554--2019.pdf",
    note: "Personal exemptions remain $0; annual inflation adjustment applied.",
    isDraft: false,
  },
  2020: {
    year: 2020,
    standardDeduction: {
      single: 12400,
      married_filing_jointly: 24800,
      married_filing_separately: 12400,
      head_of_household: 18650,
    },
    mileageLabel: "$0.575/mi",
    ssWageBase: 137700,
    sourceLabel: "IRS 2020 Inflation Adjustments",
    sourceUrl:
      "https://www.irs.gov/newsroom/irs-provides-tax-inflation-adjustments-for-tax-year-2020",
    note: "Special 2020 pandemic relief provisions (RRC/above-the-line charity) applied.",
    isDraft: false,
  },
  2021: {
    year: 2021,
    standardDeduction: {
      single: 12550,
      married_filing_jointly: 25100,
      married_filing_separately: 12550,
      head_of_household: 18800,
    },
    mileageLabel: "$0.56/mi",
    ssWageBase: 142800,
    sourceLabel: "Pub. 501 (2021)",
    sourceUrl: "https://www.irs.gov/pub/irs-prior/p501--2021.pdf",
    note: "Temporary 100% business-restaurant meals deduction (§274(n)(2)(D)) began.",
    isDraft: false,
  },
  2022: {
    year: 2022,
    standardDeduction: {
      single: 12950,
      married_filing_jointly: 25900,
      married_filing_separately: 12950,
      head_of_household: 19400,
    },
    mileageLabel: "$0.585 H1 / $0.625 H2",
    ssWageBase: 147000,
    sourceLabel: "Notice 2022-03 & Mid-Year Revision",
    sourceUrl: "https://www.irs.gov/pub/irs-drop/n-22-03.pdf",
    note: "Mid-year mileage increase on Jul 1, 2022 — split mileage logs by date.",
    isDraft: false,
  },
  2023: {
    year: 2023,
    standardDeduction: {
      single: 13850,
      married_filing_jointly: 27700,
      married_filing_separately: 13850,
      head_of_household: 20800,
    },
    mileageLabel: "$0.655/mi",
    ssWageBase: 160200,
    sourceLabel: "Notice 2023-03 · IR-2022-234",
    sourceUrl: "https://www.irs.gov/pub/irs-drop/n-23-03.pdf",
    note: "Business meals returned to standard 50% deductibility rule.",
    isDraft: false,
  },
  2024: {
    year: 2024,
    standardDeduction: {
      single: 14600,
      married_filing_jointly: 29200,
      married_filing_separately: 14600,
      head_of_household: 21900,
    },
    mileageLabel: "$0.67/mi",
    ssWageBase: 168600,
    sourceLabel: "Rev. Proc. 2023-34 · Notice 2024-08",
    sourceUrl: "https://www.irs.gov/tax-professionals/standard-mileage-rates",
    note: "Verified official IRS rules for tax year 2024.",
    isDraft: false,
  },
  2025: {
    year: 2025,
    standardDeduction: {
      single: 15750,
      married_filing_jointly: 31500,
      married_filing_separately: 15750,
      head_of_household: 23625,
    },
    mileageLabel: "$0.70/mi",
    ssWageBase: 176100,
    sourceLabel: "OBBBA · IRB 2025-45 · Notice 2025-5",
    sourceUrl: "https://www.irs.gov/irb/2025-45_IRB",
    note: "Preliminary rules — confirm against final IRS publications before filing.",
    isDraft: true,
  },
  2026: {
    year: 2026,
    standardDeduction: {
      single: 16100,
      married_filing_jointly: 32200,
      married_filing_separately: 16100,
      head_of_household: 24150,
    },
    mileageLabel: "$0.725 H1 / $0.76 H2",
    ssWageBase: 184500,
    sourceLabel: "Rev. Proc. 2025-32 · Ann. 2026-11",
    sourceUrl: "https://www.irs.gov/pub/irs-irbs/irb26-29.pdf",
    note: "Mid-year mileage increase on Jul 1, 2026 — log H1/H2 dates separately.",
    isDraft: true,
  },
};

const DEFAULT_YEAR_LAW: YearLawSummary = {
  year: 2026,
  standardDeduction: {
    single: 16100,
    married_filing_jointly: 32200,
    married_filing_separately: 16100,
    head_of_household: 24150,
  },
  mileageLabel: "$0.725 H1 / $0.76 H2",
  ssWageBase: 184500,
  sourceLabel: "Rev. Proc. 2025-32 · Ann. 2026-11",
  sourceUrl: "https://www.irs.gov/pub/irs-irbs/irb26-29.pdf",
  note: "Mid-year mileage increase on Jul 1, 2026 — log H1/H2 dates separately.",
  isDraft: true,
};

export function getYearLaw(year: number): YearLawSummary {
  return YEAR_LAWS[year] ?? DEFAULT_YEAR_LAW;
}

/** Returns the standard deduction for any filing status, treating QSS identically to MFJ. */
export function lookupStandardDeduction(
  law: YearLawSummary,
  filingStatus:
    | "single"
    | "married_filing_jointly"
    | "married_filing_separately"
    | "head_of_household"
    | "qualifying_surviving_spouse",
): number {
  if (filingStatus === "qualifying_surviving_spouse") {
    return law.standardDeduction.married_filing_jointly;
  }
  return law.standardDeduction[filingStatus];
}

function buildCdccSummary(
  hasDependents: boolean,
  isJointReturn: boolean,
): string {
  if (hasDependents) {
    return isJointReturn
      ? "Verify both spouses have earned income (or qualifying student/disability status) under TY rules."
      : "Verify qualifying care provider TIN and earned income limit before claiming Form 2441.";
  }
  return isJointReturn
    ? "Requires qualifying dependents and earned income by both spouses on a joint return."
    : "Requires a qualifying dependent and eligible care expenses to claim Form 2441.";
}

/** Builds year-aware eligibility cards for deductions & credits using the selected filing status. */
export function buildCreditsForYear(
  year: number,
  standardDeductionLabel: string,
  mileageLabel: string,
  hasDependents: boolean,
  filingStatusText = "MFJ",
  isJointReturn = true,
): readonly CreditWriteOffItem[] {
  return [
    {
      id: "std-ded",
      title: `Standard Deduction (${standardDeductionLabel} ${filingStatusText})`,
      formRef: "Form 1040 · Line 12",
      status: "qualified",
      summary: `Default no-receipt baseline for TY ${String(year)} unless itemized Schedule A exceeds ${standardDeductionLabel}.`,
      citation: "IRC §63(c)",
      url: "https://www.irs.gov/credits-and-deductions-for-individuals",
    },
    {
      id: "biz-mileage",
      title: `Business Standard Mileage (${mileageLabel})`,
      formRef: "Schedule C · Line 9",
      status: "qualified",
      summary:
        "Applies to Schedule C business miles with contemporaneous date, odometer, and purpose logs.",
      citation: "IRC §274(d)",
      url: "https://www.irs.gov/tax-professionals/standard-mileage-rates",
    },
    {
      id: "sch-c-ordinary",
      title: "Ordinary & Necessary Business Expenses",
      formRef: "Schedule C · Part II",
      status: "qualified",
      summary:
        "Cloud hosting, legal counsel, software tools, and business supplies linked to bank proof.",
      citation: "IRC §162(a)",
      url: "https://www.irs.gov/publications/p334",
    },
    {
      id: "qbi-199a",
      title: "Qualified Business Income (QBI) / Loss Carryforward",
      formRef: "Form 8995",
      status: "check",
      summary:
        "Verify prior-year negative QBI carryforwards roll into current-year Schedule C and K-1 totals.",
      citation: "IRC §199A",
      url: "https://www.irs.gov/forms-pubs/about-form-8995",
    },
    {
      id: "hsa-5498sa",
      title: "HSA Deduction Check (Form 5498-SA)",
      formRef: "Form 8889",
      status: "check",
      summary:
        "Cross-check HDHP eligibility and W-2 Box 12 Code W contributions before claiming additional deduction.",
      citation: "IRC §223",
      url: "https://www.irs.gov/forms-pubs/about-form-8889",
    },
    {
      id: "student-loan-1098e",
      title: "Student Loan Interest (Form 1098-E)",
      formRef: "Schedule 1 · Line 21",
      status: "check",
      summary:
        "Up to $2,500 above-the-line deduction subject to MAGI phaseout for the selected tax year.",
      citation: "IRC §221",
      url: "https://www.irs.gov/forms-pubs/about-form-1098-e",
    },
    {
      id: "cdcc",
      title: "Child & Dependent Care Credit (CDCC)",
      formRef: "Form 2441",
      status: hasDependents ? "check" : "ineligible",
      summary: buildCdccSummary(hasDependents, isJointReturn),
      citation: "IRC §21",
      url: "https://www.irs.gov/forms-pubs/about-form-2441",
    },
  ];
}
