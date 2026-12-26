import type { ReactElement } from "react";

import { useStorageActions } from "../hooks/useStorageActions";
import { buildWorkspaceTree, workspaceRootLabel } from "../lib/storage";
import type { StorageChoice, UserProfile } from "../types/levi";
import type { OnboardingDraft } from "./onboarding/onboardingTypes";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";
import { VaultPathForm } from "./VaultPathForm";

export interface StorageCardProps {
  readonly draft: OnboardingDraft;
  readonly onStorageChange: (choice: StorageChoice) => void;
  readonly onWorkspaceRootChange: (root: string) => void;
  readonly onProfileLoaded: (profile: UserProfile) => void;
  readonly onVaultUpdated: () => void;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

const STORAGE_OPTIONS: readonly {
  readonly id: StorageChoice;
  readonly title: string;
  readonly badge: string;
  readonly description: string;
  readonly pathHint: string;
}[] = [
  {
    id: "local",
    title: "Folder on This Computer",
    badge: "Offline",
    description: "Keep everything on your computer or external drive.",
    pathHint: "Documents/Taxes/",
  },
  {
    id: "synced_cloud",
    title: "Your Synced Cloud Folder",
    badge: "No login",
    description:
      "Use your existing Dropbox, Drive, iCloud, or OneDrive folder.",
    pathHint: "Dropbox/Taxes/",
  },
];

/** Configures local vs. synced-folder storage path and previews folder structure. */
export function StorageCard({
  draft,
  onStorageChange,
  onWorkspaceRootChange,
  onProfileLoaded,
  onVaultUpdated,
  onBack,
  onNext,
}: StorageCardProps): ReactElement {
  const storage = draft.storageChoice;
  const taxYear = draft.taxYear;
  const workspaceRoot = draft.workspaceRoot;
  const actions = useStorageActions(draft, onProfileLoaded, onVaultUpdated);

  return (
    <SectionCard
      id="storage-heading"
      title="Where should Levi keep your tax files?"
      description="Plain, readable folders you own forever — no lock-in and no Levi account."
      badge={
        <span className="badge">
          {actions.inTauriRuntime ? "Connected" : "Local Browser"}
        </span>
      }
    >
      <div className="grid-2">
        {STORAGE_OPTIONS.map((option) => (
          <button
            key={option.id}
            type="button"
            className={`option${storage === option.id ? " selected" : ""}`}
            onClick={() => {
              onStorageChange(option.id);
            }}
          >
            <div className="row-between">
              <strong>{option.title}</strong>
              <span className="pill">{option.badge}</span>
            </div>
            <span className="muted">{option.description}</span>
            <code className="mono-sm">{option.pathHint}</code>
          </button>
        ))}
      </div>

      <VaultPathForm
        storage={storage}
        workspaceRoot={workspaceRoot}
        isBusy={actions.isBusy}
        statusMessage={actions.statusMessage}
        errorMessage={actions.errorMessage}
        onWorkspaceRootChange={onWorkspaceRootChange}
        onInitVault={() => {
          void actions.initVault();
        }}
        onLoadVault={() => {
          void actions.loadVault();
        }}
      />

      <div className="preview-box">
        <div className="row-between">
          <span className="muted">How your folder is organized</span>
          <code className="mono-sm">{workspaceRootLabel(storage)}</code>
        </div>
        <pre className="code-pre">{buildWorkspaceTree(storage, taxYear)}</pre>
      </div>

      <StepNavFooter
        backLabel="← Back"
        nextLabel="Continue to Privacy & AI →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
