import { type ReactElement, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import {
  computePaycheckPreview,
  mapPaycheckResponse,
} from "../lib/calculators";
import { estimatePaycheck } from "../lib/ipc";
import { fmtUsd } from "../lib/projection";
import type { FilingStatus } from "../types/levi";
import { RangeSliderField } from "./RangeSliderField";
import { StatBox } from "./StatBox";

const BIWEEKLY_PAY_PERIODS = 26;

export interface PaycheckCalculatorPanelProps {
  readonly taxYear: number;
  readonly filingStatus: FilingStatus;
}

/** Interactive biweekly paycheck and FICA withholding calculator panel. */
export function PaycheckCalculatorPanel({
  taxYear,
  filingStatus,
}: PaycheckCalculatorPanelProps): ReactElement {
  const [annualSalary, setAnnualSalary] = useState(140000);

  const fallbackEstimate = computePaycheckPreview(
    taxYear,
    filingStatus,
    annualSalary,
    BIWEEKLY_PAY_PERIODS,
  );

  const { data: estimate, isLive } = useTauriQuery({
    enabled: true,
    fallback: fallbackEstimate,
    dependencies: [taxYear, filingStatus, annualSalary],
    query: async () => {
      const response = await estimatePaycheck({
        taxYear,
        filing: filingStatus,
        annualSalary: String(annualSalary),
        ytdGrossBefore: "0",
        payPeriods: BIWEEKLY_PAY_PERIODS,
        perPeriodPreTax: "0",
      });
      return mapPaycheckResponse(response);
    },
  });

  const combinedMedicareAndFederal =
    estimate.medicarePerPeriod + estimate.federalWithholdingPerPeriod;

  return (
    <div className="stack-sm">
      <RangeSliderField
        label="Annual Gross Salary (Biweekly · 26 periods)"
        value={annualSalary}
        formatValue={fmtUsd}
        min={20000}
        max={400000}
        step={2000}
        onChange={setAnnualSalary}
      />
      <div className="grid-4">
        <StatBox
          label="Gross / Paycheck"
          value={fmtUsd(estimate.grossPerPeriod)}
        />
        <StatBox
          label="Social Security"
          value={fmtUsd(estimate.socialSecurityPerPeriod)}
        />
        <StatBox
          label="Medicare + Federal Est."
          value={fmtUsd(combinedMedicareAndFederal)}
        />
        <StatBox
          label="Estimated Take-Home"
          value={fmtUsd(estimate.netTakeHomePerPeriod)}
          tone="ok"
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
