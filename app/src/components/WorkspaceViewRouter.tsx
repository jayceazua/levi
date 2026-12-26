import type { ReactElement } from "react";

import type { FirstPassSummary } from "../types/firstPass";
import type {
  AppTab,
  AuditTier,
  DemoMerchant,
  FlagSeverity,
  IngestReport,
  ReturnStatus,
  ReviewFlag,
  UserProfile,
} from "../types/levi";
import {
  AuditAndResearchRouter,
  isAuditAndResearchTab,
} from "./AuditAndResearchRouter";
import { BooksCard } from "./BooksCard";
import type {
  OnboardingDraft,
  OnboardingHandlers,
} from "./onboarding/onboardingTypes";
import { OverviewCard } from "./OverviewCard";
import { ReviewFlagsCard } from "./ReviewFlagsCard";
import { SetupAndToolsRouter, isSetupAndToolTab } from "./SetupAndToolsRouter";
import { TaxFormsCard } from "./TaxFormsCard";
import { YearVaultCard } from "./YearVaultCard";

export interface WorkspaceViewRouterProps {
  readonly activeTab: AppTab;
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
  readonly vaultYears: readonly number[];
  readonly extraDemoYears: readonly number[];
  readonly vaultRefreshTick: number;
  readonly sampleMode: boolean;
  readonly ingestReport: IngestReport | null;
  readonly firstPassSummary: FirstPassSummary | null;
  readonly activeWorkflowId: string | null;
  readonly returnStatus: ReturnStatus;
  readonly merchants: readonly DemoMerchant[];
  readonly reviewFlags: readonly ReviewFlag[];
  readonly redFlagCount: number;
  readonly conservativeCents: number;
  readonly privacyBadge: string;
  readonly onSelectTab: (tab: AppTab) => void;
  readonly onVaultUpdated: () => void;
  readonly onAddDemoYear: (year: number) => void;
  readonly onIngestComplete: (report: IngestReport) => void;
  readonly onFirstPassChange: (summary: FirstPassSummary | null) => void;
  readonly onReturnStatusChange: (status: ReturnStatus) => void;
  readonly onProfileLoaded: (profile: UserProfile) => void;
  readonly onStartWorkflow: (workflowId: string | null) => void;
  readonly onFlagSeverityChange: (
    flagId: string,
    severity: FlagSeverity,
  ) => void;
  readonly onMerchantTierChange: (merchantId: number, tier: AuditTier) => void;
}

/** Dispatches primary overview, books, forms, vault, and review tabs; delegates secondary routers cleanly. */
export function WorkspaceViewRouter(
  props: WorkspaceViewRouterProps,
): ReactElement {
  const { activeTab, draft, handlers } = props;
  const navigateTo = (targetTab: AppTab): (() => void) => {
    return () => {
      props.onSelectTab(targetTab);
    };
  };
  const resolvedDomicile = draft.domicileState || draft.mailingState;

  if (isAuditAndResearchTab(activeTab)) {
    return (
      <AuditAndResearchRouter
        activeTab={activeTab}
        draft={draft}
        vaultYears={props.vaultYears}
        resolvedDomicile={resolvedDomicile}
        ingestReport={props.ingestReport}
        firstPassSummary={props.firstPassSummary}
        activeWorkflowId={props.activeWorkflowId}
        onSelectTab={props.onSelectTab}
        onIngestComplete={props.onIngestComplete}
        onStartWorkflow={props.onStartWorkflow}
      />
    );
  }

  if (isSetupAndToolTab(activeTab)) {
    return (
      <SetupAndToolsRouter
        activeTab={activeTab}
        draft={draft}
        handlers={handlers}
        vaultYears={props.vaultYears}
        ingestReport={props.ingestReport}
        firstPassSummary={props.firstPassSummary}
        returnStatus={props.returnStatus}
        onReturnStatusChange={props.onReturnStatusChange}
        onVaultUpdated={props.onVaultUpdated}
        onSelectTab={props.onSelectTab}
        onProfileLoaded={props.onProfileLoaded}
      />
    );
  }

  switch (activeTab) {
    case "books":
      return (
        <BooksCard
          taxYear={draft.taxYear}
          ingestReport={props.ingestReport}
          onBack={navigateTo("vault")}
          onNext={navigateTo("forms")}
        />
      );
    case "forms":
      return (
        <TaxFormsCard
          taxYear={draft.taxYear}
          workspaceRoot={draft.workspaceRoot}
          filingStatus={draft.filingStatus}
          hasDependents={draft.hasDependents}
          domicileState={resolvedDomicile}
          priorYearResidenceState={draft.priorYearResidenceState}
          ingestReport={props.ingestReport}
          firstPass={props.firstPassSummary}
          onFirstPassChange={props.onFirstPassChange}
          onBack={navigateTo("books")}
          onGoExport={navigateTo("merchants")}
        />
      );
    case "vault":
      return (
        <YearVaultCard
          taxYear={draft.taxYear}
          workspaceRoot={draft.workspaceRoot}
          extraDemoYears={props.extraDemoYears}
          vaultRefreshTick={props.vaultRefreshTick}
          onVaultUpdated={props.onVaultUpdated}
          onAddDemoYear={props.onAddDemoYear}
          onSelectYear={handlers.onSelectTaxYear}
          onOpenBooks={navigateTo("books")}
          onBack={navigateTo("overview")}
        />
      );
    case "merchants":
      return (
        <ReviewFlagsCard
          flags={props.reviewFlags}
          merchants={props.merchants}
          onFlagSeverityChange={props.onFlagSeverityChange}
          onTierChange={props.onMerchantTierChange}
          onBack={navigateTo("forms")}
          onNext={navigateTo("export")}
        />
      );
    case "overview":
      return (
        <OverviewCard
          draft={draft}
          vaultYears={props.vaultYears}
          ingestReport={props.ingestReport}
          sampleMode={props.sampleMode}
          firstPassDocCount={props.firstPassSummary?.unique_files ?? 0}
          redFlagCount={props.redFlagCount}
          conservativeCents={props.conservativeCents}
          privacyBadge={props.privacyBadge}
          onSelectTab={props.onSelectTab}
        />
      );
  }
}
