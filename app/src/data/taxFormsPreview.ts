export type TaxFormId = "1040" | "schedule_c" | "1120s" | "1065";

export interface LineSourceProof {
  readonly documentTitle: string;
  readonly documentType: string;
  readonly pageLabel: string;
  readonly boxLabel: string;
  readonly amountText: string;
  readonly excerpt: string;
  readonly irsAuthority: string;
  readonly irsUrl: string;
}

export interface FormulaTerm {
  readonly targetFormId: TaxFormId;
  readonly targetLineId: string;
  readonly lineCode: string;
  readonly label: string;
  readonly amountText: string;
  readonly operator: "+" | "−" | "=";
}

export interface TaxFormLine {
  readonly id: string;
  readonly formId: TaxFormId;
  readonly lineCode: string;
  readonly label: string;
  readonly section: string;
  readonly kind: "source" | "calculated";
  readonly amountText: string;
  readonly sourceBadge?: string | undefined;
  readonly note?: string | undefined;
  readonly sourceProof?: LineSourceProof | undefined;
  readonly formulaTerms?: readonly FormulaTerm[] | undefined;
  readonly irsAuthority: string;
}

export interface TaxFormSheetData {
  readonly id: TaxFormId;
  readonly formNumber: string;
  readonly title: string;
  readonly subtitle: string;
  readonly lineCountLabel: string;
  readonly lines: readonly TaxFormLine[];
}

