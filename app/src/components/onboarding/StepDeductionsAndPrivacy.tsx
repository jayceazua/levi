import type { ReactElement } from "react";

import { DEDUCTION_TRIGGERS, PRIVACY_OPTIONS } from "../../data/onboarding";
import { computeActiveForms } from "../../lib/roadmap";
import type { OnboardingDraft, OnboardingHandlers } from "./onboardingTypes";

export interface StepDeductionsAndPrivacyProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
}

/** Step 6 of 6: Deduction & life-event triggers, privacy/AI mode, and live IRS form roadmap. */
export function StepDeductionsAndPrivacy({
  draft,
  handlers,
}: StepDeductionsAndPrivacyProps): ReactElement {
  const forms = computeActiveForms(
    draft.selectedLifestyleItems,
    draft.hasDependents || draft.dependents.length > 0,
    {
      taxYear: draft.taxYear,
      hasEducationExpenses: draft.hasEducationExpenses,
      hasForm8862: draft.hasForm8862,
      hasHsa: draft.hasHsa,
      hasMarketplace1095a: draft.hasMarketplace1095a,
      hasStudentLoanInterest: draft.hasStudentLoanInterest,
      hasDependentCareExpenses: draft.hasDependentCareExpenses,
      hasForm8332: draft.dependents.some(
        (dependent) => dependent.has_form_8332_release,
      ),
      hasForm2120: draft.dependents.some(
        (dependent) => dependent.has_multiple_support_agreement_2120,
      ),
    },
  );

  return (
    <div className="stack-sm">
      <div className="wizard-intro">
        <h3>Deductions, life events &amp; your privacy level</h3>
        <p className="muted">
          Check any special forms you received so Levi never misses a credit or
          triggers an IRS processing hold.
        </p>
      </div>

      <div className="preview-box stack-sm">
        <strong>Did any of these apply in {draft.taxYear}?</strong>
        <div className="grid-2">
          {DEDUCTION_TRIGGERS.map((trigger) => (
            <label key={trigger.field} className="muted check-inline">
              <input
                type="checkbox"
                checked={draft[trigger.field]}
                onChange={(event) => {
                  handlers.onUpdateField(trigger.field, event.target.checked);
                }}
              />{" "}
              {trigger.label}
            </label>
          ))}
        </div>
        {draft.hasMarketplace1095a && (
          <div className="notice">
            Marketplace Form 1095-A must be reconciled on Form 8962 — Levi will
            check for it before you export.
          </div>
        )}
      </div>

      <div className="preview-box stack-sm">
        <strong>Choose your AI &amp; privacy posture</strong>
        <div className="grid-3">
          {PRIVACY_OPTIONS.map((option) => (
            <button
              key={option.id}
              type="button"
              className={`option${draft.privacyMode === option.id ? " selected" : ""}`}
              onClick={() => {
                handlers.onPrivacyModeChange(option.id);
              }}
            >
              <strong>{option.label}</strong>
              <span className="pill">{option.badge}</span>
            </button>
          ))}
        </div>
      </div>

      <div className="preview-box roadmap-box">
        <div className="row-between">
          <strong className="roadmap-title">
            Your Personalized {draft.taxYear} Form Checklist
          </strong>
          <span className="muted">{forms.length} forms active</span>
        </div>
        <div className="pills">
          {forms.map((formName) => (
            <span key={formName} className="pill">
              {formName}
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}
