import type { ReactElement } from "react";

import type { FirstPassSummary } from "../types/firstPass";
import type { AppTab, IngestReport } from "../types/levi";
import { CreditsAndLawsCard } from "./CreditsAndLawsCard";
import { KnowledgeCard } from "./KnowledgeCard";
import type { OnboardingDraft } from "./onboarding/onboardingTypes";
import { WorkflowsCard } from "./WorkflowsCard";
import { WorkspaceCard } from "./WorkspaceCard";
import { YearDiffCard } from "./YearDiffCard";

export type AuditAndResearchTab =
  "workflows" | "credits" | "diff" | "knowledge" | "workspace";

/** Narrows an AppTab to one of the audit, rule-research, or ingest workspace tabs. */
export function isAuditAndResearchTab(tab: AppTab): tab is AuditAndResearchTab {
  return (
    tab === "workflows" ||
    tab === "credits" ||
    tab === "diff" ||
    tab === "knowledge" ||
    tab === "workspace"
  );
}

export interface AuditAndResearchRouterProps {
  readonly activeTab: AuditAndResearchTab;
  readonly draft: OnboardingDraft;
  readonly vaultYears: readonly number[];
  readonly resolvedDomicile: string;
  readonly ingestReport: IngestReport | null;
  readonly firstPassSummary: FirstPassSummary | null;
  readonly activeWorkflowId: string | null;
  readonly onSelectTab: (tab: AppTab) => void;
  readonly onIngestComplete: (report: IngestReport) => void;
  readonly onStartWorkflow: (workflowId: string | null) => void;
}

/** Dispatches workflow, rule-law, year-diff, knowledge graph, and raw ingest views. */
export function AuditAndResearchRouter({
  activeTab,
  draft,
  vaultYears,
  resolvedDomicile,
  ingestReport,
  firstPassSummary,
  activeWorkflowId,
  onSelectTab,
  onIngestComplete,
  onStartWorkflow,
}: AuditAndResearchRouterProps): ReactElement {
  const navigateTo = (targetTab: AppTab): (() => void) => {
    return () => {
      onSelectTab(targetTab);
    };
  };

  switch (activeTab) {
    case "workflows":
      return (
        <WorkflowsCard
          taxYear={draft.taxYear}
          workspaceRoot={
            draft.workspaceRoot.trim().length > 0 ? draft.workspaceRoot : null
          }
          filingStatus={draft.filingStatus}
          domicileState={resolvedDomicile}
          priorYearResidenceState={draft.priorYearResidenceState}
          activeWorkflowId={activeWorkflowId}
          onStartWorkflow={onStartWorkflow}
        />
      );
    case "credits":
      return (
        <CreditsAndLawsCard
          taxYear={draft.taxYear}
          filing={draft.filingStatus}
          hasDependents={draft.hasDependents}
          hasEducationExpenses={draft.hasEducationExpenses}
          hasForm8862={draft.hasForm8862}
          onBack={navigateTo("diff")}
          onNext={navigateTo("verify")}
        />
      );
    case "diff":
      return (
        <YearDiffCard
          taxYear={draft.taxYear}
          workspaceRoot={draft.workspaceRoot}
          vaultYears={vaultYears}
          domicileState={resolvedDomicile}
          priorYearResidenceState={draft.priorYearResidenceState}
          overrideNote={draft.overrideNote}
          loadedDocumentNames={
            firstPassSummary?.organized_documents.map((doc) => doc.filename) ??
            []
          }
          onBack={navigateTo("merchants")}
          onNext={navigateTo("credits")}
        />
      );
    case "knowledge":
      return (
        <KnowledgeCard
          taxYear={draft.taxYear}
          workspaceRoot={
            draft.workspaceRoot.trim().length > 0 ? draft.workspaceRoot : null
          }
          ingestReport={ingestReport}
          onBack={navigateTo("verify")}
          onNext={navigateTo("workflows")}
        />
      );
    case "workspace":
      return (
        <WorkspaceCard
          taxYear={draft.taxYear}
          selected={draft.selectedLifestyleItems}
          ingestReport={ingestReport}
          onIngestComplete={onIngestComplete}
          onBack={navigateTo("books")}
          onNext={navigateTo("forms")}
        />
      );
  }
}
