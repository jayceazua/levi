import type { ReactElement } from "react";

import { FILING_OPTIONS, HOUSEHOLD_CHECKS } from "../../data/onboarding";
import { getYearLaw, lookupStandardDeduction } from "../../data/yearLaws";
import type { OnboardingDraft, OnboardingHandlers } from "./onboardingTypes";

export interface StepHouseholdStatusProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
}

/** Step 2 of 6: Guided filing status helper plus age 65+, blind, IP PIN, and Form 8862 checks. */
export function StepHouseholdStatus({
  draft,
  handlers,
}: StepHouseholdStatusProps): ReactElement {
  const law = getYearLaw(draft.taxYear);
  const isMarried =
    draft.filingStatus === "married_filing_jointly" ||
    draft.filingStatus === "married_filing_separately";
  const visibleChecks = HOUSEHOLD_CHECKS.filter(
    (check) => check.marriedOnly !== true || isMarried,
  );

  return (
    <div className="stack-sm">
      <div className="wizard-intro">
        <h3>How are you filing for {draft.taxYear}?</h3>
        <p className="muted">
          Your status on December 31, {draft.taxYear} sets your federal brackets
          and standard deduction automatically.
        </p>
      </div>

      <div className="grid-2">
        {FILING_OPTIONS.map((option) => {
          const deduction = lookupStandardDeduction(law, option.id);
          return (
            <button
              key={option.id}
              type="button"
              className={`option${draft.filingStatus === option.id ? " selected" : ""}`}
              onClick={() => {
                handlers.onFilingStatusChange(option.id);
              }}
            >
              <div className="row-between">
                <strong>{option.label}</strong>
                <span className="pill mono-sm">
                  ${deduction.toLocaleString("en-US")} std
                </span>
              </div>
              <span className="muted">{option.detail}</span>
            </button>
          );
        })}
      </div>

      <div className="preview-box stack-sm">
        <strong>
          Quick household checks (catches extra deductions &amp; rejects)
        </strong>
        <div className="grid-2">
          {visibleChecks.map((check) => (
            <label key={check.field} className="muted check-inline">
              <input
                type="checkbox"
                checked={draft[check.field]}
                onChange={(event) => {
                  handlers.onUpdateField(check.field, event.target.checked);
                }}
              />{" "}
              {check.label}
            </label>
          ))}
        </div>
      </div>
    </div>
  );
}
