export interface SCorpShareholderInput {
  readonly name: string;
  readonly ownership_pct: number;
  readonly beginning_stock_basis: number;
  readonly stock_contributions: number;
  readonly beginning_debt_basis: number;
}

export interface Form1120SInput {
  readonly tax_year: number;
  readonly entity_name: string;
  readonly gross_receipts: number;
  readonly cost_of_goods_sold: number;
  readonly officer_compensation: number;
  readonly other_deductions: number;
  readonly nondeductible_expenses: number;
  readonly total_distributions: number;
  readonly beginning_aaa: number;
  readonly shareholders: readonly SCorpShareholderInput[];
}

export interface SCorpShareholderK1 {
  readonly name: string;
  readonly ownership_pct: number;
  readonly box1_ordinary_income: number;
  readonly box16d_distributions: number;
  readonly box17a_qbi_income: number;
  readonly box17b_w2_wages: number;
  readonly basis_before_distributions: number;
  readonly ending_stock_basis: number;
  readonly excess_distribution_gain: number;
  readonly suspended_loss: number;
}

export interface SCorpVsScheduleCComparison {
  readonly pre_salary_profit: number;
  readonly schedule_c_se_tax: number;
  readonly scorp_payroll_fica: number;
  readonly estimated_payroll_tax_savings: number;
  readonly summary_note: string;
}

export interface Form1120SResult {
  readonly tax_year: number;
  readonly entity_name: string;
  readonly gross_profit: number;
  readonly officer_compensation: number;
  readonly total_deductions: number;
  readonly ordinary_business_income: number;
  readonly ending_aaa: number;
  readonly reasonable_comp_status: "ok" | "warning";
  readonly reasonable_comp_note: string;
  readonly shareholder_k1s: readonly SCorpShareholderK1[];
  readonly scorp_comparison: SCorpVsScheduleCComparison;
  readonly alerts: readonly string[];
}

export interface PartnershipPartnerInput {
  readonly name: string;
  readonly profit_pct: number;
  readonly guaranteed_payment: number;
  readonly is_general_partner: boolean;
  readonly beginning_capital: number;
  readonly capital_contributed: number;
  readonly distributions: number;
}

export interface Form1065Input {
  readonly tax_year: number;
  readonly entity_name: string;
  readonly gross_receipts: number;
  readonly cost_of_goods_sold: number;
  readonly other_deductions: number;
  readonly partners: readonly PartnershipPartnerInput[];
}

export interface PartnershipPartnerK1 {
  readonly name: string;
  readonly profit_pct: number;
  readonly box1_ordinary_income: number;
  readonly box4c_guaranteed_payments: number;
  readonly box14a_self_employment_earnings: number;
  readonly box19a_distributions: number;
  readonly box20z_qbi_income: number;
  readonly ending_capital: number;
}

export interface Form1065Result {
  readonly tax_year: number;
  readonly entity_name: string;
  readonly gross_profit: number;
  readonly total_guaranteed_payments: number;
  readonly total_deductions: number;
  readonly ordinary_business_income: number;
  readonly partner_k1s: readonly PartnershipPartnerK1[];
  readonly alerts: readonly string[];
}

export interface K1TransferPayload {
  readonly entityName: string;
  readonly sourceForm: "1120-S" | "1065";
  readonly box1Amount: number;
  readonly guaranteedPayment?: number | undefined;
}
