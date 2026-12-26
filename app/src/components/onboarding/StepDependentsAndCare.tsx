import type { ReactElement } from "react";

import { createBlankDependent } from "../../lib/creditsPreview";
import type { DependentProfile } from "../../types/levi";
import { DependentItemCard } from "./DependentItemCard";
import type { OnboardingDraft, OnboardingHandlers } from "./onboardingTypes";

const MAX_DEPENDENT_ROWS = 5;

export interface StepDependentsAndCareProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
}

/** Step 4 of 6: Smart-branching dependent builder (QC/QR, CTC/ODC, Form 8332, Form 2441). */
export function StepDependentsAndCare({
  draft,
  handlers,
}: StepDependentsAndCareProps): ReactElement {
  const updateDependent = <FieldKey extends keyof DependentProfile>(
    targetIndex: number,
    fieldKey: FieldKey,
    fieldValue: DependentProfile[FieldKey],
  ): void => {
    handlers.onUpdateField(
      "dependents",
      draft.dependents.map((item, itemIndex) =>
        itemIndex === targetIndex ? { ...item, [fieldKey]: fieldValue } : item,
      ),
    );
  };

  const handleToggleHasDependents = (nextValue: boolean): void => {
    handlers.onUpdateField("hasDependents", nextValue);
    if (nextValue && draft.dependents.length === 0) {
      handlers.onUpdateField("dependents", [createBlankDependent(0)]);
    }
    if (!nextValue) {
      handlers.onUpdateField("dependents", []);
      handlers.onUpdateField("hasDependentCareExpenses", false);
    }
  };

  const handleAddDependent = (): void => {
    if (draft.dependents.length >= MAX_DEPENDENT_ROWS) {
      return;
    }
    handlers.onUpdateField("dependents", [
      ...draft.dependents,
      createBlankDependent(draft.dependents.length),
    ]);
  };

  return (
    <div className="stack-sm">
      <div className="wizard-intro">
        <h3>Did you support any children or dependents in {draft.taxYear}?</h3>
        <p className="muted">
          Levi checks Child Tax Credit, Credit for Other Dependents, and Earned
          Income Credit eligibility using exact IRS residency and support tests.
        </p>
      </div>

      <div className="grid-2">
        <button
          type="button"
          className={`option${!draft.hasDependents ? " selected" : ""}`}
          onClick={() => {
            handleToggleHasDependents(false);
          }}
        >
          <strong>No dependents</strong>
          <span className="muted">Skip straight to income sources.</span>
        </button>
        <button
          type="button"
          className={`option${draft.hasDependents ? " selected" : ""}`}
          onClick={() => {
            handleToggleHasDependents(true);
          }}
        >
          <strong>Yes, I have children or dependents</strong>
          <span className="muted">
            Check CTC, ODC, student, and daycare credits.
          </span>
        </button>
      </div>

      {draft.hasDependents && (
        <div className="stack-sm">
          {draft.dependents.map((dependent, itemIndex) => (
            <DependentItemCard
              key={dependent.label}
              dependent={dependent}
              onUpdateField={(fieldKey, fieldValue) => {
                updateDependent(itemIndex, fieldKey, fieldValue);
              }}
              onRemove={() => {
                handlers.onUpdateField(
                  "dependents",
                  draft.dependents.filter(
                    (_dependent, currentIndex) => currentIndex !== itemIndex,
                  ),
                );
              }}
            />
          ))}

          <div className="row-between">
            <button
              type="button"
              className="btn-secondary"
              disabled={draft.dependents.length >= MAX_DEPENDENT_ROWS}
              onClick={handleAddDependent}
            >
              + Add another dependent (max {MAX_DEPENDENT_ROWS})
            </button>
            <label className="muted check-inline">
              <input
                type="checkbox"
                checked={draft.hasDependentCareExpenses}
                onChange={(event) => {
                  handlers.onUpdateField(
                    "hasDependentCareExpenses",
                    event.target.checked,
                  );
                }}
              />{" "}
              Paid daycare / after-school care (Form 2441)
            </label>
          </div>
        </div>
      )}
    </div>
  );
}
