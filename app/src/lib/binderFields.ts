import type { FirstPassSummary } from "../types/firstPass";
import type { IngestReport, ReturnStatus } from "../types/levi";
import { sumExactDecimalStrings } from "./workspaceDataFlow";

export interface BinderFieldInput {
  readonly street: string;
  readonly aptUnit: string;
  readonly city: string;
  readonly mailingState: string;
  readonly postalCode: string;
  readonly ingestReport: IngestReport | null;
  readonly firstPassSummary?: FirstPassSummary | null | undefined;
}

export interface ExportBinderInput extends BinderFieldInput {
  readonly taxYear: number;
  readonly workspaceRoot: string;
  readonly controlledStatus?: ReturnStatus | undefined;
  readonly onControlledStatusChange?:
    ((status: ReturnStatus) => void) | undefined;
}

export interface ExportBinderActions {
  readonly status: ReturnStatus;
  readonly isLive: boolean;
  readonly canPersist: boolean;
  readonly pdfTemplatePath: string;
  readonly actionError: string | null;
  readonly exportedPath: string | null;
  readonly setPdfTemplatePath: (path: string) => void;
  readonly pickPdfTemplate: () => Promise<void>;
  readonly transitionStatus: (nextStatus: ReturnStatus) => Promise<void>;
  readonly exportBinder: () => Promise<void>;
  readonly fillPdfForm: () => Promise<void>;
  readonly exportWorkbook: () => Promise<void>;
}

const LINE_TO_IRS_FIELD: Readonly<Record<string, string>> = {
  "1040-1a": "f1_32[0]",
  "1040-2b": "f1_35[0]",
  "1040-3b": "f1_37[0]",
  "1040-7": "f1_43[0]",
  "1040-8": "f1_44[0]",
  "1040-9": "f1_45[0]",
  "1040-12": "f1_57[0]",
  "1040-15": "f1_60[0]",
  "1040-25a": "f2_14[0]",
};

function appendMailingFields(
  input: BinderFieldInput,
  fields: { name: string; value: string }[],
): void {
  const pairs: readonly [string, string][] = [
    ["f1_06[0]", input.city.trim()],
    ["f1_07[0]", input.mailingState.trim().toUpperCase()],
    ["f1_08[0]", input.postalCode.trim()],
  ];
  for (const [name, value] of pairs) {
    if (value.length > 0) {
      fields.push({ name, value });
    }
  }
}

/** Builds official Form 1040 IRS PDF/XFDF field assignments from local profile, first-pass docs & statements. */
export function buildForm1040Fields(
  input: BinderFieldInput,
): { name: string; value: string }[] {
  const fields: { name: string; value: string }[] = [
    { name: "f1_04[0]", value: input.street },
    { name: "f1_05[0]", value: input.aptUnit },
  ];
  appendMailingFields(input, fields);

  const seenFields = new Set<string>();
  for (const line of input.firstPassSummary?.prepared_lines ?? []) {
    const fieldName = LINE_TO_IRS_FIELD[line.id];
    const parsedAmount = Number(line.amount);
    if (
      fieldName !== undefined &&
      Number.isFinite(parsedAmount) &&
      parsedAmount !== 0
    ) {
      fields.push({ name: fieldName, value: line.amount });
      seenFields.add(fieldName);
    }
  }
  const txs = input.ingestReport?.transactions ?? [];
  if (!seenFields.has("f1_32[0]") && txs.length > 0) {
    fields.push({
      name: "f1_32[0]",
      value: sumExactDecimalStrings(
        txs.map((transaction) => transaction.amount),
      ),
    });
  }
  return fields;
}
