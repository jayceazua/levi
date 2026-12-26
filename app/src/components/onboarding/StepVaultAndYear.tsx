import type { ReactElement } from "react";

import { FOLDER_STORAGE_OPTIONS } from "../../data/onboarding";
import { isTauriRuntime } from "../../lib/ipc";
import { pickLocalDirectory } from "../../lib/runtimeMode";
import {
  MAX_ARCHIVE_TAX_YEAR,
  MIN_ARCHIVE_TAX_YEAR,
  buildQuickPickYears,
  clampTaxYear,
} from "../../lib/taxYears";
import type { OnboardingDraft, OnboardingHandlers } from "./onboardingTypes";

export interface StepVaultAndYearProps {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
  readonly vaultYears: readonly number[];
}

/** Step 1 of 6: Pick vault folder and active tax year dynamically without a fixed year floor. */
export function StepVaultAndYear({
  draft,
  handlers,
  vaultYears,
}: StepVaultAndYearProps): ReactElement {
  const inDesktop = isTauriRuntime();
  const quickPickYears = buildQuickPickYears(vaultYears, draft.taxYear);

  const handleChooseFolder = async (): Promise<void> => {
    const picked = await pickLocalDirectory("Choose your Levi tax folder");
    if (picked !== null) {
      handlers.onWorkspaceRootChange(picked);
    }
  };

  return (
    <div className="stack-sm">
      <div className="wizard-intro">
        <h3>Where should Levi keep your tax files?</h3>
        <p className="muted">
          Your files stay on your computer—nothing is uploaded to our servers.
          Pick the tax year you want to work on today; you can add older years
          anytime in Year Vault.
        </p>
      </div>

      <div className="grid-2">
        {FOLDER_STORAGE_OPTIONS.map((option) => (
          <button
            key={option.id}
            type="button"
            className={`option${draft.storageChoice === option.id ? " selected" : ""}`}
            onClick={() => {
              handlers.onStorageChoiceChange(option.id);
            }}
          >
            <div className="row-between">
              <strong>{option.title}</strong>
              <span className="pill">{option.badge}</span>
            </div>
            <span className="muted">{option.description}</span>
            <code className="mono-sm">{option.hint}</code>
          </button>
        ))}
      </div>

      <div className="preview-box stack-sm">
        <label className="field">
          <span className="muted">Your tax folder path</span>
          <div className="wizard-input-row">
            <input
              type="text"
              placeholder={
                draft.storageChoice === "synced_cloud"
                  ? "~/Dropbox/Taxes"
                  : "~/Documents/Levi Taxes"
              }
              value={draft.workspaceRoot}
              onChange={(event) => {
                handlers.onWorkspaceRootChange(event.target.value);
              }}
            />
            {inDesktop && (
              <button
                type="button"
                className="btn-secondary"
                onClick={() => {
                  void handleChooseFolder();
                }}
              >
                Choose Folder…
              </button>
            )}
          </div>
        </label>

        <div className="field">
          <span className="muted">Which tax year are you starting with?</span>
          <div
            className="pills"
            role="radiogroup"
            aria-label="Primary tax year"
          >
            {quickPickYears.map((year) => (
              <button
                key={year}
                type="button"
                role="radio"
                aria-checked={draft.taxYear === year}
                className={`pill-btn${draft.taxYear === year ? " active" : ""}`}
                onClick={() => {
                  handlers.onSelectTaxYear(year);
                }}
              >
                {year}
              </button>
            ))}
            <input
              type="number"
              aria-label="Enter any tax year"
              className="year-number-input"
              min={MIN_ARCHIVE_TAX_YEAR}
              max={MAX_ARCHIVE_TAX_YEAR}
              value={draft.taxYear}
              onChange={(event) => {
                handlers.onSelectTaxYear(
                  clampTaxYear(Number(event.target.value)),
                );
              }}
            />
          </div>
        </div>
      </div>

      <div className="notice">
        Not ready to upload past years? Skip them for now — you can drop prior
        returns, W-2s, bank PDFs, or Excel books into{" "}
        <strong>Year Vault</strong> whenever you find them.
      </div>
    </div>
  );
}
