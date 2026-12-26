import type { PreparedFormLine } from "../types/firstPass";
import { joinSourceBadges } from "./firstPassExtractor";

export interface IncomeBuckets {
  wages: number;
  interest: number;
  dividends: number;
  qualifiedDividends: number;
  capitalGains: number;
  otherIncome: number;
  mortgageInterest: number;
  receipts: number;
  withholding: number;
  hasHomeOfficeSignal: boolean;
  readonly wagesBadges: string[];
  readonly wagesFiles: string[];
  readonly intBadges: string[];
  readonly intFiles: string[];
  readonly divBadges: string[];
  readonly divFiles: string[];
  readonly capGainBadges: string[];
  readonly capGainFiles: string[];
  readonly otherBadges: string[];
  readonly otherFiles: string[];
}

/** Builds Form 1040 prepared lines with green verified source badges from accumulated buckets. */
export function buildPreparedLines(
  buckets: IncomeBuckets,
  taxYear: number,
  standardDeduction: number,
  totalIncome: number,
  taxableIncome: number,
): PreparedFormLine[] {
  const lines: PreparedFormLine[] = [];
  const capGainDeductible = Math.max(-3000, buckets.capitalGains);
  const incomeDefs = [
    {
      id: "1040-1a",
      code: "1a",
      label: "Wages",
      total: buckets.wages,
      show: buckets.wages > 0,
      badges: buckets.wagesBadges,
      files: buckets.wagesFiles,
      authority: "IRC §61(a)(1) · Form W-2 Box 1",
    },
    {
      id: "1040-2b",
      code: "2b",
      label: "Taxable interest",
      total: buckets.interest,
      show: buckets.interest > 0,
      badges: buckets.intBadges,
      files: buckets.intFiles,
      authority: "IRC §61(a)(4) · Form 1099-INT Box 1",
    },
    {
      id: "1040-3b",
      code: "3b",
      label: "Ordinary dividends",
      total: buckets.dividends,
      show: buckets.dividends > 0,
      badges: buckets.divBadges,
      files: buckets.divFiles,
      authority: "IRC §61(a)(7) · Form 1099-DIV Box 1a",
    },
    {
      id: "1040-7",
      code: "7",
      label: "Capital gain or (loss)",
      total: capGainDeductible,
      show: buckets.capGainFiles.length > 0,
      badges: buckets.capGainBadges,
      files: buckets.capGainFiles,
      authority: "IRC §1211 · Schedule D · Form 1099-B",
    },
    {
      id: "1040-8",
      code: "8",
      label: "Other income",
      total: buckets.otherIncome,
      show: buckets.otherIncome > 0,
      badges: buckets.otherBadges,
      files: buckets.otherFiles,
      authority: "Form 1040 Line 8 · Schedule 1 / K-1 / Schedule C",
    },
  ];
  for (const def of incomeDefs) {
    if (def.show) {
      const qualNote =
        def.code === "3b" && buckets.qualifiedDividends > 0
          ? ` Includes $${buckets.qualifiedDividends.toFixed(2)} qualified dividends (Line 3a).`
          : "";
      const fileWord = def.files.length === 1 ? "source file" : "source files";
      const filesList = def.files.join(", ");
      lines.push({
        id: def.id,
        line_code: def.code,
        label: def.label,
        section: "Income",
        kind: "source",
        amount: def.total.toFixed(2),
        source_badge: joinSourceBadges(def.badges),
        source_files: def.files,
        irs_authority: def.authority,
        excerpt: `Extracted locally from ${String(def.files.length)} ${fileWord}: ${filesList}.${qualNote}`,
      });
    }
  }
  lines.push(
    {
      id: "1040-9",
      line_code: "9",
      label: "Total income",
      section: "Income",
      kind: "calculated",
      amount: totalIncome.toFixed(2),
      source_badge: "Sum of verified income lines",
      source_files: [],
      irs_authority: "Form 1040 Line 9",
      excerpt: "Calculated directly from sourced lines 1a + 2b + 3b + 7 + 8.",
    },
    {
      id: "1040-12",
      line_code: "12",
      label: "Standard deduction",
      section: "Deductions",
      kind: "source",
      amount: standardDeduction.toFixed(2),
      source_badge: `${String(taxYear)} Federal Rule Pack`,
      source_files: [],
      irs_authority: "IRC §63(c)",
      excerpt: "Applied automatically from your filing status and tax year.",
    },
    {
      id: "1040-15",
      line_code: "15",
      label: "Taxable income",
      section: "Taxable Income",
      kind: "calculated",
      amount: taxableIncome.toFixed(2),
      source_badge: "Line 9 minus Line 12",
      source_files: [],
      irs_authority: "Form 1040 Line 15",
      excerpt: "Floored at $0.00 when deductions exceed total income.",
    },
  );
  if (buckets.withholding > 0) {
    lines.push({
      id: "1040-25a",
      line_code: "25a",
      label: "Federal income tax withheld",
      section: "Payments",
      kind: "source",
      amount: buckets.withholding.toFixed(2),
      source_badge: joinSourceBadges(buckets.wagesBadges),
      source_files: buckets.wagesFiles,
      irs_authority: "Form W-2 Box 2 · Form 1040 Line 25a",
      excerpt: "Federal withholding credited directly toward your tax bill.",
    });
  }
  return lines;
}

/** Creates an empty accumulator for first-pass Form 1040 box extraction. */
export function createIncomeBuckets(): IncomeBuckets {
  return {
    wages: 0,
    interest: 0,
    dividends: 0,
    qualifiedDividends: 0,
    capitalGains: 0,
    otherIncome: 0,
    mortgageInterest: 0,
    receipts: 0,
    withholding: 0,
    hasHomeOfficeSignal: false,
    wagesBadges: [],
    wagesFiles: [],
    intBadges: [],
    intFiles: [],
    divBadges: [],
    divFiles: [],
    capGainBadges: [],
    capGainFiles: [],
    otherBadges: [],
    otherFiles: [],
  };
}
