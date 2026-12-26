import { type ReactElement, useState } from "react";

import { formatErrorMessage } from "../../lib/errors";
import { initWorkspace, isTauriRuntime } from "../../lib/ipc";
import { buildUserProfilePayload } from "../../lib/profilePayload";
import { SectionCard } from "../SectionCard";
import { StepDeductionsAndPrivacy } from "./StepDeductionsAndPrivacy";
import { StepDependentsAndCare } from "./StepDependentsAndCare";
import { StepHouseholdStatus } from "./StepHouseholdStatus";
import { StepIncomeAndBusiness } from "./StepIncomeAndBusiness";
import { StepResidencyAndAddress } from "./StepResidencyAndAddress";
import { StepVaultAndYear } from "./StepVaultAndYear";
import type { OnboardingDraft, OnboardingHandlers } from "./onboardingTypes";

const WIZARD_STEPS: readonly string[] = [
  "1. Folder & Year",
  "2. Filing Status",
  "3. Address & State",
  "4. Dependents",
  "5. Income & Business",
  "6. Deductions & Privacy",
];

export interface OnboardingWizardProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
  readonly vaultYears: readonly number[];
  readonly onVaultUpdated: () => void;
  readonly onFinish: () => void;
}

/** Calm 6-step guided onboarding wizard saving cleanly to local `_levi/profile.json`. */
export function OnboardingWizard({
  draft,
  handlers,
  vaultYears,
  onVaultUpdated,
  onFinish,
}: OnboardingWizardProps): ReactElement {
  const [stepIndex, setStepIndex] = useState(0);
  const [isSaving, setIsSaving] = useState(false);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  const isLastStep = stepIndex === WIZARD_STEPS.length - 1;
  const progressPercent = Math.round(
    ((stepIndex + 1) / WIZARD_STEPS.length) * 100,
  );

  const handleComplete = async (): Promise<void> => {
    setErrorMessage(null);
    const trimmedRoot = draft.workspaceRoot.trim();
    if (!isTauriRuntime()) {
      setSaveMessage(
        `Setup applied for Tax Year ${String(draft.taxYear)} in this browser workspace. Local folder writes run in the desktop app.`,
      );
      onFinish();
      return;
    }
    if (trimmedRoot.length === 0) {
      setStepIndex(0);
      setErrorMessage("Choose your tax folder in Step 1 before saving.");
      return;
    }
    setIsSaving(true);
    try {
      await initWorkspace(
        trimmedRoot,
        draft.taxYear,
        buildUserProfilePayload(draft),
      );
      onVaultUpdated();
      onFinish();
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <SectionCard
      id="about-heading"
      title="Guided Tax Setup"
      description="Answer one short section at a time. Your details stay inside your own folder and build your exact federal checklist."
      badge={
        <span className="badge">
          Step {stepIndex + 1} of {WIZARD_STEPS.length}
        </span>
      }
    >
      <div className="wizard-progress-track" aria-hidden="true">
        <div
          className="wizard-progress-fill"
          style={{ width: `${String(progressPercent)}%` }}
        />
      </div>

      <div
        className="wizard-step-strip"
        role="tablist"
        aria-label="Onboarding steps"
      >
        {WIZARD_STEPS.map((label, index) => (
          <button
            key={label}
            type="button"
            role="tab"
            aria-selected={index === stepIndex}
            className={`pill-btn${index === stepIndex ? " active" : ""}`}
            onClick={() => {
              setStepIndex(index);
            }}
          >
            {index < stepIndex ? `✓ ${label}` : label}
          </button>
        ))}
      </div>

      {stepIndex === 0 && (
        <StepVaultAndYear
          draft={draft}
          handlers={handlers}
          vaultYears={vaultYears}
        />
      )}
      {stepIndex === 1 && (
        <StepHouseholdStatus draft={draft} handlers={handlers} />
      )}
      {stepIndex === 2 && (
        <StepResidencyAndAddress draft={draft} handlers={handlers} />
      )}
      {stepIndex === 3 && (
        <StepDependentsAndCare draft={draft} handlers={handlers} />
      )}
      {stepIndex === 4 && (
        <StepIncomeAndBusiness draft={draft} handlers={handlers} />
      )}
      {stepIndex === 5 && (
        <StepDeductionsAndPrivacy draft={draft} handlers={handlers} />
      )}

      {errorMessage !== null && (
        <div className="notice" role="alert">
          {errorMessage}
        </div>
      )}
      {saveMessage !== null && (
        <div className="check-row check-ok" role="status">
          <strong className="status-ok">{saveMessage}</strong>
        </div>
      )}

      <div className="wizard-footer">
        <button
          type="button"
          className="btn-secondary"
          disabled={stepIndex === 0}
          onClick={() => {
            setStepIndex((current) => Math.max(0, current - 1));
          }}
        >
          ← Previous
        </button>

        {isLastStep ? (
          <button
            type="button"
            className="btn-primary"
            disabled={isSaving}
            onClick={() => {
              void handleComplete();
            }}
          >
            {isSaving ? "Saving Setup…" : "Save Setup & Open Workspace →"}
          </button>
        ) : (
          <button
            type="button"
            className="btn-primary"
            onClick={() => {
              setStepIndex((current) =>
                Math.min(WIZARD_STEPS.length - 1, current + 1),
              );
            }}
          >
            Continue →
          </button>
        )}
      </div>
    </SectionCard>
  );
}
