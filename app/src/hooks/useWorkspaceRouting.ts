import { useEffect, useState } from "react";

import { loadWorkspaceRoot } from "../lib/workspaceDataFlow";
import { readInitialTab, shouldStartOnLanding } from "../lib/workspaceShell";
import type { AppTab } from "../types/levi";

export interface WorkspaceRoutingController {
  readonly showLanding: boolean;
  readonly activeTab: AppTab;
  readonly setActiveTab: (tab: AppTab) => void;
  readonly openDemo: (initialTab?: AppTab) => void;
  readonly goHome: () => void;
}

/** Synchronizes landing-page visibility and active workspace tab with URL hash navigation. */
export function useWorkspaceRouting(
  inTauriRuntime: boolean,
  sampleMode: boolean,
): WorkspaceRoutingController {
  const [showLanding, setShowLanding] = useState<boolean>(() =>
    shouldStartOnLanding(inTauriRuntime),
  );
  const [activeTab, setActiveTab] = useState<AppTab>(() => {
    const cleanSlateFirstLaunch =
      !sampleMode && loadWorkspaceRoot().trim().length === 0;
    return readInitialTab(cleanSlateFirstLaunch ? "onboarding" : "overview");
  });

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }
    const currentHash = window.location.hash;
    if (showLanding) {
      const shouldNormalizeToRoot =
        currentHash === "" || currentHash.startsWith("#/");
      if (shouldNormalizeToRoot && currentHash !== "#/") {
        window.history.replaceState(null, "", "#/");
      }
      return;
    }
    const nextHash = `#/${activeTab}`;
    if (currentHash !== nextHash) {
      window.history.replaceState(null, "", nextHash);
    }
  }, [activeTab, showLanding]);

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }
    const handleHashChange = (): void => {
      if (shouldStartOnLanding(inTauriRuntime)) {
        setShowLanding(true);
        return;
      }
      setActiveTab(readInitialTab());
      setShowLanding(false);
    };
    window.addEventListener("hashchange", handleHashChange);
    return () => {
      window.removeEventListener("hashchange", handleHashChange);
    };
  }, [inTauriRuntime]);

  const openDemo = (initialTab: AppTab = "overview"): void => {
    setActiveTab(initialTab);
    setShowLanding(false);
    if (typeof window !== "undefined") {
      window.scrollTo({ top: 0, behavior: "auto" });
    }
  };

  const goHome = (): void => {
    setShowLanding(true);
    if (typeof window !== "undefined") {
      window.scrollTo({ top: 0, behavior: "auto" });
    }
  };

  return { showLanding, activeTab, setActiveTab, openDemo, goHome };
}
