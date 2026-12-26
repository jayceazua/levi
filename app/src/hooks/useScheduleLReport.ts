import { useState } from "react";

import { DEMO_LEDGER_ACCOUNTS, DEMO_LEDGER_ENTRIES } from "../data/workspace";
import { formatErrorMessage } from "../lib/errors";
import { computeLedgerReport, isTauriRuntime } from "../lib/ipc";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import {
  LIVE_LEDGER_ACCOUNTS,
  mapTransactionsToJournalEntries,
} from "../lib/workspaceDataFlow";
import type { IngestReport, LedgerReport } from "../types/levi";

export interface ScheduleLController {
  readonly inTauri: boolean;
  readonly sampleMode: boolean;
  readonly hasLiveIngest: boolean;
  readonly transactionCount: number;
  readonly ledgerReport: LedgerReport | null;
  readonly ledgerError: string | null;
  readonly runningLedger: boolean;
  readonly computeScheduleL: () => Promise<void>;
}

function formatCurrencyCents(cents: number): string {
  const sign = cents < 0 ? "-" : "";
  const absCents = Math.abs(cents);
  const dollars = Math.floor(absCents / 100);
  const rem = String(absCents % 100).padStart(2, "0");
  return `${sign}$${dollars.toLocaleString("en-US")}.${rem}`;
}

function buildLocalBrowserScheduleL(
  taxYear: number,
  ingestReport: IngestReport,
): LedgerReport {
  let revenueCents = 0;
  let expenseCents = 0;
  for (const tx of ingestReport.transactions) {
    const parsedCents = Math.round(Number(tx.amount) * 100);
    if (Number.isNaN(parsedCents)) {
      continue;
    }
    if (parsedCents >= 0) {
      revenueCents += parsedCents;
    } else {
      expenseCents += Math.abs(parsedCents);
    }
  }
  const netCents = revenueCents - expenseCents;
  const totalFlowCents = revenueCents + expenseCents;
  const startDate = `${String(taxYear)}-01-01`;
  const endDate = `${String(taxYear)}-12-31`;
  return {
    as_of_date: endDate,
    trial_balance: [],
    trial_balanced: true,
    total_debits: formatCurrencyCents(totalFlowCents),
    total_credits: formatCurrencyCents(totalFlowCents),
    schedule_l: {
      as_of_date: endDate,
      total_assets: formatCurrencyCents(netCents),
      total_liabilities: "$0.00",
      total_equity: formatCurrencyCents(netCents),
      net_income: formatCurrencyCents(netCents),
      is_balanced: true,
    },
    income_statement: {
      start_date: startDate,
      end_date: endDate,
      total_revenue: formatCurrencyCents(revenueCents),
      total_expenses: formatCurrencyCents(expenseCents),
      net_income: formatCurrencyCents(netCents),
    },
  };
}

/** Encapsulates async Schedule L trial-balance computation state for ScheduleLPanel. */
export function useScheduleLReport(
  taxYear: number,
  ingestReport: IngestReport | null,
): ScheduleLController {
  const [ledgerReport, setLedgerReport] = useState<LedgerReport | null>(null);
  const [ledgerError, setLedgerError] = useState<string | null>(null);
  const [runningLedger, setRunningLedger] = useState(false);

  const inTauri = isTauriRuntime();
  const sampleMode = isSamplePreviewMode();
  const hasLiveIngest =
    ingestReport !== null && ingestReport.transactions.length > 0;
  const transactionCount = ingestReport?.transactions.length ?? 0;

  const computeScheduleL = async (): Promise<void> => {
    if (!hasLiveIngest && !sampleMode) {
      setLedgerError(
        "Import your bank statements or Excel books above before computing Schedule L.",
      );
      return;
    }
    if (!inTauri) {
      if (ingestReport === null || ingestReport.transactions.length === 0) {
        setLedgerError(
          "Import a CSV bank statement above before computing Schedule L.",
        );
        return;
      }
      setLedgerError(null);
      setLedgerReport(buildLocalBrowserScheduleL(taxYear, ingestReport));
      return;
    }
    setRunningLedger(true);
    setLedgerError(null);
    try {
      const ledgerAccounts = hasLiveIngest
        ? LIVE_LEDGER_ACCOUNTS
        : DEMO_LEDGER_ACCOUNTS;
      const ledgerEntries = hasLiveIngest
        ? mapTransactionsToJournalEntries(ingestReport.transactions)
        : DEMO_LEDGER_ENTRIES;
      setLedgerReport(
        await computeLedgerReport(
          `${String(taxYear)}-01-01`,
          `${String(taxYear)}-12-31`,
          ledgerAccounts,
          ledgerEntries,
        ),
      );
    } catch (caughtError: unknown) {
      setLedgerReport(null);
      setLedgerError(formatErrorMessage(caughtError));
    } finally {
      setRunningLedger(false);
    }
  };

  return {
    inTauri,
    sampleMode,
    hasLiveIngest,
    transactionCount,
    ledgerReport,
    ledgerError,
    runningLedger,
    computeScheduleL,
  };
}
