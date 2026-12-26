import { type ReactElement, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import { formatErrorMessage } from "../lib/errors";
import {
  deleteProviderApiKey,
  hasProviderApiKey,
  isTauriRuntime,
  setProviderApiKey,
} from "../lib/ipc";
import type { AiProvider } from "../types/levi";

export interface ProviderKeychainBoxProps {
  readonly provider: AiProvider;
}

/** OS Keychain secret management box for BYO cloud AI providers. */
export function ProviderKeychainBox({
  provider,
}: ProviderKeychainBoxProps): ReactElement | null {
  const [apiKeyDraft, setApiKeyDraft] = useState("");
  const [keyStatusNote, setKeyStatusNote] = useState<string | null>(null);
  const [refreshTick, setRefreshTick] = useState(0);
  const inTauriRuntime = isTauriRuntime();

  const { data: keyPresent } = useTauriQuery({
    enabled: inTauriRuntime && provider !== "none" && provider !== "ollama",
    fallback: false,
    dependencies: [provider, refreshTick],
    query: () => hasProviderApiKey(provider),
  });

  if (provider === "none" || provider === "ollama") {
    return null;
  }

  const handleSaveKey = async (): Promise<void> => {
    if (!inTauriRuntime || apiKeyDraft.trim().length === 0) {
      setKeyStatusNote(
        "Enter your API key in the desktop app to save it securely on your device.",
      );
      return;
    }
    try {
      await setProviderApiKey(provider, apiKeyDraft.trim());
      setApiKeyDraft("");
      setRefreshTick((tick) => tick + 1);
      setKeyStatusNote(`Saved API key for ${provider} on your device.`);
    } catch (caughtError: unknown) {
      setKeyStatusNote(formatErrorMessage(caughtError));
    }
  };

  const handleDeleteKey = async (): Promise<void> => {
    if (!inTauriRuntime) {
      return;
    }
    try {
      await deleteProviderApiKey(provider);
      setRefreshTick((tick) => tick + 1);
      setKeyStatusNote(`Removed API key for ${provider}.`);
    } catch (caughtError: unknown) {
      setKeyStatusNote(formatErrorMessage(caughtError));
    }
  };

  return (
    <div className="preview-box stack-xs">
      <div className="row-between">
        <strong>Saved API Key ({provider})</strong>
        <span className="pill">{keyPresent ? "Key Saved" : "Not Set"}</span>
      </div>
      <div className="row-between">
        <input
          type="password"
          className="input-grow"
          placeholder="Paste your API key (stored securely on your device)"
          value={apiKeyDraft}
          onChange={(event) => {
            setApiKeyDraft(event.target.value);
          }}
        />
        <div className="pills pills-nowrap">
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              void handleSaveKey();
            }}
          >
            Save Key
          </button>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              void handleDeleteKey();
            }}
          >
            Clear
          </button>
        </div>
      </div>
      {keyStatusNote !== null && <span className="muted">{keyStatusNote}</span>}
    </div>
  );
}
