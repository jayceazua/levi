import type { ReactElement } from "react";

import type { FirstPassSummary } from "../types/firstPass";
import type {
  AppTab,
  IngestReport,
  ReturnStatus,
  UserProfile,
} from "../types/levi";
import { CalculatorsCard } from "./CalculatorsCard";
import { ExportCard } from "./ExportCard";
import { OnboardingWizard } from "./onboarding/OnboardingWizard";
import type {
  OnboardingDraft,
  OnboardingHandlers,
} from "./onboarding/onboardingTypes";
import { PrivacyModeCard } from "./PrivacyModeCard";
import { ProjectionCard } from "./ProjectionCard";
import { SalesTaxCard } from "./SalesTaxCard";
import { StorageCard } from "./StorageCard";
import { VerificationCard } from "./VerificationCard";

export type SetupAndToolTab =
  | "calculators"
  | "sales_tax"
  | "projections"
  | "verify"
  | "export"
  | "onboarding"
  | "storage"
  | "privacy";

/** Narrows an AppTab to one of the setup, calculator, verification, or export tabs. */
export function isSetupAndToolTab(tab: AppTab): tab is SetupAndToolTab {
  return (
    tab === "calculators" ||
    tab === "sales_tax" ||
    tab === "projections" ||
    tab === "verify" ||
    tab === "export" ||
    tab === "onboarding" ||
    tab === "storage" ||
    tab === "privacy"
  );
}

export interface SetupAndToolsRouterProps {
  readonly activeTab: SetupAndToolTab;
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
  readonly vaultYears: readonly number[];
  readonly ingestReport: IngestReport | null;
  readonly firstPassSummary: FirstPassSummary | null;
  readonly returnStatus: ReturnStatus;
  readonly onReturnStatusChange: (status: ReturnStatus) => void;
  readonly onVaultUpdated: () => void;
  readonly onSelectTab: (tab: AppTab) => void;
  readonly onProfileLoaded: (profile: UserProfile) => void;
}

/** Dispatches setup, calculator, verification, and export views cleanly. */
export function SetupAndToolsRouter({
  activeTab,
  draft,
  handlers,
  vaultYears,
  ingestReport,
  firstPassSummary,
  returnStatus,
  onReturnStatusChange,
  onVaultUpdated,
  onSelectTab,
  onProfileLoaded,
}: SetupAndToolsRouterProps): ReactElement {
  const navigateTo = (targetTab: AppTab): (() => void) => {
    return () => {
      onSelectTab(targetTab);
    };
  };

  switch (activeTab) {
    case "calculators":
      return (
        <CalculatorsCard
          taxYear={draft.taxYear}
          filing={draft.filingStatus}
          onBack={navigateTo("projections")}
        />
      );
    case "sales_tax":
      return <SalesTaxCard onBack={navigateTo("onboarding")} />;
    case "projections":
      return (
        <ProjectionCard taxYear={draft.taxYear} filing={draft.filingStatus} />
      );
    case "verify":
      return (
        <VerificationCard
          onBack={navigateTo("merchants")}
          onNext={navigateTo("export")}
        />
      );
    case "export":
      return (
        <ExportCard
          taxYear={draft.taxYear}
          workspaceRoot={draft.workspaceRoot}
          ingestReport={ingestReport}
          firstPassSummary={firstPassSummary}
          returnStatus={returnStatus}
          onReturnStatusChange={onReturnStatusChange}
          street={draft.street}
          aptUnit={draft.aptUnit}
          city={draft.city}
          mailingState={draft.mailingState}
          postalCode={draft.postalCode}
          domicileState={draft.domicileState}
          priorYearResidenceState={draft.priorYearResidenceState}
          hasIpPin={draft.hasIpPin}
          onBack={navigateTo("merchants")}
          onOpenDiff={navigateTo("diff")}
        />
      );
    case "onboarding":
      return (
        <OnboardingWizard
          draft={draft}
          handlers={handlers}
          vaultYears={vaultYears}
          onVaultUpdated={onVaultUpdated}
          onFinish={navigateTo("overview")}
        />
      );
    case "storage":
      return (
        <StorageCard
          draft={draft}
          onStorageChange={handlers.onStorageChoiceChange}
          onWorkspaceRootChange={handlers.onWorkspaceRootChange}
          onProfileLoaded={onProfileLoaded}
          onVaultUpdated={onVaultUpdated}
          onBack={navigateTo("overview")}
          onNext={navigateTo("privacy")}
        />
      );
    case "privacy":
      return (
        <PrivacyModeCard
          mode={draft.privacyMode}
          provider={draft.aiProvider}
          workspaceRoot={draft.workspaceRoot}
          onModeChange={handlers.onPrivacyModeChange}
          onProviderChange={handlers.onAiProviderChange}
          onBack={navigateTo("storage")}
          onNext={navigateTo("overview")}
        />
      );
  }
}
