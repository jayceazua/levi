import type { Form1065Input, Form1120SInput } from "../types/passthrough";

export function buildForm1120SInput(args: {
  readonly taxYear: number;
  readonly entityName: string;
  readonly grossReceipts: number;
  readonly officerComp: number;
  readonly otherDeductions: number;
  readonly distributions: number;
  readonly beginningBasis: number;
  readonly beginningAaa: number;
}): Form1120SInput {
  return {
    tax_year: args.taxYear,
    entity_name: args.entityName.trim() || "S-Corporation",
    gross_receipts: args.grossReceipts,
    cost_of_goods_sold: 0,
    officer_compensation: args.officerComp,
    other_deductions: args.otherDeductions,
    nondeductible_expenses: 0,
    total_distributions: args.distributions,
    beginning_aaa: args.beginningAaa,
    shareholders: [
      {
        name: "Primary Shareholder (100%)",
        ownership_pct: 100,
        beginning_stock_basis: args.beginningBasis,
        stock_contributions: 0,
        beginning_debt_basis: 0,
      },
    ],
  };
}

export function buildForm1065Input(args: {
  readonly taxYear: number;
  readonly entityName: string;
  readonly grossReceipts: number;
  readonly otherDeductions: number;
  readonly managingPct: number;
  readonly guaranteedPayment: number;
  readonly managingDist: number;
  readonly sampleMode: boolean;
}): Form1065Input {
  const limitedPct = Math.max(0, Math.min(100, 100 - args.managingPct));
  return {
    tax_year: args.taxYear,
    entity_name: args.entityName.trim() || "Partnership LLC",
    gross_receipts: args.grossReceipts,
    cost_of_goods_sold: 0,
    other_deductions: args.otherDeductions,
    partners: [
      {
        name: "Managing Member (General)",
        profit_pct: args.managingPct,
        guaranteed_payment: args.guaranteedPayment,
        is_general_partner: true,
        beginning_capital: args.sampleMode ? 50_000 : 0,
        capital_contributed: 0,
        distributions: args.managingDist,
      },
      {
        name: "Passive Investor (Limited)",
        profit_pct: limitedPct,
        guaranteed_payment: 0,
        is_general_partner: false,
        beginning_capital: args.sampleMode ? 40_000 : 0,
        capital_contributed: 0,
        distributions: args.sampleMode ? 20_000 : 0,
      },
    ],
  };
}
