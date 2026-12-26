import { type ReactElement, useState } from "react";

import type { FilingStatus } from "../types/levi";
import { FederalDeadlinesPanel } from "./FederalDeadlinesPanel";
import { PaycheckCalculatorPanel } from "./PaycheckCalculatorPanel";
import { SectionCard } from "./SectionCard";
import { SelfEmploymentCalculatorPanel } from "./SelfEmploymentCalculatorPanel";
import { StepNavFooter } from "./StepNavFooter";

export interface CalculatorsCardProps {
  readonly taxYear: number;
  readonly filing: FilingStatus;
  readonly onBack: () => void;
}

type CalculatorMode = "self_employment" | "paycheck" | "deadlines";

const CALCULATOR_MODES: readonly {
  readonly id: CalculatorMode;
  readonly label: string;
}[] = [
  { id: "self_employment", label: "1099 SE & 1040-ES" },
  { id: "paycheck", label: "Paycheck & FICA" },
  { id: "deadlines", label: "Federal Deadlines" },
];

/** Thin mode switcher composing modular offline federal tax calculator panels. */
export function CalculatorsCard({
  taxYear,
  filing,
  onBack,
}: CalculatorsCardProps): ReactElement {
  const [activeMode, setActiveMode] =
    useState<CalculatorMode>("self_employment");

  return (
    <SectionCard
      id="calculators-heading"
      title={`Free Local Tax Calculators (TY ${String(taxYear)})`}
      description="Runs offline using 2018–2026 IRS and Social Security tables, with automatic weekend and holiday due-date adjustments."
      badge={<span className="badge">Works Offline</span>}
    >
      <div className="pills pills-nowrap" role="group" aria-label="Calculator">
        {CALCULATOR_MODES.map((modeOption) => (
          <button
            key={modeOption.id}
            type="button"
            className={`pill-btn${activeMode === modeOption.id ? " active" : ""}`}
            onClick={() => {
              setActiveMode(modeOption.id);
            }}
          >
            {modeOption.label}
          </button>
        ))}
      </div>

      {activeMode === "self_employment" && (
        <SelfEmploymentCalculatorPanel
          taxYear={taxYear}
          filingStatus={filing}
        />
      )}
      {activeMode === "paycheck" && (
        <PaycheckCalculatorPanel taxYear={taxYear} filingStatus={filing} />
      )}
      {activeMode === "deadlines" && (
        <FederalDeadlinesPanel taxYear={taxYear} />
      )}

      <StepNavFooter backLabel="Back: Projections" onBack={onBack} />
    </SectionCard>
  );
}
