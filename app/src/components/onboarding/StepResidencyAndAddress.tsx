import type { ReactElement } from "react";

import { ResidencyOverridePanel } from "../ResidencyOverridePanel";
import type { OnboardingDraft, OnboardingHandlers } from "./onboardingTypes";

export interface StepResidencyAndAddressProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
}

/** Step 3 of 6: Mailing address (apt isolated) plus current domicile vs. prior-year residence override. */
export function StepResidencyAndAddress({
  draft,
  handlers,
}: StepResidencyAndAddressProps): ReactElement {
  return (
    <div className="stack-sm">
      <div className="wizard-intro">
        <div className="row-between">
          <h3>Where do you receive IRS mail, and did you move states?</h3>
          <span className="pill status-ok">Local only · Never sent to AI</span>
        </div>
        <p className="muted">
          Keeping your apartment separate from your street and your current
          state of domicile separate from prior tax years stops silent rollover
          mistakes.
        </p>
      </div>

      <div className="grid-2">
        <label className="field">
          <span className="muted">Street address (optional for PDFs)</span>
          <input
            type="text"
            placeholder="Street number and name"
            value={draft.street}
            onChange={(event) => {
              handlers.onUpdateField("street", event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Apt / Unit (kept separate from street)</span>
          <input
            type="text"
            placeholder="Leave blank if none"
            value={draft.aptUnit}
            onChange={(event) => {
              handlers.onUpdateField("aptUnit", event.target.value);
            }}
          />
        </label>
      </div>

      <ResidencyOverridePanel
        city={draft.city}
        mailingState={draft.mailingState}
        postalCode={draft.postalCode}
        domicileState={draft.domicileState}
        priorYearResidenceState={draft.priorYearResidenceState}
        moveDate={draft.moveDate}
        overrideNote={draft.overrideNote}
        onCityChange={(value) => {
          handlers.onUpdateField("city", value);
        }}
        onMailingStateChange={(value) => {
          handlers.onUpdateField("mailingState", value);
        }}
        onPostalCodeChange={(value) => {
          handlers.onUpdateField("postalCode", value);
        }}
        onDomicileStateChange={(value) => {
          handlers.onUpdateField("domicileState", value);
        }}
        onPriorYearResidenceStateChange={(value) => {
          handlers.onUpdateField("priorYearResidenceState", value);
        }}
        onMoveDateChange={(value) => {
          handlers.onUpdateField("moveDate", value);
        }}
        onOverrideNoteChange={(value) => {
          handlers.onUpdateField("overrideNote", value);
        }}
      />
    </div>
  );
}
