import type {
  FilingStatus,
  LifestyleItem,
  PrivacyMode,
  StorageChoice,
} from "../types/levi";

interface FilingOption {
  readonly id: FilingStatus;
  readonly label: string;
  readonly detail: string;
}

interface LifestyleOption {
  readonly id: LifestyleItem;
  readonly label: string;
  readonly description: string;
  readonly forms: readonly string[];
}

interface PrivacyOption {
  readonly id: PrivacyMode;
  readonly label: string;
  readonly badge: string;
}

interface FolderStorageOption {
  readonly id: StorageChoice;
  readonly title: string;
  readonly badge: string;
  readonly description: string;
  readonly hint: string;
}

export type HouseholdFlagKey =
  | "taxpayerAge65OrOlder"
  | "taxpayerBlind"
  | "spouseAge65OrOlder"
  | "spouseBlind"
  | "canBeClaimedAsDependent"
  | "hasIpPin"
  | "hasForm8862";

export type DeductionFlagKey =
  | "hasHsa"
  | "hasMarketplace1095a"
  | "hasStudentLoanInterest"
  | "hasEducationExpenses"
  | "hasRetirementContributions"
  | "hasEstimatedTaxPayments";

export const FILING_OPTIONS = [
  {
    id: "single",
    label: "Single",
    detail: "Unmarried or legally separated on Dec 31.",
  },
  {
    id: "married_filing_jointly",
    label: "Married Filing Jointly",
    detail: "Married on Dec 31 and combining both incomes on one return.",
  },
  {
    id: "married_filing_separately",
    label: "Married Filing Separately",
    detail: "Married on Dec 31 and filing separate returns.",
  },
  {
    id: "head_of_household",
    label: "Head of Household",
    detail:
      "Unmarried and paid more than half of home upkeep for a qualifying person.",
  },
  {
    id: "qualifying_surviving_spouse",
    label: "Qualifying Surviving Spouse",
    detail:
      "Spouse passed in the prior 2 years with a dependent child at home.",
  },
] as const satisfies readonly FilingOption[];

export const FOLDER_STORAGE_OPTIONS = [
  {
    id: "local",
    title: "Folder on This Computer",
    badge: "100% Offline",
    description: "Store everything on your own disk or encrypted USB drive.",
    hint: "Documents/Levi Taxes/",
  },
  {
    id: "synced_cloud",
    title: "Your Synced Cloud Folder",
    badge: "No login",
    description:
      "Point to an existing Dropbox, iCloud, Google Drive, or OneDrive folder.",
    hint: "Dropbox/Taxes/",
  },
] as const satisfies readonly FolderStorageOption[];

export const HOUSEHOLD_CHECKS: readonly {
  readonly field: HouseholdFlagKey;
  readonly label: string;
  readonly marriedOnly?: boolean;
}[] = [
  {
    field: "taxpayerAge65OrOlder",
    label: "Age 65 or older by year-end (extra deduction)",
  },
  {
    field: "taxpayerBlind",
    label: "Legally blind by year-end (extra deduction)",
  },
  {
    field: "spouseAge65OrOlder",
    label: "Spouse age 65 or older by year-end",
    marriedOnly: true,
  },
  {
    field: "spouseBlind",
    label: "Spouse legally blind by year-end",
    marriedOnly: true,
  },
  {
    field: "canBeClaimedAsDependent",
    label: "Someone else can claim me as a dependent",
  },
  {
    field: "hasIpPin",
    label: "IRS issued me a 6-digit Identity Protection PIN",
  },
  {
    field: "hasForm8862",
    label: "Prior IRS credit disallowance (requires Form 8862)",
  },
];

export const DEDUCTION_TRIGGERS: readonly {
  readonly field: DeductionFlagKey;
  readonly label: string;
}[] = [
  {
    field: "hasHsa",
    label: "Health Savings Account (Form 5498-SA / 1099-SA / 8889)",
  },
  {
    field: "hasMarketplace1095a",
    label: "Marketplace health plan (Form 1095-A — requires Form 8962)",
  },
  {
    field: "hasStudentLoanInterest",
    label: "Student loan interest paid (Form 1098-E)",
  },
  {
    field: "hasEducationExpenses",
    label: "College tuition / education credits (Form 1098-T / 8863)",
  },
  {
    field: "hasRetirementContributions",
    label: "IRA, SEP, SIMPLE, or Solo 401(k) contributions",
  },
  {
    field: "hasEstimatedTaxPayments",
    label: "Paid quarterly estimated federal taxes (Form 1040-ES)",
  },
];

export const LIFESTYLE_OPTIONS = [
  {
    id: "w2",
    label: "W-2 Job",
    description: "Employer wages",
    forms: ["Form 1040"],
  },
  {
    id: "schedule_c",
    label: "Small Business / Freelance",
    description: "Sole prop, 1099-NEC, single-member LLC",
    forms: ["Schedule C", "Schedule SE", "Form 8995"],
  },
  {
    id: "entity_corp_partnership",
    label: "S-Corp / C-Corp / Partnership",
    description: "1120-S, 1120, or 1065 (CPA review binder)",
    forms: ["Schedule E (K-1)"],
  },
  {
    id: "stocks_rsus",
    label: "Stocks, RSUs & Dividends",
    description: "1099-B / 1099-DIV",
    forms: ["Form 8949", "Schedule D", "Schedule B"],
  },
  {
    id: "crypto",
    label: "Crypto / Digital Assets",
    description: "Separates non-taxable loans from sales",
    forms: ["Digital Assets Q", "Form 8949 (if sold)"],
  },
  {
    id: "rental_homeowner",
    label: "Rental / Homeowner",
    description: "Form 1098 or property expenses",
    forms: ["Schedule E / Schedule A"],
  },
  {
    id: "sales_tax_seller",
    label: "E-Commerce / SaaS Sales Tax (Optional)",
    description: "50-state economic nexus tracking & worksheets",
    forms: ["Sales Tax Nexus Worksheet"],
  },
] as const satisfies readonly LifestyleOption[];

export const PRIVACY_OPTIONS = [
  { id: "air_gapped_local", label: "Offline (Private)", badge: "Offline" },
  {
    id: "redacted_merchant_lookup",
    label: "Vendor Lookup Only",
    badge: "Vendor names only",
  },
  {
    id: "aggregates_only_strategy",
    label: "Category Totals Only",
    badge: "Totals only",
  },
] as const satisfies readonly PrivacyOption[];
