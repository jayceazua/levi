import type { ReactElement } from "react";

import { LIFESTYLE_OPTIONS } from "../../data/onboarding";
import type { BusinessProfile } from "../../types/levi";
import { BusinessProfileCard } from "./BusinessProfileCard";
import {
  type OnboardingDraft,
  type OnboardingHandlers,
  createBlankBusinessProfile,
} from "./onboardingTypes";

const MAX_BUSINESS_ROWS = 4;

export interface StepIncomeAndBusinessProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
}

/** Step 5 of 6: Income source toggles, Schedule C business intake, and Form 1040 digital assets check. */
export function StepIncomeAndBusiness({
  draft,
  handlers,
}: StepIncomeAndBusinessProps): ReactElement {
  const hasScheduleC = draft.selectedLifestyleItems.has("schedule_c");

  const updateBusiness = <FieldKey extends keyof BusinessProfile>(
    targetIndex: number,
    fieldKey: FieldKey,
    fieldValue: BusinessProfile[FieldKey],
  ): void => {
    handlers.onUpdateField(
      "businessProfiles",
      draft.businessProfiles.map((business, businessIndex) =>
        businessIndex === targetIndex
          ? { ...business, [fieldKey]: fieldValue }
          : business,
      ),
    );
  };

  const handleAddBusiness = (): void => {
    if (draft.businessProfiles.length >= MAX_BUSINESS_ROWS) {
      return;
    }
    handlers.onUpdateField("businessProfiles", [
      ...draft.businessProfiles,
      createBlankBusinessProfile(),
    ]);
  };

  return (
    <div className="stack-sm">
      <div className="wizard-intro">
        <h3>What types of income did you have in {draft.taxYear}?</h3>
        <p className="muted">
          Select everything that applies. Follow-up questions only open for the
          items you pick.
        </p>
      </div>

      <div className="grid-3">
        {LIFESTYLE_OPTIONS.map((option) => (
          <button
            key={option.id}
            type="button"
            className={`option${draft.selectedLifestyleItems.has(option.id) ? " selected" : ""}`}
            onClick={() => {
              handlers.onToggleLifestyle(option.id);
              if (
                option.id === "schedule_c" &&
                !draft.selectedLifestyleItems.has("schedule_c") &&
                draft.businessProfiles.length === 0
              ) {
                handlers.onUpdateField("businessProfiles", [
                  createBlankBusinessProfile(),
                ]);
              }
            }}
          >
            <strong>{option.label}</strong>
            <span className="muted">{option.description}</span>
          </button>
        ))}
      </div>

      {hasScheduleC && (
        <div className="preview-box stack-sm">
          <div className="row-between">
            <strong>Schedule C Business Details</strong>
            <button
              type="button"
              className="btn-secondary"
              disabled={draft.businessProfiles.length >= MAX_BUSINESS_ROWS}
              onClick={handleAddBusiness}
            >
              + Add business
            </button>
          </div>
          {draft.businessProfiles.map((business, businessIndex) => (
            <BusinessProfileCard
              key={`biz-${String(businessIndex)}`}
              business={business}
              onUpdateField={(fieldKey, fieldValue) => {
                updateBusiness(businessIndex, fieldKey, fieldValue);
              }}
            />
          ))}
        </div>
      )}

      <div className="preview-box stack-xs">
        <strong>Required IRS Form 1040 Digital Assets Question</strong>
        <p className="muted">
          Did you receive, sell, exchange, or dispose of crypto/NFTs in{" "}
          {draft.taxYear}? Holding, own-wallet transfers, or non-taxable loans
          alone count as <strong>No</strong>.
        </p>
        <div className="pills" role="radiogroup" aria-label="Digital assets">
          <button
            type="button"
            role="radio"
            aria-checked={draft.digitalAssetsDisposed === false}
            className={`pill-btn${draft.digitalAssetsDisposed === false ? " active" : ""}`}
            onClick={() => {
              handlers.onUpdateField("digitalAssetsDisposed", false);
            }}
          >
            No (none / transfers or loans only)
          </button>
          <button
            type="button"
            role="radio"
            aria-checked={draft.digitalAssetsDisposed === true}
            className={`pill-btn${draft.digitalAssetsDisposed === true ? " active" : ""}`}
            onClick={() => {
              handlers.onUpdateField("digitalAssetsDisposed", true);
            }}
          >
            Yes (sold, swapped, or paid in crypto)
          </button>
        </div>
      </div>
    </div>
  );
}
