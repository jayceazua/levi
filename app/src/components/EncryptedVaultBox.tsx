import { type ReactElement, useState } from "react";

import { formatErrorMessage } from "../lib/errors";
import {
  type PiiVaultPayload,
  isTauriRuntime,
  loadPiiVault,
  savePiiVault,
} from "../lib/ipc";
import { EMPTY_PII_VAULT, resolveVaultBoxCopy } from "../lib/vaultBoxHelpers";

export interface EncryptedVaultBoxProps {
  readonly workspaceRoot: string;
}

/** Passphrase-locked local tax ID vault backed by Rust local file encryption (_levi/pii_vault.enc). */
export function EncryptedVaultBox({
  workspaceRoot,
}: EncryptedVaultBoxProps): ReactElement {
  const inDesktop = isTauriRuntime();
  const [passphrase, setPassphrase] = useState("");
  const [unlockedVault, setUnlockedVault] =
    useState<PiiVaultPayload>(EMPTY_PII_VAULT);
  const [ssnInput, setSsnInput] = useState("");
  const [einInput, setEinInput] = useState("");
  const [routingInput, setRoutingInput] = useState("");
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const trimmedRoot = workspaceRoot.trim();
  const canEncrypt = inDesktop && trimmedRoot.length > 0;
  const { badge, description } = resolveVaultBoxCopy(inDesktop, canEncrypt);

  const clearInputs = (clearPassphrase: boolean): void => {
    setUnlockedVault(EMPTY_PII_VAULT);
    setSsnInput("");
    setEinInput("");
    setRoutingInput("");
    if (clearPassphrase) {
      setPassphrase("");
    }
  };

  const handleLockVault = async (): Promise<void> => {
    if (!canEncrypt || passphrase.trim().length < 8) {
      setStatusMessage("Enter a passphrase of at least 8 characters first.");
      return;
    }
    setBusy(true);
    setStatusMessage(null);
    try {
      const payload: PiiVaultPayload = {
        ...unlockedVault,
        ssn_or_itin: ssnInput.trim() || null,
        ein: einInput.trim() || null,
        routing_number: routingInput.trim() || null,
      };
      const path = await savePiiVault(trimmedRoot, payload, passphrase);
      clearInputs(false);
      setStatusMessage(`Encrypted and saved locally at ${path}`);
    } catch (error: unknown) {
      setStatusMessage(formatErrorMessage(error));
    } finally {
      setBusy(false);
    }
  };

  const handleUnlockVault = async (): Promise<void> => {
    if (!canEncrypt || passphrase.trim().length < 8) {
      setStatusMessage(
        "Enter your vault passphrase (min 8 chars) to unlock _levi/pii_vault.enc.",
      );
      return;
    }
    setBusy(true);
    setStatusMessage(null);
    try {
      const unlocked = await loadPiiVault(trimmedRoot, passphrase);
      setUnlockedVault(unlocked);
      setSsnInput(unlocked.ssn_or_itin ?? "");
      setEinInput(unlocked.ein ?? "");
      setRoutingInput(unlocked.routing_number ?? "");
      setStatusMessage("Unlocked _levi/pii_vault.enc in memory.");
    } catch (error: unknown) {
      setStatusMessage(formatErrorMessage(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="preview-box stack-sm">
      <div className="row-between">
        <div>
          <strong>Encrypted Tax ID Vault (_levi/pii_vault.enc)</strong>
          <p className="muted">{description}</p>
        </div>
        <span className="pill">{badge}</span>
      </div>

      {canEncrypt && (
        <>
          <div className="grid-2">
            <label className="field">
              <span className="muted">Vault passphrase (min 8 chars)</span>
              <input
                type="password"
                value={passphrase}
                placeholder="Enter local encryption passphrase"
                onChange={(event) => {
                  setPassphrase(event.target.value);
                }}
              />
            </label>
            <label className="field">
              <span className="muted">SSN / ITIN (optional)</span>
              <input
                type="password"
                value={ssnInput}
                placeholder="XXX-XX-XXXX"
                onChange={(event) => {
                  setSsnInput(event.target.value);
                }}
              />
            </label>
            <label className="field">
              <span className="muted">Business EIN (optional)</span>
              <input
                type="text"
                value={einInput}
                placeholder="XX-XXXXXXX"
                onChange={(event) => {
                  setEinInput(event.target.value);
                }}
              />
            </label>
            <label className="field">
              <span className="muted">Bank routing number (optional)</span>
              <input
                type="text"
                value={routingInput}
                placeholder="9-digit routing number"
                onChange={(event) => {
                  setRoutingInput(event.target.value);
                }}
              />
            </label>
          </div>
          <div className="pills">
            <button
              type="button"
              className="btn-primary"
              disabled={busy}
              onClick={() => {
                void handleLockVault();
              }}
            >
              Lock &amp; Encrypt Locally
            </button>
            <button
              type="button"
              className="btn-secondary"
              disabled={busy}
              onClick={() => {
                void handleUnlockVault();
              }}
            >
              Unlock in Memory
            </button>
            <button
              type="button"
              className="btn-ghost"
              disabled={busy}
              onClick={() => {
                clearInputs(true);
                setStatusMessage(
                  "Cleared decrypted IDs and passphrase from memory.",
                );
              }}
            >
              Clear Memory
            </button>
          </div>
        </>
      )}

      {statusMessage !== null && (
        <p className="muted mono-sm" role="status">
          {statusMessage}
        </p>
      )}
    </div>
  );
}
