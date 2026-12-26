import type { ReactElement } from "react";

const MAX_VISIBLE_POLICIES = 6;

export interface ClassifierPoliciesBoxProps {
  readonly policies: readonly string[];
}

/** Displays standing user classification policies loaded from `_levi/classifier_data.md`. */
export function ClassifierPoliciesBox({
  policies,
}: ClassifierPoliciesBoxProps): ReactElement | null {
  if (policies.length === 0) {
    return null;
  }

  return (
    <div className="preview-box stack-xs">
      <div className="row-between">
        <strong>Your Saved Sorting Rules</strong>
        <span className="pill">{String(policies.length)} active</span>
      </div>
      {policies.slice(0, MAX_VISIBLE_POLICIES).map((policyText) => (
        <p key={policyText} className="muted mono-sm">
          {policyText}
        </p>
      ))}
    </div>
  );
}
