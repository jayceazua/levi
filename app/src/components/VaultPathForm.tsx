import type { ReactElement } from "react";

import { isTauriRuntime } from "../lib/ipc";
import { pickLocalDirectory } from "../lib/runtimeMode";
import type { StorageChoice } from "../types/levi";

export interface VaultPathFormProps {
  readonly storage: StorageChoice;
  readonly workspaceRoot: string;
  readonly isBusy: boolean;
  readonly statusMessage: string | null;
  readonly errorMessage: string | null;
  readonly onWorkspaceRootChange: (root: string) => void;
  readonly onInitVault: () => void;
  readonly onLoadVault: () => void;
}

/** Vault folder path input and initialize/load actions shared across workspace views. */
export function VaultPathForm({
  storage,
  workspaceRoot,
  isBusy,
  statusMessage,
  errorMessage,
  onWorkspaceRootChange,
  onInitVault,
  onLoadVault,
}: VaultPathFormProps): ReactElement {
  const inDesktop = isTauriRuntime();

  const handleBrowse = async (): Promise<void> => {
    const selected = await pickLocalDirectory("Choose Levi tax folder");
    if (selected !== null && selected.trim().length > 0) {
      onWorkspaceRootChange(selected);
    }
  };

  return (
    <div className="preview-box stack-sm">
      <label className="field">
        <span className="muted">
          Active Vault Path (shared with Knowledge Graph, Sign-Off &amp; Export)
        </span>
        <input
          type="text"
          placeholder={
            storage === "synced_cloud"
              ? "~/Dropbox/Levi_Taxes"
              : "~/Documents/Levi_Taxes"
          }
          value={workspaceRoot}
          onChange={(event) => {
            onWorkspaceRootChange(event.target.value);
          }}
        />
      </label>
      <div className="pills">
        {inDesktop && (
          <button
            type="button"
            className="btn-secondary"
            disabled={isBusy}
            onClick={() => {
              void handleBrowse();
            }}
          >
            Browse Folder…
          </button>
        )}
        <button
          type="button"
          className="btn-primary"
          disabled={isBusy}
          onClick={onInitVault}
        >
          {isBusy ? "Working…" : "Initialize Vault"}
        </button>
        <button
          type="button"
          className="btn-secondary"
          disabled={isBusy}
          onClick={onLoadVault}
        >
          Load Existing Profile
        </button>
      </div>
      {statusMessage !== null && (
        <p className="status-ok" role="status">
          {statusMessage}
        </p>
      )}
      {errorMessage !== null && (
        <p className="notice" role="alert">
          {errorMessage}
        </p>
      )}
    </div>
  );
}
