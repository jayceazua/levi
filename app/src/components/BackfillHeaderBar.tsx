import type { ReactElement } from "react";

export interface BackfillHeaderBarProps {
  readonly isBusy: boolean;
  readonly onPickFiles: () => void;
  readonly onPickFolder: () => void;
}

/** Action bar allowing users to select mixed prior-year files or scan an existing folder anytime. */
export function BackfillHeaderBar({
  isBusy,
  onPickFiles,
  onPickFolder,
}: BackfillHeaderBarProps): ReactElement {
  return (
    <div className="backfill-drop-bar">
      <div>
        <strong>Add Prior Years Anytime</strong>
        <p className="muted">
          Drop W-2s, 1099s, bank statements, Excel books, completed Form 1040s,
          or IRS transcripts from any year. Originals stay untouched.
        </p>
      </div>
      <div className="pills">
        <button
          type="button"
          className="btn-primary"
          disabled={isBusy}
          onClick={onPickFiles}
        >
          Select Files (Any Year)
        </button>
        <button
          type="button"
          className="btn-secondary"
          disabled={isBusy}
          onClick={onPickFolder}
        >
          Scan Existing Folder
        </button>
      </div>
    </div>
  );
}
