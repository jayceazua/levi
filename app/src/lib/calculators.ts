/**
 * Browser-only floating-point preview helpers used solely when running outside
 * the Tauri v2 desktop shell.
 *
 * On desktop, calculator panels invoke the exact `Decimal` Rust implementations
 * in `core/src/calculators.rs` via `app/src/lib/ipc.ts`.
 */

import { getYearLaw } from "../data/yearLaws";
import type { FilingStatus } from "../types/levi";
import type {
  PaycheckEstimateResponse,
  SelfEmploymentEstimateResponse,
} from "./ipc";
import { computeProgressiveFederalTax } from "./taxBrackets";

export {
  type FederalDeadlineRow,
  getFederalDeadlines,
  mapDeadlineResponses,
} from "./deadlines";

export interface SelfEmploymentDisplay {
  readonly taxableEarnings: number;
  readonly additionalMedicareTax: number;
  readonly totalSelfEmploymentTax: number;
  readonly deductibleHalfBaseTax: number;
  readonly quarterlyEstimatedPayment: number;
}

export interface PaycheckDisplay {
  readonly grossPerPeriod: number;
  readonly socialSecurityPerPeriod: number;
  readonly medicarePerPeriod: number;
  readonly federalWithholdingPerPeriod: number;
  readonly netTakeHomePerPeriod: number;
}

const SINGLE_ADDITIONAL_MEDICARE_THRESHOLD = 200000;
const JOINT_ADDITIONAL_MEDICARE_THRESHOLD = 250000;
const SEPARATE_ADDITIONAL_MEDICARE_THRESHOLD = 125000;
const NET_SELF_EMPLOYMENT_FACTOR = 0.9235;
const SELF_EMPLOYMENT_SOCIAL_SECURITY_RATE = 0.124;
const SELF_EMPLOYMENT_MEDICARE_RATE = 0.029;
const ADDITIONAL_MEDICARE_RATE = 0.009;
const EMPLOYEE_SOCIAL_SECURITY_RATE = 0.062;
const EMPLOYEE_MEDICARE_RATE = 0.0145;

function additionalMedicareThreshold(filingStatus: FilingStatus): number {
  if (
    filingStatus === "married_filing_jointly" ||
    filingStatus === "qualifying_surviving_spouse"
  ) {
    return JOINT_ADDITIONAL_MEDICARE_THRESHOLD;
  }
  if (filingStatus === "married_filing_separately") {
    return SEPARATE_ADDITIONAL_MEDICARE_THRESHOLD;
  }
  return SINGLE_ADDITIONAL_MEDICARE_THRESHOLD;
}

export function computeSelfEmploymentSummary(
  taxYear: number,
  filingStatus: FilingStatus,
  netBusinessProfit: number,
  priorW2SocialSecurityWages: number,
  estimatedIncomeTax: number,
): SelfEmploymentDisplay {
  const yearLaw = getYearLaw(taxYear);
  const taxableEarnings =
    Math.max(0, netBusinessProfit) * NET_SELF_EMPLOYMENT_FACTOR;
  const safeW2Wages = Math.max(0, priorW2SocialSecurityWages);
  const remainingSocialSecurityCap = Math.max(
    0,
    yearLaw.ssWageBase - safeW2Wages,
  );
  const socialSecurityTax =
    Math.min(taxableEarnings, remainingSocialSecurityCap) *
    SELF_EMPLOYMENT_SOCIAL_SECURITY_RATE;
  const medicareTax = taxableEarnings * SELF_EMPLOYMENT_MEDICARE_RATE;
  const threshold = additionalMedicareThreshold(filingStatus);
  const additionalMedicareEarnings = Math.min(
    taxableEarnings,
    Math.max(0, safeW2Wages + taxableEarnings - threshold),
  );
  const additionalMedicareTax =
    additionalMedicareEarnings * ADDITIONAL_MEDICARE_RATE;
  const baseSelfEmploymentTax = socialSecurityTax + medicareTax;
  const totalSelfEmploymentTax = baseSelfEmploymentTax + additionalMedicareTax;
  return {
    taxableEarnings,
    additionalMedicareTax,
    totalSelfEmploymentTax,
    deductibleHalfBaseTax: baseSelfEmploymentTax / 2,
    quarterlyEstimatedPayment:
      (totalSelfEmploymentTax + Math.max(0, estimatedIncomeTax)) / 4,
  };
}

export function computePaycheckPreview(
  taxYear: number,
  filingStatus: FilingStatus,
  annualSalary: number,
  payPeriods: number,
): PaycheckDisplay {
  const yearLaw = getYearLaw(taxYear);
  const periodCount = Math.max(1, payPeriods);
  const grossPerPeriod = annualSalary / periodCount;
  const annualSocialSecurity =
    Math.min(annualSalary, yearLaw.ssWageBase) * EMPLOYEE_SOCIAL_SECURITY_RATE;
  const addMedThreshold = additionalMedicareThreshold(filingStatus);
  const annualMedicare =
    annualSalary * EMPLOYEE_MEDICARE_RATE +
    Math.max(0, annualSalary - addMedThreshold) * ADDITIONAL_MEDICARE_RATE;
  const standardDeduction =
    filingStatus === "qualifying_surviving_spouse"
      ? yearLaw.standardDeduction.married_filing_jointly
      : yearLaw.standardDeduction[filingStatus];
  const taxableIncome = Math.max(0, annualSalary - standardDeduction);
  const annualFederalTax = computeProgressiveFederalTax(
    taxYear,
    filingStatus,
    taxableIncome,
  ).tax;
  const socialSecurityPerPeriod = annualSocialSecurity / periodCount;
  const medicarePerPeriod = annualMedicare / periodCount;
  const federalWithholdingPerPeriod = annualFederalTax / periodCount;
  return {
    grossPerPeriod,
    socialSecurityPerPeriod,
    medicarePerPeriod,
    federalWithholdingPerPeriod,
    netTakeHomePerPeriod:
      grossPerPeriod -
      socialSecurityPerPeriod -
      medicarePerPeriod -
      federalWithholdingPerPeriod,
  };
}

export function mapSelfEmploymentResponse(
  response: SelfEmploymentEstimateResponse,
): SelfEmploymentDisplay {
  return {
    taxableEarnings: Number(response.taxable_se_earnings),
    additionalMedicareTax: Number(response.additional_medicare_tax),
    totalSelfEmploymentTax: Number(response.total_se_tax),
    deductibleHalfBaseTax: Number(response.deductible_half),
    quarterlyEstimatedPayment: Number(response.quarterly_estimated_payment),
  };
}

export function mapPaycheckResponse(
  response: PaycheckEstimateResponse,
): PaycheckDisplay {
  return {
    grossPerPeriod: Number(response.gross_pay),
    socialSecurityPerPeriod: Number(response.social_security),
    medicarePerPeriod: Number(response.medicare),
    federalWithholdingPerPeriod: Number(response.federal_withholding),
    netTakeHomePerPeriod: Number(response.net_pay),
  };
}
