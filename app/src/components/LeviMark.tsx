import type { ReactElement } from "react";

export const LEVI_BRAND_NAME = "levi";
export const LEVI_WORKSPACE_TITLE = "levi — Private U.S. Federal Tax Workspace";
export const LEVI_TAGLINE = "Private U.S. Federal Tax Workspace";

export interface LeviMarkProps {
  readonly compact?: boolean | undefined;
}

/** Flat architectural geometric Ledger-L monogram — crisp monochrome, zero gradients. */
export function LeviMark({ compact = false }: LeviMarkProps): ReactElement {
  const iconSize = compact ? 26 : 30;

  return (
    <span className={compact ? "logo logo-sm" : "logo"} aria-hidden="true">
      <svg
        width={iconSize}
        height={iconSize}
        viewBox="0 0 32 32"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
      >
        <rect width="32" height="32" rx="8" fill="var(--primary)" />
        <path d="M10 8.5H13.5V20H22V23.5H10V8.5Z" fill="var(--primary-fg)" />
        <rect
          x="18.5"
          y="8.5"
          width="3.5"
          height="3.5"
          rx="0.75"
          fill="var(--primary-fg)"
          fillOpacity="0.65"
        />
      </svg>
    </span>
  );
}

export interface LeviBrandLockupProps {
  readonly taxYear: number;
  readonly compact?: boolean | undefined;
}

/** Shared desktop and mobile brand lockup with flat geometric monogram and lowercase wordmark. */
export function LeviBrandLockup({
  taxYear,
  compact = false,
}: LeviBrandLockupProps): ReactElement {
  return (
    <div className={compact ? "sidebar-brand brand-compact" : "sidebar-brand"}>
      <LeviMark compact={compact} />
      <div>
        <strong className="sidebar-title brand-wordmark">
          {LEVI_BRAND_NAME}
        </strong>
        <div className="sidebar-sub">Tax Year {taxYear}</div>
      </div>
    </div>
  );
}
