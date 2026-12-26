import { type ChangeEvent, useState } from "react";

import { ingestCsvStatementsLocal } from "../lib/browserCsvIngest";
import { formatErrorMessage } from "../lib/errors";
import {
  type InboxItemPlanResponse,
  ingestStatements,
  isTauriRuntime,
  parseXlsxBookkeepingFile,
  planPdfInbox,
} from "../lib/ipc";
import { pickLocalFiles } from "../lib/runtimeMode";
import { sumExactDecimalStrings } from "../lib/workspaceDataFlow";
import type { IngestReport, StatementInput } from "../types/levi";

const INBOX_TEXT_PREVIEW_BYTES = 4000;

async function readStatementFiles(
  fileList: FileList | null,
): Promise<StatementInput[]> {
  if (!fileList || fileList.length === 0) {
    return [];
  }
  const statementInputs: StatementInput[] = [];
  for (const file of Array.from(fileList)) {
    statementInputs.push({
      source_file: file.name,
      content: await file.text(),
    });
  }
  return statementInputs;
}

export interface StatementIngestController {
  readonly inTauriRuntime: boolean;
  readonly beginningBalance: string;
  readonly endingBalance: string;
  readonly statementFiles: readonly StatementInput[];
  readonly routingPlan: readonly InboxItemPlanResponse[];
  readonly report: IngestReport | null;
  readonly errorMessage: string | null;
  readonly isReconciling: boolean;
  readonly setBeginningBalance: (value: string) => void;
  readonly setEndingBalance: (value: string) => void;
  readonly handleFileSelection: (
    event: ChangeEvent<HTMLInputElement>,
  ) => Promise<void>;
  readonly handleRunReconcile: () => Promise<void>;
  readonly handleImportExcel: () => Promise<void>;
}

/** Manages local CSV/OFX/QFX/QIF/MT940/CAMT.053 and desktop Excel (.xlsx) ingestion with $0.00 reconciliation. */
export function useStatementIngest(
  onIngestComplete?: (report: IngestReport) => void,
): StatementIngestController {
  const [beginningBalance, setBeginningBalance] = useState("0.00");
  const [endingBalance, setEndingBalance] = useState("0.00");
  const [statementFiles, setStatementFiles] = useState<StatementInput[]>([]);
  const [routingPlan, setRoutingPlan] = useState<
    readonly InboxItemPlanResponse[]
  >([]);
  const [report, setReport] = useState<IngestReport | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [isReconciling, setIsReconciling] = useState(false);

  const inTauriRuntime = isTauriRuntime();

  const handleFileSelection = async (
    event: ChangeEvent<HTMLInputElement>,
  ): Promise<void> => {
    const loadedFiles = await readStatementFiles(event.target.files);
    setStatementFiles(loadedFiles);
    setReport(null);
    setErrorMessage(null);
    if (!inTauriRuntime || loadedFiles.length === 0) {
      setRoutingPlan([]);
      return;
    }
    try {
      const plan = await planPdfInbox(
        loadedFiles.map((fileItem) => ({
          filename: fileItem.source_file,
          extracted_text: fileItem.content.slice(0, INBOX_TEXT_PREVIEW_BYTES),
        })),
        [],
      );
      setRoutingPlan(plan);
    } catch {
      setRoutingPlan([]);
    }
  };

  const handleRunReconcile = async (): Promise<void> => {
    if (statementFiles.length === 0) {
      setErrorMessage(
        "Select one or more CSV, OFX, QFX, QIF, MT940, or CAMT.053 statement files first.",
      );
      return;
    }
    setIsReconciling(true);
    setErrorMessage(null);
    try {
      const nextReport = inTauriRuntime
        ? await ingestStatements(
            beginningBalance,
            endingBalance,
            statementFiles,
          )
        : ingestCsvStatementsLocal(
            beginningBalance,
            endingBalance,
            statementFiles,
          );
      setReport(nextReport);
      onIngestComplete?.(nextReport);
    } catch (caughtError: unknown) {
      setReport(null);
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsReconciling(false);
    }
  };

  const handleImportExcel = async (): Promise<void> => {
    if (!inTauriRuntime) {
      setErrorMessage(
        "Native Excel (.xlsx/.xls) bookkeeping import runs in the desktop app.",
      );
      return;
    }
    const picked = await pickLocalFiles("Select Excel bookkeeping workbook", [
      "xlsx",
      "xls",
    ]);
    const targetPath = picked[0];
    if (targetPath === undefined) {
      return;
    }
    setIsReconciling(true);
    setErrorMessage(null);
    try {
      const transactions = await parseXlsxBookkeepingFile(targetPath);
      if (transactions.length === 0) {
        setErrorMessage(
          "No ledger or monthly bookkeeping rows were found in that workbook.",
        );
        return;
      }
      const inflows = sumExactDecimalStrings(
        transactions
          .filter((tx) => Number(tx.amount) > 0)
          .map((tx) => tx.amount),
      );
      const outflows = sumExactDecimalStrings(
        transactions
          .filter((tx) => Number(tx.amount) < 0)
          .map((tx) => Math.abs(Number(tx.amount)).toFixed(2)),
      );
      const net = sumExactDecimalStrings(transactions.map((tx) => tx.amount));
      const excelReport: IngestReport = {
        transactions: [...transactions],
        duplicates_removed: 0,
        reconciliation: {
          beginning_balance: "0.00",
          total_inflows: inflows,
          total_outflows: outflows,
          expected_ending_balance: net,
          statement_ending_balance: net,
          delta: "0.00",
        },
      };
      setReport(excelReport);
      onIngestComplete?.(excelReport);
    } catch (caughtError: unknown) {
      setErrorMessage(formatErrorMessage(caughtError));
    } finally {
      setIsReconciling(false);
    }
  };

  return {
    inTauriRuntime,
    beginningBalance,
    endingBalance,
    statementFiles,
    routingPlan,
    report,
    errorMessage,
    isReconciling,
    setBeginningBalance,
    setEndingBalance,
    handleFileSelection,
    handleRunReconcile,
    handleImportExcel,
  };
}
