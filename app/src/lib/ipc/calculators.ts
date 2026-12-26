/** Tax calculators, federal deadlines, sales tax nexus, and dependent credit IPC wrappers. */

import { invoke } from "@tauri-apps/api/core";

import type { UserProfile } from "../../types/levi";

export interface SalesOrderPayload {
  readonly state: string;
  readonly subtotal: string;
  readonly tax_collected: string;
  readonly channel: "direct" | "marketplace_facilitator";
}

export interface StateNexusRulePayload {
  readonly state: string;
  readonly sales_threshold: string;
  readonly txn_threshold: number | null;
  readonly dor_portal_url: string;
}

export interface StateNexusSummaryResponse {
  readonly state: string;
  readonly gross_sales: string;
  readonly direct_sales: string;
  readonly marketplace_sales: string;
  readonly direct_tax_collected: string;
  readonly order_count: number;
  readonly max_threshold_pct: string;
  readonly status: "safe" | "approaching" | "triggered";
  readonly dor_portal_url: string;
}

export interface IncomeTaxEstimateResponse {
  readonly tax_year: number;
  readonly standard_deduction: string;
  readonly taxable_income: string;
  readonly federal_tax: string;
  readonly marginal_rate: string;
  readonly effective_rate: string;
  readonly refund_or_owed: string;
}

export interface PaycheckEstimateResponse {
  readonly gross_pay: string;
  readonly social_security: string;
  readonly medicare: string;
  readonly federal_withholding: string;
  readonly net_pay: string;
}

export interface SelfEmploymentEstimateResponse {
  readonly taxable_se_earnings: string;
  readonly social_security_tax: string;
  readonly medicare_tax: string;
  readonly additional_medicare_tax: string;
  readonly total_se_tax: string;
  readonly deductible_half: string;
  readonly quarterly_estimated_payment: string;
}

export interface TaxDeadlineResponse {
  readonly due_date: string;
  readonly label: string;
  readonly form_ref: string;
}

export interface DependentEvaluationResponse {
  readonly label: string;
  readonly qualifies_as_qualifying_child: boolean;
  readonly qualifies_as_qualifying_relative: boolean;
  readonly eligible_for_ctc: boolean;
  readonly eligible_for_odc: boolean;
  readonly notes: readonly string[];
}

export interface HeadOfHouseholdResponse {
  readonly qualifies: boolean;
  readonly qualifying_total_dollars: number;
  readonly taxpayer_share_percent: string;
  readonly notes: readonly string[];
}

export interface NonProCreditsReportResponse {
  readonly tax_year: number;
  readonly dependents: readonly DependentEvaluationResponse[];
  readonly head_of_household: HeadOfHouseholdResponse | null;
  readonly schedule_3a_required: boolean;
  readonly education_ssn_required: boolean;
  readonly qualifying_relative_limit: string | null;
  readonly requires_form_8862: boolean;
  readonly alerts: readonly string[];
  readonly nights_in_year: number;
  readonly qualifying_children_count: number;
}

export function evaluateSalesTaxNexus(
  orders: readonly SalesOrderPayload[],
  rules: readonly StateNexusRulePayload[],
): Promise<readonly StateNexusSummaryResponse[]> {
  return invoke<readonly StateNexusSummaryResponse[]>(
    "evaluate_sales_tax_nexus",
    { orders, rules },
  );
}

export function estimateIncomeTax(params: {
  readonly taxYear: number;
  readonly filing: string;
  readonly grossIncome: string;
  readonly preTaxDeductions: string;
  readonly withholding: string;
  readonly rulesDir?: string | null;
}): Promise<IncomeTaxEstimateResponse> {
  return invoke<IncomeTaxEstimateResponse>("estimate_income_tax", {
    taxYear: params.taxYear,
    filing: params.filing,
    grossIncome: params.grossIncome,
    preTaxDeductions: params.preTaxDeductions,
    withholding: params.withholding,
    rulesDir: params.rulesDir ?? null,
  });
}

export function estimatePaycheck(params: {
  readonly taxYear: number;
  readonly filing: string;
  readonly annualSalary: string;
  readonly ytdGrossBefore: string;
  readonly payPeriods: number;
  readonly perPeriodPreTax: string;
  readonly rulesDir?: string | null;
}): Promise<PaycheckEstimateResponse> {
  return invoke<PaycheckEstimateResponse>("estimate_paycheck", {
    taxYear: params.taxYear,
    filing: params.filing,
    annualSalary: params.annualSalary,
    ytdGrossBefore: params.ytdGrossBefore,
    payPeriods: params.payPeriods,
    perPeriodPreTax: params.perPeriodPreTax,
    rulesDir: params.rulesDir ?? null,
  });
}

export function estimateSelfEmployment(params: {
  readonly taxYear: number;
  readonly filing: string;
  readonly netProfit: string;
  readonly priorW2SsWages: string;
  readonly estimatedIncomeTax: string;
  readonly rulesDir?: string | null;
}): Promise<SelfEmploymentEstimateResponse> {
  return invoke<SelfEmploymentEstimateResponse>("estimate_self_employment", {
    taxYear: params.taxYear,
    filing: params.filing,
    netProfit: params.netProfit,
    priorW2SsWages: params.priorW2SsWages,
    estimatedIncomeTax: params.estimatedIncomeTax,
    rulesDir: params.rulesDir ?? null,
  });
}

export function getFederalDeadlinesIpc(
  taxYear: number,
): Promise<readonly TaxDeadlineResponse[]> {
  return invoke<readonly TaxDeadlineResponse[]>("federal_deadlines", {
    taxYear,
  });
}

export function evaluateCreditsAndDependentsIpc(
  taxYear: number,
  profile: UserProfile,
  rulesDir?: string | null,
): Promise<NonProCreditsReportResponse> {
  return invoke<NonProCreditsReportResponse>(
    "evaluate_credits_and_dependents",
    { taxYear, profile, rulesDir: rulesDir ?? null },
  );
}
