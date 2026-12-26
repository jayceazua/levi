import type { ReactElement } from "react";

export interface StepNavFooterProps {
  readonly backLabel?: string | undefined;
  readonly nextLabel?: string | undefined;
  readonly onBack?: (() => void) | undefined;
  readonly onNext?: (() => void) | undefined;
  readonly backDisabled?: boolean | undefined;
  readonly nextDisabled?: boolean | undefined;
}

/** Standard Back / Continue footer bar supporting single- or dual-action views. */
export function StepNavFooter({
  backLabel = "← Back",
  nextLabel = "Continue →",
  onBack,
  onNext,
  backDisabled = false,
  nextDisabled = false,
}: StepNavFooterProps): ReactElement {
  const rowClass = onBack === undefined ? "row-end" : "row-between";
  return (
    <div className={rowClass}>
      {onBack !== undefined && (
        <button
          type="button"
          className="btn-secondary"
          disabled={backDisabled}
          onClick={onBack}
        >
          {backLabel}
        </button>
      )}
      {onNext !== undefined && (
        <button
          type="button"
          className="btn-primary"
          disabled={nextDisabled}
          onClick={onNext}
        >
          {nextLabel}
        </button>
      )}
    </div>
  );
}
