import type {
  FormulaTerm,
  TaxFormLine,
  TaxFormSheetData,
} from "../data/taxFormsPreview";
import type { FirstPassSummary, PreparedFormLine } from "../types/firstPass";
import { formatTaxFormUsd, makeFormTerm } from "./liveTaxFormHelpers";

function buildFormulaForLine(
  line: PreparedFormLine,
  allLines: readonly PreparedFormLine[],
): readonly FormulaTerm[] | undefined {
  if (line.kind !== "calculated") {
    return undefined;
  }
  if (line.id === "1040-9") {
    return allLines
      .filter(
        (candidate) =>
          candidate.section === "Income" && candidate.kind === "source",
      )
      .map((candidate) =>
        makeFormTerm(
          "1040",
          candidate.id,
          `Line ${candidate.line_code}`,
          candidate.label,
          Number(candidate.amount),
          "+",
        ),
      );
  }
  if (line.id === "1040-15") {
    const totalLine = allLines.find((candidate) => candidate.id === "1040-9");
    const dedLine = allLines.find((candidate) => candidate.id === "1040-12");
    return [
      makeFormTerm(
        "1040",
        "1040-9",
        "Line 9",
        "Total income",
        Number(totalLine?.amount ?? 0),
        "+",
      ),
      makeFormTerm(
        "1040",
        "1040-12",
        "Line 12",
        "Standard deduction",
        Number(dedLine?.amount ?? 0),
        "−",
      ),
    ];
  }
  return undefined;
}

/** Converts a FirstPassSummary from messy uploads into interactive Form 1040 sheet data. */
export function buildFirstPassFormSheets(
  summary: FirstPassSummary,
): readonly TaxFormSheetData[] {
  const lines: TaxFormLine[] = summary.prepared_lines.map((line) => {
    const amountText = formatTaxFormUsd(Number(line.amount));
    const formulaTerms = buildFormulaForLine(line, summary.prepared_lines);
    return {
      id: line.id,
      formId: "1040",
      lineCode: line.line_code,
      label: line.label,
      section: line.section,
      kind: line.kind,
      amountText,
      sourceBadge: line.source_badge ?? undefined,
      irsAuthority: line.irs_authority,
      formulaTerms,
      sourceProof:
        line.kind === "source"
          ? {
              documentTitle:
                line.source_files[0] ?? line.source_badge ?? "Uploaded Source",
              documentType: line.source_badge ?? "Verified Local Document",
              pageLabel: "Auto-Extracted Locally",
              boxLabel: `Form 1040 Line ${line.line_code}`,
              amountText,
              excerpt: line.excerpt,
              irsAuthority: line.irs_authority,
              irsUrl: "https://www.irs.gov/forms-pubs/about-form-1040",
            }
          : undefined,
    };
  });

  return [
    {
      id: "1040",
      formNumber: "Form 1040",
      title: `${String(summary.tax_year)} U.S. Individual Income Tax Return`,
      subtitle: `First pass prepared locally from ${String(summary.unique_files)} organized document(s).`,
      lineCountLabel: `${String(lines.length)} prepared lines`,
      lines,
    },
  ];
}
