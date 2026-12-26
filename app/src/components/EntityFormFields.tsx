import type { ReactElement } from "react";

function parseNonNegative(raw: string): number {
  let cleaned = "";
  for (let idx = 0; idx < raw.length; idx += 1) {
    const ch = raw[idx] ?? "";
    if ((ch >= "0" && ch <= "9") || ch === "." || ch === "-") {
      cleaned += ch;
    }
  }
  const parsed = Number(cleaned);
  return Number.isFinite(parsed) ? Math.max(0, parsed) : 0;
}

export function EntityNumberField({
  label,
  value,
  max,
  onChange,
}: {
  readonly label: string;
  readonly value: number;
  readonly max?: number | undefined;
  readonly onChange: (nextValue: number) => void;
}): ReactElement {
  return (
    <label className="entity-field">
      <span>{label}</span>
      <input
        type="number"
        min={0}
        max={max}
        value={value}
        onChange={(event) => {
          const parsed = parseNonNegative(event.target.value);
          onChange(max !== undefined ? Math.min(max, parsed) : parsed);
        }}
      />
    </label>
  );
}

export function EntityKvBox({
  label,
  value,
  note,
}: {
  readonly label: string;
  readonly value: string;
  readonly note?: string | undefined;
}): ReactElement {
  return (
    <div className="entity-kv-box">
      <span>{label}</span>
      <strong>{value}</strong>
      {note !== undefined && <span className="muted">{note}</span>}
    </div>
  );
}
