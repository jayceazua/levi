import { useEffect, useRef, useState } from "react";

import type {
  OnboardingDraft,
  OnboardingHandlers,
} from "../components/onboarding/onboardingTypes";
import {
  createInitialOnboardingDraft,
  hydrateDraftFromProfile,
} from "../lib/initialOnboardingDraft";
import { isTauriRuntime, loadWorkspaceProfile } from "../lib/ipc";
import { saveWorkspaceRoot } from "../lib/workspaceDataFlow";
import type { LifestyleItem, UserProfile } from "../types/levi";

export interface OnboardingDraftController {
  readonly draft: OnboardingDraft;
  readonly handlers: OnboardingHandlers;
  readonly applyLoadedProfile: (profile: UserProfile) => void;
}

/** Manages the onboarding profile draft, typed field updates, and local vault-path persistence. */
export function useOnboardingDraft(
  sampleMode: boolean,
): OnboardingDraftController {
  const [draft, setDraft] = useState<OnboardingDraft>(() =>
    createInitialOnboardingDraft(sampleMode),
  );
  const autoHydratedRoot = useRef<string>("");

  useEffect(() => {
    saveWorkspaceRoot(draft.workspaceRoot);
  }, [draft.workspaceRoot]);

  useEffect(() => {
    const trimmedRoot = draft.workspaceRoot.trim();
    if (
      !isTauriRuntime() ||
      trimmedRoot.length === 0 ||
      autoHydratedRoot.current === trimmedRoot
    ) {
      return;
    }
    autoHydratedRoot.current = trimmedRoot;
    let active = true;
    void loadWorkspaceProfile(trimmedRoot)
      .then((profile) => {
        if (active) {
          setDraft((previous) => hydrateDraftFromProfile(previous, profile));
        }
      })
      .catch(() => {
        // Fresh folder without _levi/profile.json yet — keep clean draft silently.
      });
    return () => {
      active = false;
    };
  }, [draft.workspaceRoot]);

  const updateDraftField = <FieldKey extends keyof OnboardingDraft>(
    fieldKey: FieldKey,
    fieldValue: OnboardingDraft[FieldKey],
  ): void => {
    setDraft((previous) => ({ ...previous, [fieldKey]: fieldValue }));
  };

  const toggleLifestyleItem = (item: LifestyleItem): void => {
    setDraft((previous) => {
      const updatedSelection = new Set(previous.selectedLifestyleItems);
      if (updatedSelection.has(item)) {
        updatedSelection.delete(item);
      } else {
        updatedSelection.add(item);
      }
      return { ...previous, selectedLifestyleItems: updatedSelection };
    });
  };

  const handlers: OnboardingHandlers = {
    onSelectTaxYear: (year) => {
      updateDraftField("taxYear", year);
    },
    onStorageChoiceChange: (choice) => {
      updateDraftField("storageChoice", choice);
    },
    onWorkspaceRootChange: (root) => {
      updateDraftField("workspaceRoot", root);
    },
    onFilingStatusChange: (status) => {
      updateDraftField("filingStatus", status);
    },
    onUpdateField: updateDraftField,
    onToggleLifestyle: toggleLifestyleItem,
    onPrivacyModeChange: (mode) => {
      updateDraftField("privacyMode", mode);
    },
    onAiProviderChange: (provider) => {
      updateDraftField("aiProvider", provider);
    },
  };

  const applyLoadedProfile = (profile: UserProfile): void => {
    setDraft((previous) => hydrateDraftFromProfile(previous, profile));
  };

  return { draft, handlers, applyLoadedProfile };
}
