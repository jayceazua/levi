import { useState } from "react";

import type { EditablePlanRow } from "../components/BackfillPlanTable";
import { formatErrorMessage } from "../lib/errors";
import {
  commitBackfillImport,
  createTaxYearFolder,
  isTauriRuntime,
  planBackfillImport,
} from "../lib/ipc";
import { pickLocalDirectory, pickLocalFiles } from "../lib/runtimeMode";
import { clampTaxYear } from "../lib/taxYears";
import type {
  BackfillDocumentKind,
  ConfirmedBackfillItem,
} from "../types/levi";

const ACCEPTED_EXTENSIONS = ["pdf", "csv", "ofx", "qfx", "xlsx", "xls", "txt"];
const NEED_ROOT_MSG =
  "Choose your tax folder in Guided Setup or Storage first.";

export interface BackfillImportController {
  readonly rows: readonly EditablePlanRow[];
  readonly statusMessage: string | null;
  readonly errorMessage: string | null;
  readonly isBusy: boolean;
  readonly pickFiles: () => Promise<void>;
  readonly pickFolder: () => Promise<void>;
  readonly addEmptyYear: (yearToCreate: number) => Promise<void>;
  readonly commitImport: () => Promise<void>;
  readonly updateRow: (
    targetIndex: number,
    patch: Partial<Pick<EditablePlanRow, "included" | "year" | "kind">>,
  ) => void;
  readonly clearRows: () => void;
}

/** Encapsulates async backfill planning, folder creation, and read-only vault import state. */
export function useBackfillImport(
  workspaceRoot: string,
  activeTaxYear: number,
  onVaultUpdated: () => void,
  onSelectYear: (year: number) => void,
  onAddDemoYear?: (year: number) => void,
): BackfillImportController {
  const [rows, setRows] = useState<readonly EditablePlanRow[]>([]);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const trimmedRoot = workspaceRoot.trim();
  const inDesktop = isTauriRuntime();

  const runPlan = async (paths: readonly string[]): Promise<void> => {
    if (paths.length === 0) return;
    setIsBusy(true);
    setErrorMessage(null);
    setStatusMessage(null);
    try {
      const planned = await planBackfillImport(trimmedRoot, paths);
      setRows(
        planned.map((item) => ({
          item,
          year: item.detected_tax_year ?? activeTaxYear,
          kind: item.kind,
          included: !item.is_duplicate,
        })),
      );
      if (planned.length === 0) {
        setStatusMessage("No files found in the selected path.");
      }
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsBusy(false);
    }
  };

  const guardDesktopVault = (browserNote: string): boolean => {
    if (!inDesktop) {
      setStatusMessage(browserNote);
      return false;
    }
    if (trimmedRoot.length === 0) {
      setErrorMessage(NEED_ROOT_MSG);
      return false;
    }
    return true;
  };

  const pickFiles = async (): Promise<void> => {
    if (
      !guardDesktopVault(
        "Scanning prior-year W-2s, 1040s, bank PDFs, IRS transcripts, and Excel books runs locally in the desktop app.",
      )
    ) {
      return;
    }
    await runPlan(
      await pickLocalFiles(
        "Select tax files from any year",
        ACCEPTED_EXTENSIONS,
      ),
    );
  };

  const pickFolder = async (): Promise<void> => {
    if (
      !guardDesktopVault(
        "Scanning an existing multi-year tax folder runs locally in the desktop app.",
      )
    ) {
      return;
    }
    const folder = await pickLocalDirectory(
      "Select a folder of prior-year tax files to scan",
    );
    if (folder !== null) await runPlan([folder]);
  };

  const addEmptyYear = async (rawYear: number): Promise<void> => {
    const validYear = clampTaxYear(rawYear);
    setErrorMessage(null);
    if (!inDesktop) {
      onAddDemoYear?.(validYear);
      onSelectYear(validYear);
      setStatusMessage(
        `Added Tax Year ${String(validYear)} to your workspace and switched active year.`,
      );
      return;
    }
    if (trimmedRoot.length === 0) {
      setErrorMessage(NEED_ROOT_MSG);
      return;
    }
    setIsBusy(true);
    try {
      await createTaxYearFolder(trimmedRoot, validYear);
      onVaultUpdated();
      onSelectYear(validYear);
      setStatusMessage(
        `Created clean folder for Tax Year ${String(validYear)} — drop files into it whenever you find them.`,
      );
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsBusy(false);
    }
  };

  const commitImport = async (): Promise<void> => {
    const confirmed: ConfirmedBackfillItem[] = rows
      .filter((row) => row.included)
      .map((row) => ({
        source_path: row.item.source_path,
        tax_year: clampTaxYear(row.year),
        kind: row.kind,
      }));
    if (confirmed.length === 0) return;
    setIsBusy(true);
    setErrorMessage(null);
    try {
      const summary = await commitBackfillImport(trimmedRoot, confirmed);
      setRows([]);
      onVaultUpdated();
      const yearsLabel =
        summary.years_touched.length > 0
          ? summary.years_touched.join(", ")
          : "your vault";
      const fileWord = summary.files_copied === 1 ? "file" : "files";
      setStatusMessage(
        `Copied ${String(summary.files_copied)} ${fileWord} read-only across ${yearsLabel} (${String(summary.duplicates_skipped)} duplicates skipped, ${String(summary.transcripts_parsed)} transcripts parsed).`,
      );
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsBusy(false);
    }
  };

  const updateRow = (
    targetIndex: number,
    patch: Partial<
      Pick<EditablePlanRow, "included" | "year"> & {
        readonly kind: BackfillDocumentKind;
      }
    >,
  ): void => {
    setRows((prev) =>
      prev.map((row, idx) =>
        idx === targetIndex ? { ...row, ...patch } : row,
      ),
    );
  };

  return {
    rows,
    statusMessage,
    errorMessage,
    isBusy,
    pickFiles,
    pickFolder,
    addEmptyYear,
    commitImport,
    updateRow,
    clearRows: () => {
      setRows([]);
    },
  };
}
