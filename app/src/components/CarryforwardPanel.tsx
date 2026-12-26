import { type ReactElement, useState } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import { formatErrorMessage } from "../lib/errors";
import {
  type CarryforwardLedgerPayload,
  isTauriRuntime,
  loadCarryforwardLedger,
  saveCarryforwardLedger,
} from "../lib/ipc";
import { getLocalSnapshot } from "../lib/localSnapshot";
import { isSamplePreviewMode } from "../lib/runtimeMode";

export interface CarryforwardPanelProps {
  readonly taxYear: number;
  readonly workspaceRoot: string;
}

const LOCAL_SNAPSHOT = getLocalSnapshot();

const DEFAULT_LEDGER: CarryforwardLedgerPayload = {
  schema_version: 1,
  through_tax_year: 2024,
  balances: isSamplePreviewMode() ? (LOCAL_SNAPSHOT?.carryforwards ?? {}) : {},
  shareholder_basis: [],
  fixed_assets: [],
};

/** Interactive prior-year carryforward ledger persisted to `_levi/carryforwards.json`. */
export function CarryforwardPanel({
  taxYear,
  workspaceRoot,
}: CarryforwardPanelProps): ReactElement {
  const trimmedRoot = workspaceRoot.trim();
  const canPersist = isTauriRuntime() && trimmedRoot.length > 0;
  const { data: loadedLedger, isLive } = useTauriQuery({
    enabled: canPersist,
    fallback: DEFAULT_LEDGER,
    dependencies: [trimmedRoot, taxYear],
    query: () => loadCarryforwardLedger(trimmedRoot),
  });

  const [draftEntries, setDraftEntries] = useState<Readonly<
    Record<string, string>
  > | null>(null);
  const [newKey, setNewKey] = useState("Capital loss carryover");
  const [newAmount, setNewAmount] = useState("0.00");
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  const activeBalances = draftEntries ?? loadedLedger.balances;
  const entries = Object.entries(activeBalances);

  const handleAddOrUpdate = async (): Promise<void> => {
    const trimmedKey = newKey.trim();
    const trimmedAmount = newAmount.trim();
    if (trimmedKey.length === 0 || trimmedAmount.length === 0) {
      setErrorMessage("Enter both an item name and a dollar amount.");
      return;
    }
    const nextBalances: Record<string, string> = {
      ...activeBalances,
      [trimmedKey]: trimmedAmount,
    };
    setDraftEntries(nextBalances);
    setErrorMessage(null);
    if (!canPersist) {
      setStatusMessage(
        "Updated in this session. In the desktop app, changes save to your folder.",
      );
      return;
    }
    try {
      await saveCarryforwardLedger(trimmedRoot, {
        schema_version: 1,
        through_tax_year: taxYear - 1,
        balances: nextBalances,
        shareholder_basis: loadedLedger.shareholder_basis,
        fixed_assets: loadedLedger.fixed_assets,
      });
      setStatusMessage(`Saved "${trimmedKey}" to your folder.`);
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    }
  };

  return (
    <div className="preview-box stack-sm">
      <div className="row-between">
        <div>
          <strong>Carryforward Balances</strong>
          <p className="muted">
            Prior-year capital losses, business losses, basis, and depreciation
            carried into TY {taxYear}.
          </p>
        </div>
        <span className="pill">
          {isLive ? "Saved Locally" : "Local Browser"}
        </span>
      </div>

      {entries.length > 0 ? (
        <div className="stack-xs">
          {entries.map(([entryKey, entryAmount]) => (
            <div key={entryKey} className="row-between">
              <span className="mono-sm">{entryKey}</span>
              <span className="mono-sm">${entryAmount}</span>
            </div>
          ))}
        </div>
      ) : (
        <p className="muted">No carryforward balances recorded yet.</p>
      )}

      <div className="grid-2">
        <label className="field">
          <span className="muted">Item name</span>
          <input
            type="text"
            value={newKey}
            onChange={(event) => {
              setNewKey(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Amount ($)</span>
          <input
            type="text"
            inputMode="decimal"
            value={newAmount}
            onChange={(event) => {
              setNewAmount(event.target.value);
            }}
          />
        </label>
      </div>

      <div className="row-between">
        <button
          type="button"
          className="btn-secondary"
          onClick={() => {
            void handleAddOrUpdate();
          }}
        >
          Save Carryforward Entry
        </button>
        {statusMessage !== null && (
          <span className="muted">{statusMessage}</span>
        )}
      </div>

      {errorMessage !== null && (
        <div className="notice" role="alert">
          {errorMessage}
        </div>
      )}
    </div>
  );
}
