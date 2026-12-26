import { type ReactElement, useEffect, useState } from "react";

import { LandingPage } from "./components/LandingPage";
import { MobileBottomNav } from "./components/MobileBottomNav";
import { Sidebar } from "./components/Sidebar";
import { SummaryStrip } from "./components/SummaryStrip";
import { Topbar } from "./components/Topbar";
import { WorkspaceSubnav } from "./components/WorkspaceSubnav";
import { WorkspaceViewRouter } from "./components/WorkspaceViewRouter";
import { useMerchantAndFlagState } from "./hooks/useMerchantAndFlagState";
import { useOnboardingDraft } from "./hooks/useOnboardingDraft";
import { useSavedFirstPass } from "./hooks/useSavedFirstPass";
import { useVaultYears } from "./hooks/useVaultYears";
import { useWorkspaceMetrics } from "./hooks/useWorkspaceMetrics";
import { useWorkspaceRouting } from "./hooks/useWorkspaceRouting";
import { isTauriRuntime } from "./lib/ipc";
import { getLocalSnapshot } from "./lib/localSnapshot";
import { isSamplePreviewMode } from "./lib/runtimeMode";
import { applyThemeMode, loadThemeMode } from "./lib/theme";
import { PAGE_TITLES, resolveSummaryStripCopy } from "./lib/workspaceShell";
import type { IngestReport, ReturnStatus, ThemeMode } from "./types/levi";

const LOCAL_SNAPSHOT = getLocalSnapshot();
const IN_TAURI_RUNTIME = isTauriRuntime();
const SAMPLE_MODE = isSamplePreviewMode();

/** Top-level workspace shell composing sidebar, topbar, mobile nav, and routed views. */
export function App(): ReactElement {
  const routing = useWorkspaceRouting(IN_TAURI_RUNTIME, SAMPLE_MODE);
  const { draft, handlers, applyLoadedProfile } =
    useOnboardingDraft(SAMPLE_MODE);
  const [themeMode, setThemeMode] = useState<ThemeMode>(loadThemeMode);
  const [vaultRefreshTick, setVaultRefreshTick] = useState(0);
  const [extraDemoYears, setExtraDemoYears] = useState<readonly number[]>([]);
  const [ingestReport, setIngestReport] = useState<IngestReport | null>(null);
  const [firstPassSummary, setFirstPassSummary] = useSavedFirstPass(
    draft.workspaceRoot,
    draft.taxYear,
  );
  const [activeWorkflowId, setActiveWorkflowId] = useState<string | null>(null);
  const [returnStatusByYear, setReturnStatusByYear] = useState<
    Readonly<Record<number, ReturnStatus>>
  >({});
  const { merchants, reviewFlags, changeMerchantTier, changeFlagSeverity } =
    useMerchantAndFlagState(SAMPLE_MODE, ingestReport, firstPassSummary);

  useEffect(() => {
    applyThemeMode(themeMode);
  }, [themeMode]);

  const { years: vaultYears } = useVaultYears(
    draft.workspaceRoot,
    SAMPLE_MODE,
    vaultRefreshTick,
    extraDemoYears,
  );
  const metrics = useWorkspaceMetrics(
    draft.workspaceRoot,
    draft.privacyMode,
    routing.activeTab,
    SAMPLE_MODE,
    merchants,
    reviewFlags,
    ingestReport,
  );

  const handleAddDemoYear = (year: number): void => {
    setExtraDemoYears((previous) =>
      previous.includes(year) ? previous : [...previous, year],
    );
  };

  if (routing.showLanding) {
    return (
      <LandingPage
        taxYear={draft.taxYear}
        themeMode={themeMode}
        onThemeChange={setThemeMode}
        onOpenDemo={routing.openDemo}
      />
    );
  }

  const goHomeHandler = IN_TAURI_RUNTIME ? undefined : routing.goHome;
  const summaryCopy = resolveSummaryStripCopy(
    SAMPLE_MODE,
    LOCAL_SNAPSHOT?.summaryStrip,
    ingestReport?.reconciliation.delta ?? null,
    ingestReport?.transactions.length ?? 0,
  );
  const activeReturnStatus: ReturnStatus =
    returnStatusByYear[draft.taxYear] ?? "draft";

  return (
    <div className="app-layout">
      <Sidebar
        activeTab={routing.activeTab}
        taxYear={draft.taxYear}
        redFlagCount={metrics.redFlagCount}
        privacyBadge={metrics.activePrivacyBadge}
        showSalesTax={draft.selectedLifestyleItems.has("sales_tax_seller")}
        onSelect={routing.setActiveTab}
        onGoHome={goHomeHandler}
      />

      <main className="main-pane">
        <Topbar
          title={PAGE_TITLES[routing.activeTab]}
          privacyBadge={metrics.activePrivacyBadge}
          taxYear={draft.taxYear}
          vaultYears={vaultYears}
          themeMode={themeMode}
          onThemeChange={setThemeMode}
          onOpenPrivacy={() => {
            routing.setActiveTab("privacy");
          }}
          onTaxYearChange={handlers.onSelectTaxYear}
          onGoHome={goHomeHandler}
        />

        <WorkspaceSubnav
          activeTab={routing.activeTab}
          onSelect={routing.setActiveTab}
        />

        {metrics.showSummaryStrip && (
          <SummaryStrip
            conservativeCents={metrics.conservativeCents}
            conservativeCount={metrics.conservativeCount}
            demoRefundDollars={metrics.demoRefundDollars}
            {...summaryCopy}
          />
        )}

        <WorkspaceViewRouter
          activeTab={routing.activeTab}
          draft={draft}
          handlers={handlers}
          vaultYears={vaultYears}
          extraDemoYears={extraDemoYears}
          vaultRefreshTick={vaultRefreshTick}
          sampleMode={SAMPLE_MODE}
          ingestReport={ingestReport}
          firstPassSummary={firstPassSummary}
          activeWorkflowId={activeWorkflowId}
          returnStatus={activeReturnStatus}
          merchants={merchants}
          reviewFlags={reviewFlags}
          redFlagCount={metrics.redFlagCount}
          conservativeCents={metrics.conservativeCents}
          privacyBadge={metrics.activePrivacyBadge}
          onSelectTab={routing.setActiveTab}
          onVaultUpdated={() => {
            setVaultRefreshTick((tick) => tick + 1);
          }}
          onAddDemoYear={handleAddDemoYear}
          onIngestComplete={setIngestReport}
          onFirstPassChange={setFirstPassSummary}
          onReturnStatusChange={(nextStatus) => {
            setReturnStatusByYear((previous) => ({
              ...previous,
              [draft.taxYear]: nextStatus,
            }));
          }}
          onProfileLoaded={applyLoadedProfile}
          onStartWorkflow={setActiveWorkflowId}
          onFlagSeverityChange={changeFlagSeverity}
          onMerchantTierChange={changeMerchantTier}
        />

        <footer className="footer">
          <span>levi</span>
          <span>Not tax or legal advice.</span>
        </footer>
      </main>

      <MobileBottomNav
        activeTab={routing.activeTab}
        redFlagCount={metrics.redFlagCount}
        showSalesTax={draft.selectedLifestyleItems.has("sales_tax_seller")}
        themeMode={themeMode}
        onThemeChange={setThemeMode}
        onSelect={routing.setActiveTab}
        onGoHome={goHomeHandler}
      />
    </div>
  );
}
