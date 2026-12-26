import { type ReactElement, useState } from "react";

import { triggerBrowserDownload } from "../lib/browserDownload";
import type { WorkflowTemplate } from "../types/levi";
import { CitationPanel } from "./CitationBadge";
import { FormPackDagPanel } from "./FormPackDagPanel";
import { ProgressMeter } from "./ProgressMeter";
import { StepNavFooter } from "./StepNavFooter";

export interface WorkflowRunnerProps {
  readonly template: WorkflowTemplate;
  readonly taxYear: number;
  readonly onExit: () => void;
}

function buildWorkflowMemoMarkdown(
  template: WorkflowTemplate,
  taxYear: number,
): string {
  const stepLines = template.steps.map(
    (item, idx) =>
      `${String(idx + 1)}. [x] ${item.title} — ${item.detail} (${item.citations.map((cite) => cite.title).join("; ")})`,
  );
  return [
    `# ${template.title} (Tax Year ${String(taxYear)})`,
    `Forms: ${template.forms}`,
    "",
    "## Verified Checklist Steps",
    ...stepLines,
    "",
    "Generated locally by Levi (0 bytes uploaded). Not tax or legal advice.",
  ].join("\n");
}

/** Interactive step-by-step runner with primary citations, judgment pause points, and downloadable Markdown memo. */
export function WorkflowRunner({
  template,
  taxYear,
  onExit,
}: WorkflowRunnerProps): ReactElement {
  const [activeStepIndex, setActiveStepIndex] = useState(0);
  const [downloadedFile, setDownloadedFile] = useState<string | null>(null);
  const clampedIndex = Math.min(activeStepIndex, template.steps.length - 1);
  const step = template.steps[clampedIndex];
  const progressPercent = Math.round(
    ((clampedIndex + 1) / template.steps.length) * 100,
  );
  const isComplete = clampedIndex === template.steps.length - 1;

  const handleDownloadMemo = (): void => {
    const filename = `${template.id}_TY${String(taxYear)}_memo.md`;
    triggerBrowserDownload(
      filename,
      buildWorkflowMemoMarkdown(template, taxYear),
      "text/markdown;charset=utf-8",
    );
    setDownloadedFile(filename);
  };

  return (
    <section className="card" aria-labelledby="wf-run-heading">
      <div className="card-header">
        <div>
          <div className="pills">
            <span className="pill">{template.category}</span>
            <span className="pill">{template.forms}</span>
            <span className="pill">TY {taxYear}</span>
          </div>
          <h2 id="wf-run-heading" className="mt-xs">
            {template.title} — Step {clampedIndex + 1} of{" "}
            {template.steps.length}
          </h2>
        </div>
        <button type="button" className="btn-secondary" onClick={onExit}>
          ← All Workflows
        </button>
      </div>

      <ProgressMeter
        label="Workflow progress"
        valueText={`${String(progressPercent)}%`}
        percent={progressPercent}
        boxed={false}
      />

      <div className="wf-layout">
        <ol className="wf-step-list">
          {template.steps.map((stepItem, stepIndex) => {
            let stepStatus = "locked";
            if (stepIndex < clampedIndex) {
              stepStatus = "done";
            } else if (stepIndex === clampedIndex) {
              stepStatus = "current";
            }
            return (
              <li key={stepItem.title}>
                <button
                  type="button"
                  className={`wf-step-btn wf-${stepStatus}`}
                  onClick={() => {
                    setActiveStepIndex(stepIndex);
                  }}
                >
                  <span className="wf-dot">
                    {stepStatus === "done" ? "✓" : stepIndex + 1}
                  </span>
                  <span className="wf-step-title">{stepItem.title}</span>
                </button>
              </li>
            );
          })}
        </ol>

        <div className="stack-sm">
          {step !== undefined && (
            <>
              <div className="preview-box">
                <div className="row-between">
                  <strong>{step.title}</strong>
                  {step.needsJudgment && (
                    <span className="pill status-warn">
                      Human Judgment Required
                    </span>
                  )}
                </div>
                <p className="muted">{step.detail}</p>
              </div>
              <CitationPanel citations={step.citations} />
            </>
          )}

          <FormPackDagPanel formsLabel={template.forms} />

          {isComplete && (
            <div className="check-row check-ok" role="status">
              <div className="flag-row-body">
                <strong className="status-ok">
                  Checklist complete — ready to download
                </strong>
                <p className="muted">
                  {downloadedFile !== null
                    ? `Downloaded ${downloadedFile} locally (0 bytes uploaded).`
                    : `Click below to save your cited TY ${String(taxYear)} checklist memo locally.`}
                </p>
              </div>
              <button
                type="button"
                className="btn-primary"
                onClick={handleDownloadMemo}
              >
                Download Memo (.md)
              </button>
            </div>
          )}

          <StepNavFooter
            backLabel="← Previous step"
            nextLabel={
              isComplete ? "Workflow Complete" : "Approve & Next Step →"
            }
            backDisabled={clampedIndex === 0}
            nextDisabled={isComplete}
            onBack={() => {
              setActiveStepIndex((previousIndex) =>
                Math.max(0, previousIndex - 1),
              );
            }}
            onNext={() => {
              setActiveStepIndex((previousIndex) =>
                Math.min(template.steps.length - 1, previousIndex + 1),
              );
            }}
          />
        </div>
      </div>
    </section>
  );
}
