import type {
  DroppedDocumentInput,
  JudgmentCallFlag,
} from "../types/firstPass";

/** Builds a zero-PII 6-document messy tax pile matching the user's active tax year. */
export function buildSampleMessyPile(
  taxYear: number,
): readonly DroppedDocumentInput[] {
  const yearText = String(taxYear);
  return [
    {
      filename: `W2_Northwind_${yearText}.pdf`,
      text: `Form W-2 Wage and Tax Statement ${yearText}\nEmployer: Northwind Co.\nBox 1 Wages, tips, other compensation: $84,200.00\nBox 2 Federal income tax withheld: $12,450.00`,
    },
    {
      filename: `FirstBank_1099INT_${yearText}.pdf`,
      text: `Form 1099-INT ${yearText}\nPayer: First Bank\nBox 1 Taxable interest: $1,180.00`,
    },
    {
      filename: `Vanguard_Consolidated_1099_${yearText}.pdf`,
      text: `Consolidated 1099 Tax Statement ${yearText}\nBroker: Vanguard\n1099-INT Taxable interest: $410.00\n1099-DIV Ordinary dividends: $2,410.00\nBox 1b Qualified dividends: $1,950.00\n1099-B Net capital gain: $3,250.00`,
    },
    {
      filename: `RidgeLLC_Schedule_K1_${yearText}.pdf`,
      text: `Schedule K-1 (Form 1065) ${yearText}\nPartnership: Ridge LLC\nBox 1 Ordinary business income: $6,950.00`,
    },
    {
      filename: `CivicLending_Form1098_${yearText}.pdf`,
      text: `Form 1098 Mortgage Interest Statement ${yearText}\nLender: Civic Home Lending\nBox 1 Mortgage interest received: $14,200.00`,
    },
    {
      filename: `HomeOffice_Fiber_Receipt_${yearText}.pdf`,
      text: `Receipt ${yearText}\nVendor: Sonic Fiber Home Office Internet\nTotal paid: $960.00`,
    },
  ];
}

/** Default inline red Attention alerts for sample or statement-only Form 1040 previews. */
export const SAMPLE_JUDGMENT_CALLS: readonly JudgmentCallFlag[] = [
  {
    id: "call-dependent-eligibility",
    title: "Attention: dependent eligibility",
    reason:
      "Confirm each dependent's residency (>6 months), SSN validity, and support test before claiming CTC / ODC.",
    irs_authority: "IRC §152 · IRC §24",
    attached_line_id: "1040-15",
    options: [
      "Confirm profile dependents",
      "No dependents this year",
      "Flag for CPA review",
    ],
  },
  {
    id: "call-home-office",
    title: "Attention: home office deduction",
    reason:
      "Schedule C activity detected. Confirm exclusive-use home workspace before claiming Simplified ($5/sq ft) or Form 8829.",
    irs_authority: "IRC §280A(c) · Form 8829",
    attached_line_id: "1040-8",
    options: [
      "Use simplified method ($5/sq ft)",
      "Skip home office deduction",
      "Defer to CPA",
    ],
  },
];
