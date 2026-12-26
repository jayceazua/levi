import type { TaxFormSheetData } from "../data/taxFormsPreview";
import type { IngestReport } from "../types/levi";
import { formatTaxFormUsd, makeFormTerm } from "./liveTaxFormHelpers";

/** Builds the live Schedule C sheet strictly from ingested bank/card statement totals. */
export function buildLiveScheduleCSheet(
  taxYear: number,
  grossReceipts: number,
  totalExpenses: number,
  netProfit: number,
  ingestReport: IngestReport,
): TaxFormSheetData {
  const firstFile =
    ingestReport.transactions[0]?.source_file ?? "Ingested statement";
  const txCount = ingestReport.transactions.length;
  const rowCountLabel = `${String(txCount)} live ${txCount === 1 ? "row" : "rows"}`;

  return {
    id: "schedule_c",
    formNumber: "Schedule C",
    title: `${String(taxYear)} Profit or Loss From Business`,
    subtitle: "Derived directly from ingested bank/card inflows and outflows.",
    lineCountLabel: "3 live lines",
    lines: [
      {
        id: "schc-1",
        formId: "schedule_c",
        lineCode: "1",
        label: "Gross receipts or sales",
        section: "Part I · Income",
        kind: "source",
        amountText: formatTaxFormUsd(grossReceipts),
        irsAuthority: "IRC §61(a)(2) · Schedule C Line 1",
        sourceProof: {
          documentTitle: firstFile,
          documentType: "Ingested Bank Statement",
          pageLabel: rowCountLabel,
          boxLabel: "Total Inflows",
          amountText: formatTaxFormUsd(grossReceipts),
          excerpt: `Reconciliation delta: ${ingestReport.reconciliation.delta}`,
          irsAuthority: "IRC §61(a)(2)",
          irsUrl: "https://www.law.cornell.edu/uscode/text/26/61",
        },
      },
      {
        id: "schc-28",
        formId: "schedule_c",
        lineCode: "28",
        label: "Total expenses before business use of home",
        section: "Part II · Expenses",
        kind: "source",
        amountText: formatTaxFormUsd(totalExpenses),
        irsAuthority: "IRC §162(a) · Schedule C Line 28",
        sourceProof: {
          documentTitle: firstFile,
          documentType: "Ingested Bank Statement",
          pageLabel: rowCountLabel,
          boxLabel: "Total Outflows",
          amountText: formatTaxFormUsd(totalExpenses),
          excerpt: "Categorize expenses in Books to assign Schedule C lines.",
          irsAuthority: "IRC §162(a)",
          irsUrl: "https://www.law.cornell.edu/uscode/text/26/162",
        },
      },
      {
        id: "schc-31",
        formId: "schedule_c",
        lineCode: "31",
        label: "Net profit or (loss)",
        section: "Net Profit",
        kind: "calculated",
        amountText: formatTaxFormUsd(netProfit),
        irsAuthority: "Schedule C Line 31",
        formulaTerms: [
          makeFormTerm(
            "schedule_c",
            "schc-1",
            "Line 1",
            "Gross receipts",
            grossReceipts,
            "+",
          ),
          makeFormTerm(
            "schedule_c",
            "schc-28",
            "Line 28",
            "Total expenses",
            totalExpenses,
            "−",
          ),
        ],
      },
    ],
  };
}
