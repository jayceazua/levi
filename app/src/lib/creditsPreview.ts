import type { DependentProfile, FilingStatus } from "../types/levi";

export interface NonProCreditRuleSummary {
  readonly taxYear: number;
  readonly ctcMaxPerChild: string;
  readonly actcRefundableCap: string;
  readonly otherDependentCredit: string;
  readonly eitcInvestmentLimit: string;
  readonly eitcSchedule3aRequired: boolean;
  readonly qualifyingRelativeLimit: string;
  readonly educationSsnRequired: boolean;
  readonly aotcMaxCredit: string;
  readonly llcMaxCredit: string;
}

const RULE_SUMMARIES: Readonly<Record<number, NonProCreditRuleSummary>> = {
  2024: {
    taxYear: 2024,
    ctcMaxPerChild: "$2,000",
    actcRefundableCap: "$1,700",
    otherDependentCredit: "$500",
    eitcInvestmentLimit: "$11,600",
    eitcSchedule3aRequired: false,
    qualifyingRelativeLimit: "$5,050",
    educationSsnRequired: false,
    aotcMaxCredit: "$2,500",
    llcMaxCredit: "$2,000",
  },
  2025: {
    taxYear: 2025,
    ctcMaxPerChild: "$2,200",
    actcRefundableCap: "$1,700",
    otherDependentCredit: "$500",
    eitcInvestmentLimit: "$11,950",
    eitcSchedule3aRequired: false,
    qualifyingRelativeLimit: "$5,200",
    educationSsnRequired: false,
    aotcMaxCredit: "$2,500",
    llcMaxCredit: "$2,000",
  },
  2026: {
    taxYear: 2026,
    ctcMaxPerChild: "$2,200",
    actcRefundableCap: "$1,700",
    otherDependentCredit: "$500",
    eitcInvestmentLimit: "$12,200",
    eitcSchedule3aRequired: true,
    qualifyingRelativeLimit: "$5,300",
    educationSsnRequired: true,
    aotcMaxCredit: "$2,500",
    llcMaxCredit: "$2,000",
  },
};

export function getCreditRuleSummary(
  taxYear: number,
): NonProCreditRuleSummary | null {
  return RULE_SUMMARIES[taxYear] ?? null;
}

export function createBlankDependent(index: number): DependentProfile {
  return {
    label: `Dependent ${String(index + 1)}`,
    relationship: "child",
    age_at_year_end: 10,
    is_full_time_student: false,
    student_calendar_months: 0,
    is_permanently_disabled: false,
    tin_kind: "work_valid_ssn",
    nights_with_taxpayer: 365,
    temporary_absence_nights: 0,
    provided_over_half_own_support: false,
    taxpayer_provided_over_half_support: true,
    has_multiple_support_agreement_2120: false,
    taxable_gross_income_dollars: 0,
    filed_joint_return_refund_only: false,
    filed_joint_return: false,
    has_form_8332_release: false,
    qualifies_as_hoh_person: true,
  };
}

export function filingStatusLabel(filingStatus: FilingStatus): string {
  switch (filingStatus) {
    case "married_filing_jointly":
      return "Married (Joint)";
    case "married_filing_separately":
      return "Married (Separate)";
    case "head_of_household":
      return "Head of Household";
    case "qualifying_surviving_spouse":
      return "Qualifying Surviving Spouse";
    default:
      return "Single";
  }
}
