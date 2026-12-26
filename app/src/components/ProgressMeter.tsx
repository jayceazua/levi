import type { ReactElement } from "react";

export interface ProgressMeterProps {
  readonly label: string;
  readonly valueText: string;
  readonly percent: number;
  readonly tone?: "default" | "ok" | "warn" | undefined;
  readonly boxed?: boolean | undefined;
}

const VALUE_CLASS: Record<"default" | "ok" | "warn", string | undefined> = {
  default: undefined,
  ok: "status-ok",
  warn: "status-warn",
};

/** Reusable labeled progress bar shared by projections and workflow runner. */
export function ProgressMeter({
  label,
  valueText,
  percent,
  tone = "default",
  boxed = true,
}: ProgressMeterProps): ReactElement {
  const clamped = Math.max(0, Math.min(100, Math.round(percent)));
  const content = (
    <>
      <div className="row-between">
        <span className="muted">{label}</span>
        <strong className={VALUE_CLASS[tone]}>{valueText}</strong>
      </div>
      <div className="progress-track" aria-label={label}>
        <div
          className="progress-fill"
          style={{ width: `${String(clamped)}%` }}
        />
      </div>
    </>
  );
  return boxed ? <div className="preview-box">{content}</div> : content;
}
