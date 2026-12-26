export interface ClassificationSpec {
  readonly formLabel: string;
  readonly kind: string;
  readonly subdir: string;
  readonly targetLine: string;
  readonly matchPhrases: readonly (readonly string[])[];
  readonly amountPhrases: readonly (readonly string[])[];
}

export const DOC_SPECS: readonly ClassificationSpec[] = [
  {
    formLabel: "W-2",
    kind: "w2",
    subdir: "income_forms",
    targetLine: "1a",
    matchPhrases: [
      ["form", "w", "2"],
      ["form", "w2"],
      ["w", "2"],
      ["w2"],
      ["wage", "and", "tax", "statement"],
    ],
    amountPhrases: [["box", "1"], ["wages", "tips"], ["wages"]],
  },
  {
    formLabel: "1099-INT",
    kind: "form1099_broker",
    subdir: "income_forms",
    targetLine: "2b",
    matchPhrases: [
      ["1099", "int"],
      ["taxable", "interest"],
    ],
    amountPhrases: [
      ["box", "1"],
      ["taxable", "interest"],
      ["interest", "income"],
    ],
  },
  {
    formLabel: "1099-DIV",
    kind: "form1099_broker",
    subdir: "income_forms",
    targetLine: "3b",
    matchPhrases: [
      ["1099", "div"],
      ["ordinary", "dividends"],
    ],
    amountPhrases: [
      ["box", "1a"],
      ["total", "ordinary", "dividends"],
      ["ordinary", "dividends"],
    ],
  },
  {
    formLabel: "1099-B",
    kind: "form1099_broker",
    subdir: "income_forms",
    targetLine: "7",
    matchPhrases: [
      ["1099", "b"],
      ["capital", "gain"],
      ["realized", "gain"],
    ],
    amountPhrases: [],
  },
  {
    formLabel: "K-1",
    kind: "schedule_k1",
    subdir: "income_forms",
    targetLine: "8",
    matchPhrases: [
      ["schedule", "k", "1"],
      ["schedule", "k1"],
      ["k", "1"],
      ["k1"],
      ["form", "1065"],
      ["1120", "s"],
    ],
    amountPhrases: [
      ["ordinary", "business", "income"],
      ["ordinary", "income", "k", "1"],
      ["box", "1"],
    ],
  },
  {
    formLabel: "1099-NEC",
    kind: "form1099_nec",
    subdir: "income_forms",
    targetLine: "8",
    matchPhrases: [
      ["1099", "nec"],
      ["nonemployee", "compensation"],
    ],
    amountPhrases: [
      ["1", "nonemployee", "compensation"],
      ["box", "1"],
      ["nonemployee", "compensation"],
    ],
  },
  {
    formLabel: "1098",
    kind: "form1098",
    subdir: "income_forms",
    targetLine: "12",
    matchPhrases: [
      ["1098", "e"],
      ["form", "1098"],
      ["1098"],
      ["student", "loan", "interest"],
      ["mortgage", "interest"],
    ],
    amountPhrases: [
      ["1", "student", "loan", "interest"],
      ["student", "loan", "interest"],
      ["box", "1"],
      ["mortgage", "interest", "received"],
      ["mortgage", "interest"],
    ],
  },
  {
    formLabel: "Receipt",
    kind: "receipt",
    subdir: "receipts",
    targetLine: "Sch C",
    matchPhrases: [["receipt"], ["invoice"], ["total", "paid"]],
    amountPhrases: [
      ["total", "paid"],
      ["amount", "paid"],
      ["total"],
      ["subtotal"],
    ],
  },
];

export const CONSOLIDATED_SPEC: ClassificationSpec = {
  formLabel: "Consolidated 1099",
  kind: "form1099_broker",
  subdir: "income_forms",
  targetLine: "2b/3b/7",
  matchPhrases: [],
  amountPhrases: [],
};

export const FALLBACK_SPEC: ClassificationSpec = {
  formLabel: "Unclassified",
  kind: "unknown",
  subdir: "unclassified",
  targetLine: "—",
  matchPhrases: [],
  amountPhrases: [],
};
