import type { ReactElement } from "react";

import type { WorkflowTemplate } from "../types/levi";

export interface WorkflowTemplateCardProps {
  readonly template: WorkflowTemplate;
  readonly expanded: boolean;
  readonly onToggleExpand: () => void;
  readonly onStart: () => void;
}

/** Single catalog row showing workflow metadata, optional step preview, and launch button. */
export function WorkflowTemplateCard({
  template,
  expanded,
  onToggleExpand,
  onStart,
}: WorkflowTemplateCardProps): ReactElement {
  return (
    <article className="wf-card">
      <div className="wf-card-main">
        <div className="wf-card-body">
          <div className="pills">
            <strong>{template.title}</strong>
            <span className="pill">{template.forms}</span>
          </div>
          <p className="muted">{template.description}</p>
          <button type="button" className="link-btn" onClick={onToggleExpand}>
            {expanded
              ? "Hide steps ▴"
              : `View ${String(template.steps.length)} steps ▾`}
          </button>
        </div>
        <button
          type="button"
          className="btn-secondary wf-start-btn"
          onClick={onStart}
        >
          ▶ Start workflow
        </button>
      </div>
      {expanded && (
        <ol className="wf-preview-steps">
          {template.steps.map((step) => (
            <li key={step.title}>
              <span>{step.title}</span>
              {step.needsJudgment && (
                <span className="pill status-warn">Judgment</span>
              )}
            </li>
          ))}
        </ol>
      )}
    </article>
  );
}
