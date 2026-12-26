import { getYearLaw, lookupStandardDeduction } from "../data/yearLaws";
import type { FilingStatus } from "../types/levi";
import { computeProgressiveFederalTax } from "./taxBrackets";

export interface ProjectionInputs {
  readonly w2Wages: number;
  readonly scheduleCNet: number;
  readonly k1PassThrough: number;
  readonly preTaxRetirement: number;
  readonly withholding: number;
}

interface ProjectionSliderSpec {
  readonly key: keyof ProjectionInputs;
  readonly label: string;
  readonly min: number;
  readonly max: number;
  readonly step: number;
}

export const INITIAL_PROJECTION_INPUTS: ProjectionInputs = {
  w2Wages: 185000,
  scheduleCNet: -15000,
  k1PassThrough: 25000,
  preTaxRetirement: 23500,
  withholding: 28000,
};

export const PROJECTION_SLIDERS: readonly ProjectionSliderSpec[] = [
  { key: "w2Wages", label: "W-2 Wages", min: 0, max: 500000, step: 1000 },
  {
    key: "scheduleCNet",
    label: "Schedule C Net Profit / (Loss)",
    min: -80000,
    max: 150000,
    step: 1000,
  },
  {
    key: "k1PassThrough",
    label: "1065 / 1120-S K-1 Pass-Through",
    min: -50000,
    max: 250000,
    step: 1000,
  },
  {
    key: "preTaxRetirement",
    label: "Pre-Tax Retirement (401k / SEP / Solo)",
    min: 0,
    max: 70000,
    step: 500,
  },
  {
    key: "withholding",
    label: "Total Withholding & Estimated Payments",
    min: 0,
    max: 150000,
    step: 500,
  },
];

interface ProjectionSummary {
  readonly standardDeduction: number;
  readonly agi: number;
  readonly taxable: number;
  readonly tax: number;
  readonly marginalRate: number;
  readonly effectiveRate: string;
  readonly refundOrOwed: number;
  readonly safeHarborPct: number;
}

export function fmtUsd(value: number): string {
  const formattedAbsoluteDollars = Math.abs(Math.round(value)).toLocaleString(
    "en-US",
  );
  return value < 0
    ? `-$${formattedAbsoluteDollars}`
    : `$${formattedAbsoluteDollars}`;
}

export function computeProjection(
  inputs: ProjectionInputs,
  taxYear: number,
  filing: FilingStatus,
): ProjectionSummary {
  const standardDeduction = lookupStandardDeduction(
    getYearLaw(taxYear),
    filing,
  );
  const agi = Math.max(
    0,
    inputs.w2Wages +
      inputs.scheduleCNet +
      inputs.k1PassThrough -
      inputs.preTaxRetirement,
  );
  const taxable = Math.max(0, agi - standardDeduction);
  const { tax: rawTax, marginalRate } = computeProgressiveFederalTax(
    taxYear,
    filing,
    taxable,
  );
  const tax = Math.round(rawTax);
  const effectiveRate = agi > 0 ? ((tax / agi) * 100).toFixed(1) : "0.0";
  const refundOrOwed = inputs.withholding - tax;
  const safeHarborPct =
    tax > 0 ? Math.min(125, Math.round((inputs.withholding / tax) * 100)) : 100;

  return {
    standardDeduction,
    agi,
    taxable,
    tax,
    marginalRate,
    effectiveRate,
    refundOrOwed,
    safeHarborPct,
  };
}
