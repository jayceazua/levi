import type { ReactElement } from "react";

export interface RangeSliderFieldProps {
  readonly label: string;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  readonly value: number;
  readonly formatValue: (value: number) => string;
  readonly onChange: (value: number) => void;
}

/** Accessible labeled range slider with live formatted readout. */
export function RangeSliderField({
  label,
  min,
  max,
  step,
  value,
  formatValue,
  onChange,
}: RangeSliderFieldProps): ReactElement {
  return (
    <label className="slider-row">
      <div className="row-between">
        <span>{label}</span>
        <strong className="mono-sm">{formatValue(value)}</strong>
      </div>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(event) => {
          onChange(Number(event.target.value));
        }}
      />
    </label>
  );
}
