import { useState } from "react";

import {
  runExportBinderAction,
  runExportWorkbookAction,
  runFillPdfFormAction,
} from "../lib/binderExportActions";
import type {
  ExportBinderActions,
  ExportBinderInput,
} from "../lib/binderFields";
import { formatErrorMessage } from "../lib/errors";
import {
  computeSha256Hex,
  isTauriRuntime,
  loadAuditSignOffs,
  recordAuditSignOff,
} from "../lib/ipc";
import { pickLocalFiles } from "../lib/runtimeMode";
import { buildBinderFingerprintPayload } from "../lib/workspaceDataFlow";
import type { ReturnStatus } from "../types/levi";
import { useTauriQuery } from "./useTauriQuery";

export type { ExportBinderActions, ExportBinderInput };

/** Encapsulates sign-off state and local PDF/XFDF/Excel export actions for ExportCard. */
export function useExportBinderActions(
  input: ExportBinderInput,
): ExportBinderActions {
  const [exportedPath, setExportedPath] = useState<string | null>(null);
  const [internalStatus, setInternalStatus] = useState<ReturnStatus>("draft");
  const [pdfTemplatePath, setPdfTemplatePath] = useState<string>("");
  const [actionError, setActionError] = useState<string | null>(null);
  const [auditRefreshNonce, setAuditRefreshNonce] = useState(0);

  const localStatus = input.controlledStatus ?? internalStatus;
  const setLocalStatus = (nextStatus: ReturnStatus): void => {
    setInternalStatus(nextStatus);
    input.onControlledStatusChange?.(nextStatus);
  };

  const inDesktop = isTauriRuntime();
  const trimmedRoot = input.workspaceRoot.trim();
  const canPersist = inDesktop && trimmedRoot.length > 0;
  const fingerprintPayload = buildBinderFingerprintPayload({
    taxYear: input.taxYear,
    street: input.street,
    aptUnit: input.aptUnit,
    ingestReport: input.ingestReport,
  });

  const { data: liveAuditState, isLive } = useTauriQuery({
    enabled: canPersist,
    fallback: null,
    dependencies: [
      trimmedRoot,
      input.taxYear,
      fingerprintPayload,
      auditRefreshNonce,
    ],
    query: async () => {
      const digest = await computeSha256Hex(fingerprintPayload);
      return loadAuditSignOffs(trimmedRoot, input.taxYear, digest);
    },
  });

  const status: ReturnStatus = liveAuditState?.effective_status ?? localStatus;

  const pickPdfTemplate = async (): Promise<void> => {
    const picked = await pickLocalFiles("Select blank IRS Form 1040 PDF", [
      "pdf",
    ]);
    if (picked[0] !== undefined) {
      setPdfTemplatePath(picked[0]);
      setActionError(null);
    }
  };

  const transitionStatus = async (nextStatus: ReturnStatus): Promise<void> => {
    setActionError(null);
    if (!canPersist) {
      setLocalStatus(nextStatus);
      return;
    }
    try {
      const inputDigest = await computeSha256Hex(fingerprintPayload);
      const updated = await recordAuditSignOff(trimmedRoot, {
        timestamp: new Date().toISOString(),
        tax_year: input.taxYear,
        actor: "Taxpayer",
        role: "taxpayer_self",
        status: nextStatus,
        input_sha256: inputDigest,
        note: `Transitioned to ${nextStatus} from ExportCard.`,
      });
      setLocalStatus(updated.effective_status);
      setAuditRefreshNonce((nonce) => nonce + 1);
    } catch (caughtError: unknown) {
      setActionError(formatErrorMessage(caughtError));
    }
  };

  const exportBinder = async (): Promise<void> => {
    setActionError(null);
    try {
      setExportedPath(
        await runExportBinderAction(input, status, canPersist, trimmedRoot),
      );
    } catch (caughtError: unknown) {
      setActionError(formatErrorMessage(caughtError));
    }
  };

  const fillPdfForm = async (): Promise<void> => {
    setActionError(null);
    if (!canPersist) {
      setActionError(
        inDesktop
          ? "Choose your tax folder in Guided Setup or Storage first to save filled PDFs locally."
          : `Local IRS PDF form filling runs on your blank Form 1040 (${String(input.taxYear)}) PDF in the desktop app — use Download Summary above in browser mode.`,
      );
      return;
    }
    const cleanTemplate = pdfTemplatePath.trim();
    if (cleanTemplate.length === 0) {
      setActionError(
        "Select or enter the path to your blank IRS Form 1040 PDF first (for example, f1040.pdf from IRS.gov).",
      );
      return;
    }
    try {
      setExportedPath(
        await runFillPdfFormAction(input, trimmedRoot, cleanTemplate),
      );
    } catch (caughtError: unknown) {
      setActionError(formatErrorMessage(caughtError));
    }
  };

  const exportWorkbook = async (): Promise<void> => {
    setActionError(null);
    try {
      setExportedPath(
        await runExportWorkbookAction(input, canPersist, trimmedRoot),
      );
    } catch (caughtError: unknown) {
      setActionError(formatErrorMessage(caughtError));
    }
  };

  return {
    status,
    isLive,
    canPersist,
    pdfTemplatePath,
    actionError,
    exportedPath,
    setPdfTemplatePath,
    pickPdfTemplate,
    transitionStatus,
    exportBinder,
    fillPdfForm,
    exportWorkbook,
  };
}
