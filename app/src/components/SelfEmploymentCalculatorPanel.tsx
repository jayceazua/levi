import { type ReactElement, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import {
  computeSelfEmploymentSummary,
  mapSelfEmploymentResponse,
} from "../lib/calculators";
import { estimateSelfEmployment } from "../lib/ipc";
import { fmtUsd } from "../lib/projection";
import type { FilingStatus } from "../types/levi";
import { RangeSliderField } from "./RangeSliderField";
import { StatBox } from "./StatBox";

export interface SelfEmploymentCalculatorPanelProps {
  readonly taxYear: number;
  readonly filingStatus: FilingStatus;
}

/** Interactive 1099 self-employment tax and quarterly Form 1040-ES calculator panel. */
export function SelfEmploymentCalculatorPanel({
  taxYear,
  filingStatus,
}: SelfEmploymentCalculatorPanelProps): ReactElement {
  const [netBusinessProfit, setNetBusinessProfit] = useState(40000);
  const [priorW2SocialSecurityWages, setPriorW2SocialSecurityWages] =
    useState(110000);
  const [estimatedIncomeTax, setEstimatedIncomeTax] = useState(6000);

  const fallbackEstimate = computeSelfEmploymentSummary(
    taxYear,
    filingStatus,
    netBusinessProfit,
    priorW2SocialSecurityWages,
    estimatedIncomeTax,
  );

  const { data: estimate, isLive } = useTauriQuery({
    enabled: true,
    fallback: fallbackEstimate,
    dependencies: [
      taxYear,
      filingStatus,
      netBusinessProfit,
      priorW2SocialSecurityWages,
      estimatedIncomeTax,
    ],
    query: async () => {
      const response = await estimateSelfEmployment({
        taxYear,
        filing: filingStatus,
        netProfit: String(netBusinessProfit),
        priorW2SsWages: String(priorW2SocialSecurityWages),
        estimatedIncomeTax: String(estimatedIncomeTax),
      });
      return mapSelfEmploymentResponse(response);
    },
  });

  const totalTaxLabel =
    estimate.additionalMedicareTax > 0
      ? `Total SE (+${fmtUsd(estimate.additionalMedicareTax)} 0.9%)`
      : "Total Self-Employment Tax";

  return (
    <div className="stack-sm">
      <RangeSliderField
        label="Schedule C / 1099 Net Profit"
        value={netBusinessProfit}
        formatValue={fmtUsd}
        min={0}
        max={250000}
        step={1000}
        onChange={setNetBusinessProfit}
      />
      <RangeSliderField
        label="Existing W-2 Social Security Wages"
        value={priorW2SocialSecurityWages}
        formatValue={fmtUsd}
        min={0}
        max={250000}
        step={1000}
        onChange={setPriorW2SocialSecurityWages}
      />
      <RangeSliderField
        label="Estimated Federal Income Tax on Side Income"
        value={estimatedIncomeTax}
        formatValue={fmtUsd}
        min={0}
        max={60000}
        step={500}
        onChange={setEstimatedIncomeTax}
      />
      <div className="grid-4">
        <StatBox
          label="Taxable Self-Employment"
          value={fmtUsd(estimate.taxableEarnings)}
        />
        <StatBox
          label={totalTaxLabel}
          value={fmtUsd(estimate.totalSelfEmploymentTax)}
        />
        <StatBox
          label="Deductible Half (Base SE)"
          value={fmtUsd(estimate.deductibleHalfBaseTax)}
          tone="ok"
        />
        <StatBox
          label="Quarterly Form 1040-ES"
          value={fmtUsd(estimate.quarterlyEstimatedPayment)}
          tone="warn"
        />
      </div>
      <p className="muted">
        {isLive
          ? "Calculated locally on your device using official tax tables."
          : "Calculated live in your browser using official IRS & SSA tables — 0 bytes sent."}
      </p>
    </div>
  );
}
