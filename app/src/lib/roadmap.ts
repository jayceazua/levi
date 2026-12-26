import { LIFESTYLE_OPTIONS } from "../data/onboarding";
import type { LifestyleItem } from "../types/levi";

export interface ActiveFormOptions {
  readonly taxYear?: number | undefined;
  readonly hasEducationExpenses?: boolean | undefined;
  readonly hasForm8862?: boolean | undefined;
  readonly hasForm8332?: boolean | undefined;
  readonly hasForm2120?: boolean | undefined;
  readonly hasHsa?: boolean | undefined;
  readonly hasMarketplace1095a?: boolean | undefined;
  readonly hasStudentLoanInterest?: boolean | undefined;
  readonly hasDependentCareExpenses?: boolean | undefined;
}

type BooleanOptionKey = Exclude<keyof ActiveFormOptions, "taxYear">;

const OPTIONAL_FORM_RULES: readonly {
  readonly key: BooleanOptionKey;
  readonly formLabel: string;
}[] = [
  { key: "hasEducationExpenses", formLabel: "Form 8863 (Education Credits)" },
  { key: "hasHsa", formLabel: "Form 8889 (HSA)" },
  { key: "hasMarketplace1095a", formLabel: "Form 8962 (Marketplace 1095-A)" },
  {
    key: "hasStudentLoanInterest",
    formLabel: "Schedule 1 (1098-E Student Loan)",
  },
  { key: "hasDependentCareExpenses", formLabel: "Form 2441 (Dependent Care)" },
  { key: "hasForm8332", formLabel: "Form 8332 (Release of Claim)" },
  { key: "hasForm2120", formLabel: "Form 2120 (Multiple Support)" },
  { key: "hasForm8862", formLabel: "Form 8862 (Credit Re-Claim)" },
];

/** Computes ordered, deduplicated IRS forms activated by onboarding choices. */
export function computeActiveForms(
  selected: ReadonlySet<LifestyleItem>,
  hasDependents: boolean,
  options?: ActiveFormOptions,
): string[] {
  const forms = new Set<string>(["Form 1040"]);
  for (const option of LIFESTYLE_OPTIONS) {
    if (!selected.has(option.id)) {
      continue;
    }
    for (const form of option.forms) {
      forms.add(form);
    }
  }
  if (hasDependents) {
    forms.add("Form 8812 (Child Tax Credit)");
  }
  if (options !== undefined) {
    for (const rule of OPTIONAL_FORM_RULES) {
      if (options[rule.key] === true) {
        forms.add(rule.formLabel);
      }
    }
    if (options.taxYear !== undefined && options.taxYear >= 2026) {
      forms.add("Schedule 3-A (TY 2026 EITC Check)");
    }
  }
  return Array.from(forms);
}
