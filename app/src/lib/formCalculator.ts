import { humanizeIdentifier } from "./formatLabels";

const FORM_FIELD_LABELS: Readonly<Record<string, string>> = {
  "w2.box1": "W-2 Wages (Box 1)",
  "schc.net": "Schedule C Net Profit",
  "k1.passive_nonpassive": "K-1 Income / Loss",
  "f1040.total_income": "Form 1040 Total Income",
  "f1065.gross_receipts": "Gross Receipts (Line 1a)",
  "f1065.deductions": "Total Ordinary Deductions (Line 22)",
  "f1065.guaranteed_pmts": "Guaranteed Payments (Line 10)",
  "f1065.ordinary_income": "Ordinary Business Income (Line 23)",
  "f1120s.gross_receipts": "Gross Receipts (Line 1c)",
  "f1120s.officer_comp": "Officer Compensation (Line 7)",
  "f1120s.other_deductions": "Other Deductions (Line 20)",
  "f1120s.ordinary_income": "Ordinary Business Income (Line 22)",
  "f1120.book_income": "Book Net Income (M-1 Line 1)",
  "f1120.m1_addbacks": "M-1 Addbacks (Lines 2–5)",
  "f1120.taxable_income": "Taxable Income (Line 28)",
  "f1041.total_income": "Total Income (Line 9)",
  "f1041.dni_deduction": "Distribution Deduction (Line 18)",
  "f1041.taxable_income": "Taxable Income (Line 23)",
  "f990.contributions": "Contributions & Grants (Line 8)",
  "f990.program_revenue": "Program Service Revenue (Line 9)",
  "f990.program_services": "Program Services (Part IX Col B)",
  "f990.mgmt_general": "Management & General (Part IX Col C)",
  "f990.fundraising": "Fundraising (Part IX Col D)",
  "f990.total_revenue": "Total Revenue (Line 12)",
  "f990.total_functional_expenses": "Total Functional Expenses (Line 18)",
  "f990.revenue_less_expenses": "Revenue Less Expenses (Line 19)",
};

/** Maps a workflow's form label to its underlying form rule filename. */
export function resolveFormPackFilename(formsLabel: string): string {
  if (formsLabel.includes("1065")) {
    return "1065_partnership.json";
  }
  if (formsLabel.includes("1120-S") || formsLabel.includes("1120S")) {
    return "1120s_scorp.json";
  }
  if (formsLabel.includes("1120")) {
    return "1120_ccorp.json";
  }
  if (formsLabel.includes("1041")) {
    return "1041_fiduciary.json";
  }
  if (formsLabel.includes("990")) {
    return "990_exempt.json";
  }
  return "1040_core.json";
}

/** Provides starter numeric fields matching the exact node IDs in `rules/forms/*.json`. */
export function defaultFormInputs(
  formPackFile: string,
): Record<string, string> {
  if (formPackFile === "1065_partnership.json") {
    return {
      "f1065.gross_receipts": "100000",
      "f1065.deductions": "32000",
      "f1065.guaranteed_pmts": "8000",
    };
  }
  if (formPackFile === "1120s_scorp.json") {
    return {
      "f1120s.gross_receipts": "120000",
      "f1120s.officer_comp": "40000",
      "f1120s.other_deductions": "5000",
    };
  }
  if (formPackFile === "1120_ccorp.json") {
    return {
      "f1120.book_income": "85000",
      "f1120.m1_addbacks": "2400",
    };
  }
  if (formPackFile === "1041_fiduciary.json") {
    return {
      "f1041.total_income": "20000",
      "f1041.dni_deduction": "12000",
    };
  }
  if (formPackFile === "990_exempt.json") {
    return {
      "f990.contributions": "80000",
      "f990.program_revenue": "25000",
      "f990.program_services": "50000",
      "f990.mgmt_general": "10000",
      "f990.fundraising": "5000",
    };
  }
  return {
    "w2.box1": "95000",
    "schc.net": "15000",
    "k1.passive_nonpassive": "0",
  };
}

/** Formats a form field identifier for user-facing display. */
export function formatFormFieldLabel(fieldIdentifier: string): string {
  return (
    FORM_FIELD_LABELS[fieldIdentifier] ?? humanizeIdentifier(fieldIdentifier)
  );
}

/** Formats a form pack filename into a clean heading label. */
export function formatFormPackHeading(formPackFile: string): string {
  const withoutJson = formPackFile.endsWith(".json")
    ? formPackFile.slice(0, -5)
    : formPackFile;
  return withoutJson.replaceAll("_", " ").toUpperCase();
}
