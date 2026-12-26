import type { FormulaTerm, TaxFormId } from "../data/taxFormsPreview";

/** Formats a USD amount with two decimal places for tax form line values. */
export function formatTaxFormUsd(amount: number): string {
  return `$${amount.toLocaleString("en-US", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })}`;
}

/** Creates a formula audit term linking a calculated form line to its source line. */
export function makeFormTerm(
  targetFormId: TaxFormId,
  targetLineId: string,
  lineCode: string,
  label: string,
  amount: number,
  operator: FormulaTerm["operator"],
): FormulaTerm {
  return {
    targetFormId,
    targetLineId,
    lineCode,
    label,
    amountText: formatTaxFormUsd(amount),
    operator,
  };
}
