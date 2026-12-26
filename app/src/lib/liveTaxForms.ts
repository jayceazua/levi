import type { TaxFormSheetData } from "../data/taxFormsPreview";
import type { IngestReport } from "../types/levi";
import { buildLiveScheduleCSheet } from "./liveScheduleC";
import { formatTaxFormUsd, makeFormTerm } from "./liveTaxFormHelpers";

function buildLiveForm1040(
  taxYear: number,
  netProfit: number,
  standardDeductionDollars: number,
  taxableIncome: number,
): TaxFormSheetData {
  const yearText = String(taxYear);
  const netProfitText = formatTaxFormUsd(netProfit);
  const deductionText = formatTaxFormUsd(standardDeductionDollars);

  return {
    id: "1040",
    formNumber: "Form 1040",
    title: `${yearText} U.S. Individual Income Tax Return`,
    subtitle: "Populated strictly from your live ingested local statements.",
    lineCountLabel: "4 live lines",
    lines: [
      {
        id: "1040-8",
        formId: "1040",
        lineCode: "8",
        label: "Other income from Schedule 1, line 10 (Schedule C net profit)",
        section: "Income",
        kind: "calculated",
        amountText: netProfitText,
        note: "Carries live from Schedule C Line 31",
        irsAuthority: "Form 1040 Line 8 · Schedule C Line 31",
        formulaTerms: [
          makeFormTerm(
            "schedule_c",
            "schc-31",
            "Sch C L31",
            "Net profit or (loss)",
            netProfit,
            "=",
          ),
        ],
      },
      {
        id: "1040-9",
        formId: "1040",
        lineCode: "9",
        label: "Total income",
        section: "Income",
        kind: "calculated",
        amountText: netProfitText,
        irsAuthority: "Form 1040 Line 9",
        formulaTerms: [
          makeFormTerm(
            "1040",
            "1040-8",
            "Line 8",
            "Schedule C net profit",
            netProfit,
            "+",
          ),
        ],
      },
      {
        id: "1040-12",
        formId: "1040",
        lineCode: "12",
        label: "Standard deduction",
        section: "Deductions",
        kind: "source",
        amountText: deductionText,
        irsAuthority: `IRS Rev. Proc. (${yearText})`,
        sourceProof: {
          documentTitle: `${yearText} Federal Rule Pack`,
          documentType: "IRS Standard Deduction Schedule",
          pageLabel: "Rule Pack",
          boxLabel: "Standard Deduction",
          amountText: deductionText,
          excerpt: "Applied automatically from your selected filing status.",
          irsAuthority: "IRC §63(c)",
          irsUrl: "https://www.law.cornell.edu/uscode/text/26/63",
        },
      },
      {
        id: "1040-15",
        formId: "1040",
        lineCode: "15",
        label: "Taxable income",
        section: "Taxable Income",
        kind: "calculated",
        amountText: formatTaxFormUsd(taxableIncome),
        irsAuthority: "Form 1040 Line 15",
        formulaTerms: [
          makeFormTerm(
            "1040",
            "1040-9",
            "Line 9",
            "Total income",
            netProfit,
            "+",
          ),
          makeFormTerm(
            "1040",
            "1040-12",
            "Line 12",
            "Standard deduction",
            standardDeductionDollars,
            "−",
          ),
        ],
      },
    ],
  };
}

/** Builds clean-slate Form 1040 and Schedule C sheets strictly from live ingested statements. */
export function buildLiveTaxFormSheets(
  taxYear: number,
  standardDeductionDollars: number,
  ingestReport: IngestReport,
): readonly TaxFormSheetData[] {
  const grossReceipts = Math.max(
    0,
    Number(ingestReport.reconciliation.total_inflows) || 0,
  );
  const totalExpenses = Math.max(
    0,
    Number(ingestReport.reconciliation.total_outflows) || 0,
  );
  const netProfit = Math.round((grossReceipts - totalExpenses) * 100) / 100;
  const taxableIncome = Math.max(
    0,
    Math.round((netProfit - standardDeductionDollars) * 100) / 100,
  );

  return [
    buildLiveForm1040(
      taxYear,
      netProfit,
      standardDeductionDollars,
      taxableIncome,
    ),
    buildLiveScheduleCSheet(
      taxYear,
      grossReceipts,
      totalExpenses,
      netProfit,
      ingestReport,
    ),
  ];
}
