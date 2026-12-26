import type { ReactElement } from "react";

import { US_STATE_OPTIONS } from "../data/usStates";

export interface ResidencyOverridePanelProps {
  readonly city: string;
  readonly mailingState: string;
  readonly postalCode: string;
  readonly domicileState: string;
  readonly priorYearResidenceState: string;
  readonly moveDate: string;
  readonly overrideNote: string;
  readonly onCityChange: (value: string) => void;
  readonly onMailingStateChange: (value: string) => void;
  readonly onPostalCodeChange: (value: string) => void;
  readonly onDomicileStateChange: (value: string) => void;
  readonly onPriorYearResidenceStateChange: (value: string) => void;
  readonly onMoveDateChange: (value: string) => void;
  readonly onOverrideNoteChange: (value: string) => void;
}

/** Structured mailing address fields plus current domicile vs. prior-year residence override. */
export function ResidencyOverridePanel({
  city,
  mailingState,
  postalCode,
  domicileState,
  priorYearResidenceState,
  moveDate,
  overrideNote,
  onCityChange,
  onMailingStateChange,
  onPostalCodeChange,
  onDomicileStateChange,
  onPriorYearResidenceStateChange,
  onMoveDateChange,
  onOverrideNoteChange,
}: ResidencyOverridePanelProps): ReactElement {
  const hasOverride =
    priorYearResidenceState.length > 0 &&
    domicileState.length > 0 &&
    priorYearResidenceState !== domicileState;

  return (
    <div className="stack-sm">
      <div className="grid-3">
        <label className="field">
          <span className="muted">City</span>
          <input
            type="text"
            value={city}
            placeholder="Springfield"
            onChange={(event) => {
              onCityChange(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Mailing State</span>
          <select
            className="select-full"
            value={mailingState}
            onChange={(event) => {
              onMailingStateChange(event.target.value);
            }}
          >
            <option value="">Select state…</option>
            {US_STATE_OPTIONS.map((stateOption) => (
              <option key={stateOption.code} value={stateOption.code}>
                {stateOption.code} — {stateOption.name}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span className="muted">ZIP Code</span>
          <input
            type="text"
            value={postalCode}
            placeholder="97401"
            onChange={(event) => {
              onPostalCodeChange(event.target.value);
            }}
          />
        </label>
      </div>

      <div className="preview-box stack-xs">
        <div className="row-between">
          <strong>State of Domicile vs. Prior-Year Residence</strong>
          {hasOverride && (
            <span className="pill status-warn">Override Active</span>
          )}
        </div>
        <p className="muted">
          Keep your current state of domicile separate from where you lived in a
          prior tax year so prior returns never inherit the wrong state.
        </p>
        <div className="grid-2">
          <label className="field">
            <span className="muted">Current State of Domicile</span>
            <select
              className="select-full"
              value={domicileState}
              onChange={(event) => {
                onDomicileStateChange(event.target.value);
              }}
            >
              <option value="">Same as mailing state</option>
              {US_STATE_OPTIONS.map((stateOption) => (
                <option key={stateOption.code} value={stateOption.code}>
                  {stateOption.code} — {stateOption.name}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            <span className="muted">
              Prior-Year State of Residence (Override)
            </span>
            <select
              className="select-full"
              value={priorYearResidenceState}
              onChange={(event) => {
                onPriorYearResidenceStateChange(event.target.value);
              }}
            >
              <option value="">Same as current domicile</option>
              {US_STATE_OPTIONS.map((stateOption) => (
                <option key={stateOption.code} value={stateOption.code}>
                  {stateOption.code} — {stateOption.name}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className="grid-2">
          <label className="field">
            <span className="muted">Move Date (optional)</span>
            <input
              type="date"
              value={moveDate}
              onChange={(event) => {
                onMoveDateChange(event.target.value);
              }}
            />
          </label>
          <label className="field">
            <span className="muted">Override Note (optional)</span>
            <input
              type="text"
              placeholder="e.g., Lived in CA during 2023, moved to OR"
              value={overrideNote}
              onChange={(event) => {
                onOverrideNoteChange(event.target.value);
              }}
            />
          </label>
        </div>
      </div>
    </div>
  );
}