export function buildTaxFormSheets(
  taxYear: number,
  standardDeductionDollars: number,
): readonly TaxFormSheetData[] {
  const stdDeductionFormatted = `$${standardDeductionDollars.toLocaleString("en-US")}.00`;
  const grossWages = 95000;
  const interestIncome = 1240;
  const ordinaryDividends = 2180;
  const scheduleCGross = 4850;
  const scheduleCExpenses = 2349.2;
  const scheduleCNet =
    Math.round((scheduleCGross - scheduleCExpenses) * 100) / 100;
  const totalIncome =
    grossWages + interestIncome + ordinaryDividends + scheduleCNet;
  const adjustments = 177;
  const adjustedGrossIncome =
    Math.round((totalIncome - adjustments) * 100) / 100;
  const taxableIncome = Math.max(
    0,
    Math.round(adjustedGrossIncome - standardDeductionDollars),
  );
  const fmt = (value: number): string =>
    `$${value.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;

  const form1040Lines: readonly TaxFormLine[] = [
    {
      id: "1040-1a",
      formId: "1040",
      lineCode: "1a",
      label: "Total amount from Form(s) W-2, box 1",
      section: "Income",
      kind: "source",
      amountText: fmt(grossWages),
      irsAuthority: "IRC §61(a)(1)",
      sourceProof: {
        documentTitle: `W-2 · Northstar Systems (${String(taxYear)})`,
        documentType: "Wage & Tax Statement",
        pageLabel: "Page 1 of 2",
        boxLabel: "Box 1 — Wages, tips, other compensation",
        amountText: fmt(grossWages),
        excerpt:
          "Matches employer payroll summary and federal transcript wage line.",
        irsAuthority: "IRC §61(a)(1) · Form W-2 Box 1",
        irsUrl: "https://www.irs.gov/forms-pubs/about-form-w-2",
      },
    },
    {
      id: "1040-1z",
      formId: "1040",
      lineCode: "1z",
      label: "Add lines 1a through 1h (Total wages)",
      section: "Income",
      kind: "calculated",
      amountText: fmt(grossWages),
      irsAuthority: "Form 1040 Instructions",
      formulaTerms: [
        {
          targetFormId: "1040",
          targetLineId: "1040-1a",
          lineCode: "1a",
          label: "W-2 Wages (Box 1)",
          amountText: fmt(grossWages),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-1z",
          lineCode: "1z",
          label: "Total Wages",
          amountText: fmt(grossWages),
          operator: "=",
        },
      ],
    },
    {
      id: "1040-2b",
      formId: "1040",
      lineCode: "2b",
      label: "Taxable interest",
      section: "Income",
      kind: "source",
      amountText: fmt(interestIncome),
      irsAuthority: "IRC §61(a)(4)",
      sourceProof: {
        documentTitle: `1099-INT · First Bank (${String(taxYear)})`,
        documentType: "Interest Income",
        pageLabel: "Page 1 of 1",
        boxLabel: "Box 1 — Interest income",
        amountText: fmt(interestIncome),
        excerpt: "Savings account interest reported on payer Copy B.",
        irsAuthority: "IRC §61(a)(4) · Form 1099-INT",
        irsUrl: "https://www.irs.gov/forms-pubs/about-form-1099-int",
      },
    },
    {
      id: "1040-3b",
      formId: "1040",
      lineCode: "3b",
      label: "Ordinary dividends",
      section: "Income",
      kind: "source",
      amountText: fmt(ordinaryDividends),
      irsAuthority: "IRC §61(a)(7)",
      sourceProof: {
        documentTitle: `1099-DIV · Summit Brokerage (${String(taxYear)})`,
        documentType: "Dividends & Distributions",
        pageLabel: "Page 1 of 3",
        boxLabel: "Box 1a — Total ordinary dividends",
        amountText: fmt(ordinaryDividends),
        excerpt: "Consolidated brokerage statement dividend summary.",
        irsAuthority: "IRC §61(a)(7) · Form 1099-DIV",
        irsUrl: "https://www.irs.gov/forms-pubs/about-form-1099-div",
      },
    },
    {
      id: "1040-8",
      formId: "1040",
      lineCode: "8",
      label: "Additional income from Schedule 1, line 10 (Schedule C net)",
      section: "Income",
      kind: "calculated",
      amountText: fmt(scheduleCNet),
      note: "Carries from Schedule C Line 31",
      irsAuthority: "IRC §162 · Schedule C",
      formulaTerms: [
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-1",
          lineCode: "Sch C 1",
          label: "Gross receipts",
          amountText: fmt(scheduleCGross),
          operator: "+",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-28",
          lineCode: "Sch C 28",
          label: "Total business expenses",
          amountText: fmt(scheduleCExpenses),
          operator: "−",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-31",
          lineCode: "Sch C 31",
          label: "Net profit carried to Form 1040",
          amountText: fmt(scheduleCNet),
          operator: "=",
        },
      ],
    },
    {
      id: "1040-9",
      formId: "1040",
      lineCode: "9",
      label: "Total income",
      section: "Income",
      kind: "calculated",
      amountText: fmt(totalIncome),
      irsAuthority: "Form 1040 Line 9",
      formulaTerms: [
        {
          targetFormId: "1040",
          targetLineId: "1040-1z",
          lineCode: "1z",
          label: "Total wages",
          amountText: fmt(grossWages),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-2b",
          lineCode: "2b",
          label: "Taxable interest",
          amountText: fmt(interestIncome),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-3b",
          lineCode: "3b",
          label: "Ordinary dividends",
          amountText: fmt(ordinaryDividends),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-8",
          lineCode: "8",
          label: "Schedule C net profit",
          amountText: fmt(scheduleCNet),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-9",
          lineCode: "9",
          label: "Total income",
          amountText: fmt(totalIncome),
          operator: "=",
        },
      ],
    },
    {
      id: "1040-10",
      formId: "1040",
      lineCode: "10",
      label: "Adjustments to income (deductible half of SE tax)",
      section: "Adjustments & Taxable Income",
      kind: "calculated",
      amountText: fmt(adjustments),
      irsAuthority: "IRC §164(f)",
      formulaTerms: [
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-31",
          lineCode: "Sch C 31",
          label: "SE base from net profit",
          amountText: fmt(scheduleCNet),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-10",
          lineCode: "10",
          label: "Deductible half (50% of base SE tax)",
          amountText: fmt(adjustments),
          operator: "=",
        },
      ],
    },
    {
      id: "1040-11",
      formId: "1040",
      lineCode: "11",
      label: "Adjusted gross income (AGI)",
      section: "Adjustments & Taxable Income",
      kind: "calculated",
      amountText: fmt(adjustedGrossIncome),
      irsAuthority: "IRC §62",
      formulaTerms: [
        {
          targetFormId: "1040",
          targetLineId: "1040-9",
          lineCode: "9",
          label: "Total income",
          amountText: fmt(totalIncome),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-10",
          lineCode: "10",
          label: "Adjustments",
          amountText: fmt(adjustments),
          operator: "−",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-11",
          lineCode: "11",
          label: "Adjusted gross income",
          amountText: fmt(adjustedGrossIncome),
          operator: "=",
        },
      ],
    },
    {
      id: "1040-12",
      formId: "1040",
      lineCode: "12",
      label: `Standard deduction (${String(taxYear)})`,
      section: "Adjustments & Taxable Income",
      kind: "calculated",
      amountText: stdDeductionFormatted,
      irsAuthority: "IRC §63(c)",
      formulaTerms: [
        {
          targetFormId: "1040",
          targetLineId: "1040-12",
          lineCode: "12",
          label: `Official ${String(taxYear)} standard deduction`,
          amountText: stdDeductionFormatted,
          operator: "=",
        },
      ],
    },
    {
      id: "1040-15",
      formId: "1040",
      lineCode: "15",
      label: "Taxable income",
      section: "Adjustments & Taxable Income",
      kind: "calculated",
      amountText: fmt(taxableIncome),
      irsAuthority: "IRC §63(a)",
      formulaTerms: [
        {
          targetFormId: "1040",
          targetLineId: "1040-11",
          lineCode: "11",
          label: "Adjusted gross income",
          amountText: fmt(adjustedGrossIncome),
          operator: "+",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-12",
          lineCode: "12",
          label: "Standard deduction",
          amountText: stdDeductionFormatted,
          operator: "−",
        },
        {
          targetFormId: "1040",
          targetLineId: "1040-15",
          lineCode: "15",
          label: "Taxable income (rounded to dollar)",
          amountText: fmt(taxableIncome),
          operator: "=",
        },
      ],
    },
  ];

  const scheduleCLines: readonly TaxFormLine[] = [
    {
      id: "schc-1",
      formId: "schedule_c",
      lineCode: "1",
      label: "Gross receipts or sales",
      section: "Part I — Income",
      kind: "source",
      amountText: fmt(scheduleCGross),
      irsAuthority: "IRC §61",
      sourceProof: {
        documentTitle: "May-Dec.pdf · Bank Deposit",
        documentType: "Bank Statement",
        pageLabel: "Page 14 of 18",
        boxLabel: "Stripe Merchant Payout",
        amountText: fmt(scheduleCGross),
        excerpt:
          "Reconciled business payout matching processor deposit statement.",
        irsAuthority: "IRC §61 · Schedule C Line 1",
        irsUrl: "https://www.irs.gov/forms-pubs/about-schedule-c-form-1040",
      },
    },
    {
      id: "schc-17",
      formId: "schedule_c",
      lineCode: "17",
      label: "Legal and professional services",
      section: "Part II — Expenses",
      kind: "source",
      amountText: "$1,250.00",
      irsAuthority: "IRC §162(a)",
      sourceProof: {
        documentTitle: "Jan-Apr.pdf · Bank Statement",
        documentType: "Bank Statement",
        pageLabel: "Page 7 of 12",
        boxLabel: "Harbor Legal Counsel LLP",
        amountText: "$1,250.00",
        excerpt:
          "Ordinary business counsel invoice paid from business checking.",
        irsAuthority: "IRC §162(a) · Ordinary & Necessary",
        irsUrl: "https://www.irs.gov/publications/p334",
      },
    },
    {
      id: "schc-18",
      formId: "schedule_c",
      lineCode: "18",
      label: "Office expense (software & supplies)",
      section: "Part II — Expenses",
      kind: "source",
      amountText: "$263.80",
      irsAuthority: "IRC §162(a)",
      sourceProof: {
        documentTitle: "Jan-Apr.pdf & Spouse-Jan-Apr.pdf",
        documentType: "Bank Statements",
        pageLabel: "p. 10 & p. 2",
        boxLabel: "Office Depot ($214.80) + Studio Design Tools ($49.00)",
        amountText: "$263.80",
        excerpt: "Combined verified supplies and software subscriptions.",
        irsAuthority: "IRC §162(a) · Schedule C Line 18",
        irsUrl: "https://www.irs.gov/publications/p334",
      },
    },
    {
      id: "schc-24a",
      formId: "schedule_c",
      lineCode: "24a",
      label: "Travel (airfare — receipt requested)",
      section: "Part II — Expenses",
      kind: "source",
      amountText: "$612.00",
      note: "Needs receipt verification",
      irsAuthority: "IRC §274(d)",
      sourceProof: {
        documentTitle: "May-Dec.pdf · Bank Statement",
        documentType: "Bank Statement",
        pageLabel: "Page 12 of 18",
        boxLabel: "Delta Air Lines",
        amountText: "$612.00",
        excerpt:
          "Flagged for business-purpose trip itinerary and receipt attachment.",
        irsAuthority: "IRC §274(d) · Travel Substantiation",
        irsUrl: "https://www.irs.gov/publications/p463",
      },
    },
    {
      id: "schc-27a",
      formId: "schedule_c",
      lineCode: "27a",
      label: "Other expenses (cloud hosting & postage)",
      section: "Part II — Expenses",
      kind: "source",
      amountText: "$223.40",
      irsAuthority: "IRC §162(a)",
      sourceProof: {
        documentTitle: "Jan-Apr.pdf & Spouse-May-Dec.pdf",
        documentType: "Bank Statements",
        pageLabel: "p. 3 & p. 5",
        boxLabel:
          "Acme Cloud Hosting ($185.00) + Local Postage & Shipping ($38.40)",
        amountText: "$223.40",
        excerpt:
          "Verified infrastructure hosting and business shipping expenses matching Books.",
        irsAuthority: "IRC §162(a) · Schedule C Part V",
        irsUrl: "https://www.irs.gov/publications/p334",
      },
    },
    {
      id: "schc-28",
      formId: "schedule_c",
      lineCode: "28",
      label: "Total expenses",
      section: "Part II — Expenses",
      kind: "calculated",
      amountText: fmt(scheduleCExpenses),
      irsAuthority: "Schedule C Line 28",
      formulaTerms: [
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-17",
          lineCode: "17",
          label: "Legal services",
          amountText: "$1,250.00",
          operator: "+",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-18",
          lineCode: "18",
          label: "Office & software",
          amountText: "$263.80",
          operator: "+",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-24a",
          lineCode: "24a",
          label: "Travel",
          amountText: "$612.00",
          operator: "+",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-27a",
          lineCode: "27a",
          label: "Hosting & postage",
          amountText: "$223.40",
          operator: "+",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-28",
          lineCode: "28",
          label: "Total expenses",
          amountText: fmt(scheduleCExpenses),
          operator: "=",
        },
      ],
    },
    {
      id: "schc-31",
      formId: "schedule_c",
      lineCode: "31",
      label: "Net profit (carries to Form 1040 Line 8)",
      section: "Net Profit",
      kind: "calculated",
      amountText: fmt(scheduleCNet),
      irsAuthority: "IRC §162 · Flows to Form 1040",
      formulaTerms: [
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-1",
          lineCode: "1",
          label: "Gross receipts",
          amountText: fmt(scheduleCGross),
          operator: "+",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-28",
          lineCode: "28",
          label: "Total expenses",
          amountText: fmt(scheduleCExpenses),
          operator: "−",
        },
        {
          targetFormId: "schedule_c",
          targetLineId: "schc-31",
          lineCode: "31",
          label: "Net profit",
          amountText: fmt(scheduleCNet),
          operator: "=",
        },
      ],
    },
  ];

  return [
    {
      id: "1040",
      formNumber: "Form 1040",
      title: `${String(taxYear)} U.S. Individual Income Tax Return`,
      subtitle:
        "Click any highlighted source amount to inspect its document, or any total to see its formula.",
      lineCountLabel: `${String(form1040Lines.length)} lines linked`,
      lines: form1040Lines,
    },
    {
      id: "schedule_c",
      formNumber: "Schedule C",
      title: `${String(taxYear)} Profit or Loss From Business`,
      subtitle:
        "Every business receipt and deduction ties directly to a bank statement page.",
      lineCountLabel: `${String(scheduleCLines.length)} lines linked`,
      lines: scheduleCLines,
    },
  ];
}
