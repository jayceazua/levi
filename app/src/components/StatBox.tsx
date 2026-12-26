import type { ReactElement } from "react";

export interface StatBoxProps {
  readonly label: string;
  readonly value: string | number;
  readonly tone?: "default" | "ok" | "warn" | undefined;
}

const VALUE_CLASS: Record<"default" | "ok" | "warn", string | undefined> = {
  default: undefined,
  ok: "status-ok",
  warn: "status-warn",
};

/** Shared key-metric box used across projection, ingest, and ledger panels. */
export function StatBox({
  label,
  value,
  tone = "default",
}: StatBoxProps): ReactElement {
  return (
    <div className="stat-box">
      <span className="muted">{label}</span>
      <strong className={VALUE_CLASS[tone]}>{value}</strong>
    </div>
  );
}
