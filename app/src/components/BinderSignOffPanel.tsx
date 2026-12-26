import type { ReactElement } from "react";

import { isTauriRuntime } from "../lib/ipc";
import type { ReturnStatus } from "../types/levi";

export interface BinderSignOffPanelProps {
  readonly taxYear: number;
  readonly status: ReturnStatus;
  readonly statusLabel: string;
  readonly canPersist: boolean;
  readonly pdfTemplatePath: string;
  readonly actionError: string | null;
  readonly exportedPath: string | null;
  readonly onPdfTemplatePathChange: (value: string) => void;
  readonly onPickPdfTemplate: () => void;
  readonly onTransitionStatus: (nextStatus: ReturnStatus) => void;
  readonly onExportWorkbook: () => void;
  readonly onExportBinder: () => void;
  readonly onFillPdfForm: () => void;
  readonly onOpenDiff?: (() => void) | undefined;
}

/** Hash-locked sign-off workflow controls and local Audit Binder export actions. */
export function BinderSignOffPanel({
  taxYear,
  status,
  statusLabel,
  canPersist,
  pdfTemplatePath,
  actionError,
  exportedPath,
  onPdfTemplatePathChange,
  onPickPdfTemplate,
  onTransitionStatus,
  onExportWorkbook,
  onExportBinder,
  onFillPdfForm,
  onOpenDiff,
}: BinderSignOffPanelProps): ReactElement {
  const inDesktop = isTauriRuntime();
  return (
    <>
      <div className="preview-box">
        <div className="row-between">
          <div>
            <strong>Review &amp; Sign-Off</strong>
            <p className="muted">
              Any edit to your address or imported figures automatically resets
              Approved back to Draft so nothing goes unnoticed.
            </p>
          </div>
          <div className="pills">
            {onOpenDiff && (
              <button
                type="button"
                className="btn-secondary"
                onClick={onOpenDiff}
              >
                Compare Prior Year
              </button>
            )}
            <button
              type="button"
              className={
                status === "reviewed" ? "btn-primary" : "btn-secondary"
              }
              onClick={() => {
                onTransitionStatus("reviewed");
              }}
            >
              Mark Reviewed
            </button>
            <button
              type="button"
              className={
                status === "approved" ? "btn-primary" : "btn-secondary"
              }
              disabled={status === "draft"}
              onClick={() => {
                onTransitionStatus("approved");
              }}
            >
              Approve Packet
            </button>
          </div>
        </div>
      </div>

      <div className="preview-box stack-sm">
        <div className="row-between">
          <div>
            <strong>Export {taxYear} Filing Packet</strong>
            <p className="muted">
              {canPersist
                ? `Writes your Form 1040 XFDF prefill, Books_Workbook.xlsx, and Tax_Summary.csv directly into ${String(taxYear)}/04_audit_binder/.`
                : `Downloads your verified CSV ledger and TY ${String(taxYear)} filing summary directly to your browser (0 bytes uploaded). Full Excel (.xlsx) and IRS PDF filling run in the desktop app.`}
            </p>
          </div>
          <div className="pills">
            <button
              type="button"
              className="btn-secondary"
              onClick={onExportWorkbook}
            >
              {canPersist
                ? "Export Excel Workbook (.xlsx)"
                : "Download Ledger (.csv)"}
            </button>
            <button
              type="button"
              className="btn-primary"
              onClick={onExportBinder}
            >
              {canPersist
                ? "Save Filing Packet (.xfdf)"
                : "Download Summary (.txt)"}
            </button>
          </div>
        </div>

        <div className="grid-2">
          <label className="field">
            <span className="muted">
              Optional: Local blank IRS Form 1040 PDF path
            </span>
            <input
              type="text"
              placeholder="e.g., ~/Downloads/f1040.pdf"
              value={pdfTemplatePath}
              onChange={(event) => {
                onPdfTemplatePathChange(event.target.value);
              }}
            />
          </label>
          <div className="field">
            <span className="muted">
              Fill official IRS PDF locally (never uploaded)
            </span>
            <div className="pills">
              {inDesktop && (
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={onPickPdfTemplate}
                >
                  Browse PDF…
                </button>
              )}
              <button
                type="button"
                className="btn-secondary"
                onClick={onFillPdfForm}
              >
                Fill Form 1040 PDF
              </button>
            </div>
          </div>
        </div>
      </div>

      {actionError !== null && (
        <div className="notice" role="alert">
          {actionError}
        </div>
      )}

      {exportedPath !== null && (
        <div className="check-row check-ok" role="status">
          <div className="flag-row-body">
            <strong className="status-ok">
              Export Complete ({statusLabel}) — 0 bytes uploaded
            </strong>
            <p className="mono-sm">{exportedPath}</p>
          </div>
        </div>
      )}
    </>
  );
}
