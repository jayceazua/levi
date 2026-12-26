import { type ReactElement, useRef, useState } from "react";

import { formatErrorMessage } from "../lib/errors";
import { organizeDroppedDocumentsLocal } from "../lib/firstPassOrganizer";
import { isTauriRuntime, prepareFirstPassReturnIpc } from "../lib/ipc";
import {
  DESKTOP_DOC_EXTENSIONS,
  buildBinaryDropNotice,
  readBrowserDroppedFiles,
} from "../lib/messyUploadHelpers";
import { pickLocalFiles } from "../lib/runtimeMode";
import type {
  DroppedDocumentInput,
  FirstPassSummary,
} from "../types/firstPass";
import { OrganizedSummaryList } from "./OrganizedSummaryList";

export interface MessyUploadOrganizerProps {
  readonly taxYear: number;
  readonly workspaceRoot?: string | undefined;
  readonly standardDeduction: number;
  readonly hasDependents: boolean;
  readonly summary: FirstPassSummary | null;
  readonly onPrepared: (
    summary: FirstPassSummary,
    docs: readonly DroppedDocumentInput[],
  ) => void;
  readonly onReset: () => void;
}

/** Messy upload organizer wired to Rust PDF/XLSX extraction on desktop and local text/CSV extraction in browser. */
export function MessyUploadOrganizer({
  taxYear,
  workspaceRoot = "",
  standardDeduction,
  hasDependents,
  summary,
  onPrepared,
  onReset,
}: MessyUploadOrganizerProps): ReactElement {
  const inputRef = useRef<HTMLInputElement>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [showFiles, setShowFiles] = useState(true);
  const [notice, setNotice] = useState<string | null>(null);
  const inDesktop = isTauriRuntime();
  const hasRoot = workspaceRoot.trim().length > 0;
  const canUseDesktopIpc = inDesktop && hasRoot;

  const handleDesktopPick = async (): Promise<void> => {
    setNotice(null);
    const picked = await pickLocalFiles(
      "Select tax documents",
      DESKTOP_DOC_EXTENSIONS,
    );
    if (picked.length === 0) {
      return;
    }
    try {
      const prepared = await prepareFirstPassReturnIpc(
        workspaceRoot.trim(),
        picked,
        taxYear,
        standardDeduction,
        hasDependents,
      );
      onPrepared(prepared, []);
      setShowFiles(true);
    } catch (error: unknown) {
      setNotice(formatErrorMessage(error));
    }
  };

  const handleFiles = async (fileList: FileList | null): Promise<void> => {
    if (fileList === null || fileList.length === 0) {
      return;
    }
    setNotice(null);
    const { docs, skippedBinary } = await readBrowserDroppedFiles(fileList);
    if (skippedBinary.length > 0) {
      setNotice(buildBinaryDropNotice(inDesktop, hasRoot, skippedBinary));
    }
    if (docs.length > 0) {
      onPrepared(
        organizeDroppedDocumentsLocal(
          docs,
          taxYear,
          standardDeduction,
          hasDependents,
        ),
        docs,
      );
      setShowFiles(true);
    }
  };

  return (
    <div
      className={`messy-drop-card${isDragging ? " is-dragging" : ""}`}
      onDragOver={(event) => {
        event.preventDefault();
        setIsDragging(true);
      }}
      onDragLeave={() => {
        setIsDragging(false);
      }}
      onDrop={(event) => {
        event.preventDefault();
        setIsDragging(false);
        void handleFiles(event.dataTransfer.files);
      }}
    >
      <div className="messy-drop-head">
        <div>
          <strong>Drop a messy pile of tax documents</strong>
          <p className="muted">
            W-2s, Consolidated 1099s, K-1s, 1098s, and receipts — Levi removes
            duplicates, sorts into folders, extracts box amounts locally, and
            flags Attention items inline.
          </p>
        </div>
        <div className="messy-drop-actions">
          <input
            ref={inputRef}
            type="file"
            multiple
            accept=".pdf,.txt,.csv,.xlsx,.xls"
            className="messy-file-input"
            aria-label="Upload messy tax documents"
            onChange={(event) => {
              void handleFiles(event.target.files);
              event.target.value = "";
            }}
          />
          <button
            type="button"
            className="btn-primary"
            onClick={() => {
              if (canUseDesktopIpc) {
                void handleDesktopPick();
              } else {
                inputRef.current?.click();
              }
            }}
          >
            Upload messy files
          </button>
          {summary !== null && (
            <button type="button" className="btn-ghost" onClick={onReset}>
              Reset
            </button>
          )}
        </div>
      </div>

      {notice !== null && (
        <p className="notice" role="status">
          {notice}
        </p>
      )}

      {summary !== null && (
        <OrganizedSummaryList
          summary={summary}
          showFiles={showFiles}
          onToggleFiles={() => {
            setShowFiles((previous) => !previous);
          }}
        />
      )}
    </div>
  );
}
