import type {
  BookRow,
  IngestReport,
  JournalEntryInput,
  LedgerAccountDef,
  Transaction,
} from "../types/levi";
import { extractDigits, groupThousands, isDigitsOnly } from "./currencyParser";

const WORKSPACE_ROOT_STORAGE_KEY = "levi.workspaceRoot";
const CENTS_PER_DOLLAR = 100;

export const LIVE_LEDGER_ACCOUNTS: LedgerAccountDef[] = [
  { id: "1010_cash", name: "Operating Checking", kind: "asset" },
  { id: "4010_income", name: "Gross Business Inflows", kind: "income" },
  { id: "5010_expense", name: "Business Expenses (Review)", kind: "expense" },
];

export function loadWorkspaceRoot(): string {
  if (typeof window === "undefined") {
    return "";
  }
  return window.localStorage.getItem(WORKSPACE_ROOT_STORAGE_KEY) ?? "";
}

export function saveWorkspaceRoot(workspaceRoot: string): void {
  if (typeof window === "undefined") {
    return;
  }
  const trimmedRoot = workspaceRoot.trim();
  if (trimmedRoot.length === 0) {
    window.localStorage.removeItem(WORKSPACE_ROOT_STORAGE_KEY);
    return;
  }
  window.localStorage.setItem(WORKSPACE_ROOT_STORAGE_KEY, trimmedRoot);
}

function parseExactCentsBigInt(decimalString: string): bigint {
  const trimmed = decimalString.trim();
  const isNegative = trimmed.startsWith("-");
  const unsignedText = isNegative ? trimmed.slice(1) : trimmed;
  const parts = unsignedText.split(".");
  if (parts.length > 2) {
    return 0n;
  }
  const wholePart = parts[0] ?? "";
  const fractionRaw = parts[1] ?? "";
  if (
    !isDigitsOnly(wholePart) ||
    (parts.length === 2 && !isDigitsOnly(fractionRaw))
  ) {
    return 0n;
  }
  const paddedFraction = fractionRaw.padEnd(2, "0").slice(0, 2);
  const totalCents =
    BigInt(wholePart) * BigInt(CENTS_PER_DOLLAR) + BigInt(paddedFraction);
  return isNegative ? -totalCents : totalCents;
}

function parseAmountCents(decimalString: string): number {
  return Number(parseExactCentsBigInt(decimalString));
}

/** Sums decimal currency strings using exact integer-cent arithmetic (zero float drift). */
export function sumExactDecimalStrings(
  decimalStrings: readonly string[],
): string {
  const totalCents = decimalStrings.reduce(
    (runningTotal, amountText) =>
      runningTotal + parseExactCentsBigInt(amountText),
    0n,
  );
  const isNegative = totalCents < 0n;
  const absoluteCents = isNegative ? -totalCents : totalCents;
  const wholeDollars = absoluteCents / BigInt(CENTS_PER_DOLLAR);
  const remainderCents = absoluteCents % BigInt(CENTS_PER_DOLLAR);
  const signPrefix = isNegative ? "-" : "";
  return `${signPrefix}${wholeDollars.toString()}.${remainderCents.toString().padStart(2, "0")}`;
}

/** Formats an integer or decimal currency string with thousands separators without float conversion. */
export function formatWholeDollarString(decimalString: string): string {
  const trimmed = decimalString.trim();
  const isNegative = trimmed.startsWith("-");
  const unsignedText = isNegative ? trimmed.slice(1) : trimmed;
  const wholeDigits = extractDigits(unsignedText.split(".")[0] ?? "0");
  let firstNonZero = 0;
  while (
    firstNonZero < wholeDigits.length - 1 &&
    wholeDigits[firstNonZero] === "0"
  ) {
    firstNonZero += 1;
  }
  const normalizedWhole =
    wholeDigits.length > 0 ? wholeDigits.slice(firstNonZero) : "0";
  const withCommas = groupThousands(normalizedWhole);
  return `${isNegative ? "-" : ""}$${withCommas}`;
}

function absoluteDecimalString(decimalString: string): string {
  return decimalString.startsWith("-") ? decimalString.slice(1) : decimalString;
}

/** Converts live ingested Rust transactions into rows rendered by `BooksCard`. */
export function mapTransactionsToBookRows(
  transactions: readonly Transaction[],
  taxYear: number,
): BookRow[] {
  return transactions.map((transaction, rowIndex) => {
    const amountCents = parseAmountCents(transaction.amount);
    const isInflow = amountCents >= 0;

    return {
      id: `live-${String(rowIndex)}-${transaction.posted_date}`,
      taxYear,
      date: transaction.posted_date,
      owner: "primary",
      merchant: transaction.raw_description,
      category: isInflow ? "Gross Receipt / Deposit" : "Pending Review",
      tier: isInflow ? "tier_a_conservative" : "needs_receipt",
      amountCents,
      sourcePdf: transaction.source_file,
      sourcePage: transaction.source_line ?? rowIndex + 1,
      verification: isInflow ? "verified" : "needs_proof",
    };
  });
}

/** Builds balanced double-entry journal entries directly from ingested transactions. */
export function mapTransactionsToJournalEntries(
  transactions: readonly Transaction[],
): JournalEntryInput[] {
  return transactions
    .filter((transaction) => parseAmountCents(transaction.amount) !== 0)
    .map((transaction, entryIndex) => {
      const positiveAmount = absoluteDecimalString(transaction.amount);
      const isInflow = !transaction.amount.startsWith("-");

      return {
        id: `ingest_${String(entryIndex + 1)}`,
        date: transaction.posted_date,
        description: transaction.raw_description,
        lines: isInflow
          ? [
              {
                account_id: "1010_cash",
                debit: positiveAmount,
                credit: null,
                memo: transaction.source_file,
              },
              {
                account_id: "4010_income",
                debit: null,
                credit: positiveAmount,
                memo: transaction.raw_description,
              },
            ]
          : [
              {
                account_id: "5010_expense",
                debit: positiveAmount,
                credit: null,
                memo: transaction.raw_description,
              },
              {
                account_id: "1010_cash",
                debit: null,
                credit: positiveAmount,
                memo: transaction.source_file,
              },
            ],
      };
    });
}

/** Builds a deterministic JSON fingerprint string representing binder inputs for SHA-256 sign-off. */
export function buildBinderFingerprintPayload(params: {
  readonly taxYear: number;
  readonly street: string;
  readonly aptUnit: string;
  readonly ingestReport: IngestReport | null;
}): string {
  return JSON.stringify({
    tax_year: params.taxYear,
    street: params.street.trim(),
    apt_unit: params.aptUnit.trim(),
    transaction_count: params.ingestReport?.transactions.length ?? 0,
    expected_ending_balance:
      params.ingestReport?.reconciliation.expected_ending_balance ?? "0.00",
    delta: params.ingestReport?.reconciliation.delta ?? "0.00",
  });
}
