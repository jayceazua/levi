import { useState } from "react";

import type { OnboardingDraft } from "../components/onboarding/onboardingTypes";
import { filingStatusLabel } from "../lib/creditsPreview";
import { formatErrorMessage } from "../lib/errors";
import {
  initWorkspace,
  isTauriRuntime,
  loadWorkspaceProfile,
} from "../lib/ipc";
import { buildUserProfilePayload } from "../lib/profilePayload";
import type { UserProfile } from "../types/levi";

export interface StorageActionsResult {
  readonly inTauriRuntime: boolean;
  readonly isBusy: boolean;
  readonly statusMessage: string | null;
  readonly errorMessage: string | null;
  readonly initVault: () => Promise<void>;
  readonly loadVault: () => Promise<void>;
}

/** Encapsulates async vault initialization and profile loading for StorageCard. */
export function useStorageActions(
  draft: OnboardingDraft,
  onProfileLoaded: (profile: UserProfile) => void,
  onVaultUpdated: () => void,
): StorageActionsResult {
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  const inTauriRuntime = isTauriRuntime();

  const initVault = async (): Promise<void> => {
    const trimmedRoot = draft.workspaceRoot.trim();
    if (trimmedRoot.length === 0) {
      setErrorMessage("Enter a folder path first.");
      return;
    }
    if (!inTauriRuntime) {
      setStatusMessage(
        `Folder path saved for "${trimmedRoot}". The desktop app creates these folders directly on your drive.`,
      );
      setErrorMessage(null);
      return;
    }
    setIsBusy(true);
    setErrorMessage(null);
    setStatusMessage(null);
    try {
      const userProfile = buildUserProfilePayload(draft);
      const initResult = await initWorkspace(
        trimmedRoot,
        draft.taxYear,
        userProfile,
      );
      onVaultUpdated();
      setStatusMessage(
        `Folder ready with ${String(initResult.active_forms.length)} forms (${initResult.active_forms.join(", ")}).`,
      );
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsBusy(false);
    }
  };

  const loadVault = async (): Promise<void> => {
    const trimmedRoot = draft.workspaceRoot.trim();
    if (trimmedRoot.length === 0) {
      setErrorMessage("Enter a folder path first.");
      return;
    }
    if (!inTauriRuntime) {
      setStatusMessage("Reading saved local profiles runs in the desktop app.");
      setErrorMessage(null);
      return;
    }
    setIsBusy(true);
    setErrorMessage(null);
    setStatusMessage(null);
    try {
      const loadedProfile = await loadWorkspaceProfile(trimmedRoot);
      onProfileLoaded(loadedProfile);
      onVaultUpdated();
      setStatusMessage(
        `Loaded saved profile (${filingStatusLabel(loadedProfile.filing_status)}, ${String(loadedProfile.lifestyle_items.length)} items).`,
      );
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsBusy(false);
    }
  };

  return {
    inTauriRuntime,
    isBusy,
    statusMessage,
    errorMessage,
    initVault,
    loadVault,
  };
}
