import { type ReactElement, useState } from "react";

import { formatErrorMessage } from "../lib/errors";
import {
  defaultFormInputs,
  formatFormFieldLabel,
  formatFormPackHeading,
  resolveFormPackFilename,
} from "../lib/formCalculator";
import {
  type FormEvalResultResponse,
  evaluateFormPackIpc,
  isTauriRuntime,
} from "../lib/ipc";

export interface FormPackDagPanelProps {
  readonly formsLabel: string;
}

/** Focused live form calculator panel backed by the local desktop engine. */
export function FormPackDagPanel({
  formsLabel,
}: FormPackDagPanelProps): ReactElement {
  const formPackFile = resolveFormPackFilename(formsLabel);
  const [formInputs, setFormInputs] = useState<Record<string, string>>(() =>
    defaultFormInputs(formPackFile),
  );
  const [evaluationResult, setEvaluationResult] =
    useState<FormEvalResultResponse | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  const handleRecalculate = async (): Promise<void> => {
    setErrorMessage(null);
    if (!isTauriRuntime()) {
      setErrorMessage(
        "Live form recalculation runs in the desktop app on your device.",
      );
      return;
    }
    try {
      const evaluated = await evaluateFormPackIpc(formPackFile, formInputs);
      setEvaluationResult(evaluated);
    } catch (caughtError: unknown) {
      setEvaluationResult(null);
      setErrorMessage(formatErrorMessage(caughtError));
    }
  };

  return (
    <div className="preview-box stack-xs">
      <div className="row-between">
        <strong>
          Live Form Calculator ({formatFormPackHeading(formPackFile)})
        </strong>
        <button
          type="button"
          className="btn-secondary"
          onClick={() => {
            void handleRecalculate();
          }}
        >
          Recalculate
        </button>
      </div>
      <div className="grid-2">
        {Object.entries(formInputs).map(([inputKey, inputValue]) => (
          <label key={inputKey} className="field">
            <span className="muted">{formatFormFieldLabel(inputKey)}</span>
            <input
              type="text"
              inputMode="decimal"
              value={inputValue}
              onChange={(event) => {
                setFormInputs((previousInputs) => ({
                  ...previousInputs,
                  [inputKey]: event.target.value,
                }));
              }}
            />
          </label>
        ))}
      </div>
      {errorMessage !== null && (
        <div className="notice" role="alert">
          {errorMessage}
        </div>
      )}
      {evaluationResult !== null && (
        <div className="stack-xs">
          {Object.entries(evaluationResult.values).map(
            ([nodeId, nodeValue]) => (
              <div key={nodeId} className="row-between">
                <span>{formatFormFieldLabel(nodeId)}</span>
                <span className="mono-sm">${nodeValue}</span>
              </div>
            ),
          )}
        </div>
      )}
    </div>
  );
}
