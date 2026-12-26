import type { ReactElement } from "react";

import type { ThemeMode } from "../types/levi";

export interface ThemeToggleProps {
  readonly mode: ThemeMode;
  readonly onChange: (next: ThemeMode) => void;
}

const OPTIONS: readonly { readonly id: ThemeMode; readonly label: string }[] = [
  { id: "light", label: "Light" },
  { id: "dark", label: "Dark" },
  { id: "system", label: "Auto" },
];

/** Compact segmented theme switcher toggling Warm Civic Editorial and Obsidian Pro Dark. */
export function ThemeToggle({
  mode,
  onChange,
}: ThemeToggleProps): ReactElement {
  return (
    <div className="theme-toggle" role="group" aria-label="Color theme">
      {OPTIONS.map((themeOption) => (
        <button
          key={themeOption.id}
          type="button"
          className={`theme-btn${mode === themeOption.id ? " active" : ""}`}
          onClick={() => {
            onChange(themeOption.id);
          }}
        >
          {themeOption.label}
        </button>
      ))}
    </div>
  );
}
