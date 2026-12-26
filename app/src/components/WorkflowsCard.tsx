import type { ReactElement } from "react";

import { WORKFLOW_TEMPLATES } from "../data/workflows";
import type { FilingStatus } from "../types/levi";
import { TaxResearchPanel } from "./TaxResearchPanel";
import { WorkflowCatalog } from "./WorkflowCatalog";
import { WorkflowRunner } from "./WorkflowRunner";

export interface WorkflowsCardProps {
  readonly taxYear: number;
  readonly workspaceRoot: string | null;
  readonly filingStatus: FilingStatus;
  readonly domicileState: string;
  readonly priorYearResidenceState: string;
  readonly activeWorkflowId: string | null;
  readonly onStartWorkflow: (id: string | null) => void;
}

/** Combines Interactive Cited Tax Research Q&A with the searchable Workflows catalog and runner. */
export function WorkflowsCard({
  taxYear,
  workspaceRoot,
  filingStatus,
  domicileState,
  priorYearResidenceState,
  activeWorkflowId,
  onStartWorkflow,
}: WorkflowsCardProps): ReactElement {
  const activeTemplate =
    activeWorkflowId !== null
      ? WORKFLOW_TEMPLATES.find((item) => item.id === activeWorkflowId)
      : undefined;

  if (activeTemplate !== undefined) {
    return (
      <WorkflowRunner
        key={activeTemplate.id}
        template={activeTemplate}
        taxYear={taxYear}
        onExit={() => {
          onStartWorkflow(null);
        }}
      />
    );
  }

  return (
    <div className="stack-md">
      <TaxResearchPanel
        taxYear={taxYear}
        workspaceRoot={workspaceRoot}
        filingStatus={filingStatus}
        domicileState={domicileState}
        priorYearResidenceState={priorYearResidenceState}
      />
      <WorkflowCatalog
        onStartWorkflow={(id) => {
          onStartWorkflow(id);
        }}
      />
    </div>
  );
}
