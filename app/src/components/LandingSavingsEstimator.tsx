import { type ReactElement, useState } from "react";

import type { AppTab } from "../types/levi";

export interface LandingSavingsEstimatorProps {
  readonly onOpenDemo: (initialTab?: AppTab) => void;
}

interface PaidToolOption {
  readonly id: string;
  readonly label: string;
  readonly note: string;
  readonly annualDollars: number;
  readonly defaultSelected: boolean;
}

const PAID_TOOL_OPTIONS: readonly PaidToolOption[] = [
  {
    id: "consumer-filing",
    label: "Self-employed tax prep software",
    note: "Typical federal and Schedule C tier",
    annualDollars: 220,
    defaultSelected: true,
  },
  {
    id: "cloud-books",
    label: "Cloud bookkeeping subscription",
    note: "Monthly ledger and bank sync software",
    annualDollars: 420,
    defaultSelected: true,
  },
  {
    id: "ai-tax-wrapper",
    label: "Cloud AI tax assistant add-on",
    note: "Hosted research and document chat",
    annualDollars: 360,
    defaultSelected: false,
  },
  {
    id: "entity-prep",
    label: "S-Corp (1120-S) or Partnership (1065) worksheets",
    note: "Business K-1 and basis software tier",
    annualDollars: 850,
    defaultSelected: false,
  },
];

function formatDollars(amount: number): string {
  return `$${amount.toLocaleString("en-US")}`;
}

/** Annual software savings estimator comparing current tools vs. free local Levi. */
export function LandingSavingsEstimator({
  onOpenDemo,
}: LandingSavingsEstimatorProps): ReactElement {
  const [selectedIds, setSelectedIds] = useState<ReadonlySet<string>>(
    () =>
      new Set(
        PAID_TOOL_OPTIONS.filter((opt) => opt.defaultSelected).map(
          (opt) => opt.id,
        ),
      ),
  );

  const toggleOption = (id: string): void => {
    setSelectedIds((previous) => {
      const next = new Set(previous);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const annualSpend = PAID_TOOL_OPTIONS.reduce(
    (sum, opt) => (selectedIds.has(opt.id) ? sum + opt.annualDollars : sum),
    0,
  );

  return (
    <section
      id="savings-estimator"
      className="landing-section"
      aria-labelledby="savings-heading"
    >
      <div className="landing-section-head centered">
        <h2 id="savings-heading">Compare your annual tax software cost</h2>
        <p>
          Select the tools you pay for today. Levi prepares your books, Form
          1040, and K-1 worksheets locally at $0/yr (e-filing is separate).
        </p>
      </div>

      <div className="landing-savings-grid">
        <div
          className="landing-savings-options"
          role="group"
          aria-label="Current annual tax tools"
        >
          {PAID_TOOL_OPTIONS.map((option) => {
            const active = selectedIds.has(option.id);
            return (
              <button
                key={option.id}
                type="button"
                aria-pressed={active}
                className={`landing-savings-option${active ? " is-selected" : ""}`}
                onClick={() => {
                  toggleOption(option.id);
                }}
              >
                <span className="landing-savings-check" aria-hidden="true">
                  {active ? "✓" : "+"}
                </span>
                <span className="landing-savings-copy">
                  <strong>{option.label}</strong>
                  <span className="muted">{option.note}</span>
                </span>
                <span className="landing-savings-cost">
                  {formatDollars(option.annualDollars)}/yr
                </span>
              </button>
            );
          })}
        </div>

        <aside
          className="landing-savings-summary"
          aria-label="Estimated annual savings"
        >
          <span className="landing-savings-eyebrow">
            Estimated annual savings
          </span>
          <strong
            className="landing-savings-total"
            data-testid="savings-annual-total"
          >
            {formatDollars(annualSpend)}/yr
          </strong>
          <p className="muted">
            Current stack {formatDollars(annualSpend)}/yr vs.{" "}
            <strong>Levi $0/yr</strong> — includes Form 1040, Schedule C, 1120-S
            and 1065 K-1 worksheets, Consolidated 1099 extraction, local Tax
            RSI, and Local MCP support.
          </p>
          <div className="landing-savings-actions">
            <button
              type="button"
              className="btn-primary"
              onClick={() => {
                onOpenDemo("overview");
              }}
            >
              Open workspace →
            </button>
            <button
              type="button"
              className="btn-secondary"
              onClick={() => {
                onOpenDemo("forms");
              }}
            >
              Upload documents →
            </button>
          </div>
        </aside>
      </div>
    </section>
  );
}
