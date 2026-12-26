import type { ReactElement } from "react";

export type StatusTone = "green" | "blue" | "red";

export interface StatusPillProps {
  readonly tone: StatusTone;
  readonly label: string;
}

const TONE_CLASS: Record<StatusTone, string> = {
  green: "sev-green",
  blue: "sev-cleared",
  red: "sev-red",
};

/** Semantic uppercase status badge shared across verification and review views. */
export function StatusPill({ tone, label }: StatusPillProps): ReactElement {
  return <span className={`sev-pill ${TONE_CLASS[tone]}`}>{label}</span>;
}
