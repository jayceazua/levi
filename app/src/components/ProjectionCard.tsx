import { type ReactElement, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import { estimateIncomeTax } from "../lib/ipc";
import {
  INITIAL_PROJECTION_INPUTS,
  PROJECTION_SLIDERS,
  type ProjectionInputs,
  computeProjection,
  fmtUsd,
} from "../lib/projection";
import type { FilingStatus } from "../types/levi";
import { ProgressMeter } from "./ProgressMeter";
import { RangeSliderField } from "./RangeSliderField";
import { SectionCard } from "./SectionCard";
import { StatBox } from "./StatBox";

export interface ProjectionCardProps {
  readonly taxYear: number;
  readonly filing: FilingStatus;
}

interface ProjectionDisplayMetrics {
  readonly agi: number;
  readonly taxable: number;
  readonly federalTax: number;
  readonly effectiveRate: number | string;
  readonly marginalRate: number;
  readonly refundOrOwed: number;
  readonly stdDed: number;
  readonly safeHarbor: number;
}

function resolveProjectionDisplay(
  liveEstimate: Awaited<ReturnType<typeof estimateIncomeTax>> | null,
  fallbackSummary: ReturnType<typeof computeProjection>,
  projectedGrossIncome: number,
  preTaxRetirement: number,
  withholding: number,
): ProjectionDisplayMetrics {
  if (liveEstimate === null) {
    return {
      agi: fallbackSummary.agi,
      taxable: fallbackSummary.taxable,
      federalTax: fallbackSummary.tax,
      effectiveRate: fallbackSummary.effectiveRate,
      marginalRate: fallbackSummary.marginalRate,
      refundOrOwed: fallbackSummary.refundOrOwed,
      stdDed: fallbackSummary.standardDeduction,
      safeHarbor: fallbackSummary.safeHarborPct,
    };
  }
  const federalTax = Number(liveEstimate.federal_tax);
  return {
    agi: Math.max(0, projectedGrossIncome - preTaxRetirement),
    taxable: Number(liveEstimate.taxable_income),
    federalTax,
    effectiveRate: Math.round(Number(liveEstimate.effective_rate) * 1000) / 10,
    marginalRate: Number(liveEstimate.marginal_rate),
    refundOrOwed: Number(liveEstimate.refund_or_owed),
    stdDed: Number(liveEstimate.standard_deduction),
    safeHarbor:
      federalTax > 0
        ? Math.min(200, Math.round((withholding / federalTax) * 100))
        : fallbackSummary.safeHarborPct,
  };
}

/** Interactive what-if tax estimator backed by exact Rust `estimate_income_tax` IPC in desktop mode. */
export function ProjectionCard({
  taxYear,
  filing,
}: ProjectionCardProps): ReactElement {
  const [inputs, setInputs] = useState<ProjectionInputs>(
    INITIAL_PROJECTION_INPUTS,
  );
  const fallbackSummary = computeProjection(inputs, taxYear, filing);
  const projectedGrossIncome =
    inputs.w2Wages + inputs.scheduleCNet + inputs.k1PassThrough;

  const { data: liveEstimate, isLive } = useTauriQuery({
    enabled: true,
    fallback: null,
    dependencies: [
      taxYear,
      filing,
      projectedGrossIncome,
      inputs.preTaxRetirement,
      inputs.withholding,
    ],
    query: () =>
      estimateIncomeTax({
        taxYear,
        filing,
        grossIncome: String(projectedGrossIncome),
        preTaxDeductions: String(inputs.preTaxRetirement),
        withholding: String(inputs.withholding),
      }),
  });

  const display = resolveProjectionDisplay(
    liveEstimate,
    fallbackSummary,
    projectedGrossIncome,
    inputs.preTaxRetirement,
    inputs.withholding,
  );
  const displayAgi = display.agi;
  const displayTaxable = display.taxable;
  const displayFederalTax = display.federalTax;
  const displayEffectiveRate = display.effectiveRate;
  const displayMarginalRate = display.marginalRate;
  const displayRefundOrOwed = display.refundOrOwed;
  const displayStdDed = display.stdDed;
  const displaySafeHarbor = display.safeHarbor;

  return (
    <SectionCard
      id="proj-heading"
      title={`Interactive Tax Projection (${String(taxYear)})`}
      description={`What-if planner across W-2, freelance, and business income using the ${String(taxYear)} standard deduction (${fmtUsd(displayStdDed)}).`}
      badge={
        <span className="badge">
          {isLive ? "Live · Private" : "Local Calculator"}
        </span>
      }
    >
      <div className="grid-4">
        <StatBox label="Projected AGI" value={fmtUsd(displayAgi)} />
        <StatBox label="Taxable Income" value={fmtUsd(displayTaxable)} />
        <StatBox
          label="Est. Federal Tax"
          value={`${fmtUsd(displayFederalTax)} (${String(displayEffectiveRate)}%)`}
        />
        <StatBox
          label={displayRefundOrOwed >= 0 ? "Est. Refund" : "Est. Balance Due"}
          value={fmtUsd(displayRefundOrOwed)}
          tone={displayRefundOrOwed >= 0 ? "ok" : "warn"}
        />
      </div>

      <div className="stack-sm">
        {PROJECTION_SLIDERS.map((spec) => (
          <RangeSliderField
            key={spec.key}
            label={spec.label}
            min={spec.min}
            max={spec.max}
            step={spec.step}
            value={inputs[spec.key]}
            formatValue={fmtUsd}
            onChange={(nextValue) => {
              setInputs((previousInputs) => ({
                ...previousInputs,
                [spec.key]: nextValue,
              }));
            }}
          />
        ))}
      </div>

      <div className="grid-2">
        <ProgressMeter
          label="Marginal Tax Bracket"
          valueText={`${String(Math.round(displayMarginalRate * 100))}%`}
          percent={(displayMarginalRate / 0.37) * 100}
        />
        <ProgressMeter
          label="Withholding Coverage vs. Est. Tax"
          valueText={`${String(displaySafeHarbor)}%`}
          percent={displaySafeHarbor}
          tone={displaySafeHarbor >= 100 ? "ok" : "warn"}
        />
      </div>
    </SectionCard>
  );
}
