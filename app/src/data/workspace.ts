import type {
  AiProvider,
  DemoMerchant,
  JournalEntryInput,
  LedgerAccountDef,
  LifestyleItem,
} from "../types/levi";

interface AiProviderOption {
  readonly id: AiProvider;
  readonly label: string;
}

export const AI_PROVIDER_OPTIONS: readonly AiProviderOption[] = [
  { id: "ollama", label: "Ollama — DeepSeek / Llama (Local, $0)" },
  { id: "gemini", label: "Google Gemini (BYO API Key)" },
  { id: "anthropic", label: "Anthropic Claude (BYO API Key)" },
  { id: "openai", label: "OpenAI (BYO API Key)" },
  { id: "none", label: "No AI — Built-in IRS Rules Only ($0)" },
];

interface ChecklistDoc {
  readonly id: LifestyleItem;
  readonly title: string;
  readonly detail: string;
}

export const CHECKLIST_BY_LIFESTYLE: readonly ChecklistDoc[] = [
  {
    id: "w2",
    title: "W-2 Wage Statement",
    detail: "One PDF per employer",
  },
  {
    id: "schedule_c",
    title: "Bank & Card Statements + 1099-NEC",
    detail: "CSV / OFX / QFX + receipts",
  },
  {
    id: "entity_corp_partnership",
    title: "Entity P&L, Schedule L & K-1s",
    detail: "1120-S, 1120, or 1065 double-entry books",
  },
  {
    id: "stocks_rsus",
    title: "Brokerage Consolidated 1099",
    detail: "1099-B, 1099-DIV, RSU supplement",
  },
  {
    id: "crypto",
    title: "Exchange CSV / Loan Agreements",
    detail: "Separates non-taxable loans from sales",
  },
  {
    id: "rental_homeowner",
    title: "Form 1098 & Property Expenses",
    detail: "Mortgage interest, taxes, repairs",
  },
];

export const INITIAL_DEMO_MERCHANTS: readonly DemoMerchant[] = [
  {
    id: 1,
    name: "Acme Cloud Hosting",
    transactions: 4,
    line: "27a Other",
    amountCents: 18500,
    tier: "tier_a_conservative",
    changed: false,
    source: "Jan-Apr.pdf · p.3 (Cloud & Hosting)",
    note: "Monthly production server hosting matched via your saved Knowledge Graph.",
  },
  {
    id: 2,
    name: "Harbor Legal Counsel LLP",
    transactions: 2,
    line: "17 Legal",
    amountCents: 125000,
    tier: "tier_a_conservative",
    changed: true,
    source: "Jan-Apr.pdf · p.7 (Wire ref #0042)",
    note: "Outside business contract counsel. Keep engagement letter and W-9 inside your receipts folder.",
  },
  {
    id: 3,
    name: "Studio Design Tools",
    transactions: 1,
    line: "18 Office",
    amountCents: 4900,
    tier: "tier_a_conservative",
    changed: false,
    source: "Spouse-Jan-Apr.pdf · p.2 (Software)",
    note: "Business design subscription consistent with prior year.",
  },
  {
    id: 4,
    name: "Local Postage & Shipping",
    transactions: 1,
    line: "27a Other",
    amountCents: 3840,
    tier: "tier_a_conservative",
    changed: false,
    source: "Spouse-May-Dec.pdf · p.5 (Postage)",
    note: "Client document shipping and business postage.",
  },
  {
    id: 5,
    name: "Office Depot Supplies",
    transactions: 2,
    line: "18 Office",
    amountCents: 21480,
    tier: "needs_receipt",
    changed: false,
    source: "Jan-Apr.pdf · p.10 (Office Supplies)",
    note: "Mixed retailer: attach itemized receipt PDF before moving to Conservative.",
  },
  {
    id: 6,
    name: "Delta Air Lines",
    transactions: 1,
    line: "24a Travel",
    amountCents: 61200,
    tier: "tier_b_expanded",
    changed: true,
    source: "May-Dec.pdf · p.12",
    note: "Confirm business trip itinerary and client purpose note before locking.",
  },
  {
    id: 7,
    name: "Sweetgreen Lunch",
    transactions: 1,
    line: "— Personal",
    amountCents: 2260,
    tier: "personal",
    changed: false,
    source: "May-Dec.pdf · p.1 (Dining)",
    note: "Excluded personal meal — does not flow onto Schedule C.",
  },
];

export const DEMO_LEDGER_ACCOUNTS: LedgerAccountDef[] = [
  { id: "1010_cash", name: "Business Checking", kind: "asset" },
  { id: "2010_loan", name: "Note Payable", kind: "liability" },
  { id: "3010_capital", name: "Member Capital", kind: "equity" },
  { id: "4010_revenue", name: "Operating Revenue", kind: "income" },
  { id: "5010_hosting", name: "Cloud Hosting", kind: "expense" },
];

export const DEMO_LEDGER_ENTRIES: JournalEntryInput[] = [
  {
    id: "je_1",
    date: "2024-01-01",
    description: "Initial capital contribution",
    lines: [
      { account_id: "1010_cash", debit: "5000.00", credit: null, memo: null },
      {
        account_id: "3010_capital",
        debit: null,
        credit: "5000.00",
        memo: null,
      },
    ],
  },
  {
    id: "je_2",
    date: "2024-02-15",
    description: "Client invoice collected",
    lines: [
      { account_id: "1010_cash", debit: "2500.10", credit: null, memo: null },
      {
        account_id: "4010_revenue",
        debit: null,
        credit: "2500.10",
        memo: null,
      },
    ],
  },
  {
    id: "je_3",
    date: "2024-03-01",
    description: "Monthly hosting expense",
    lines: [
      { account_id: "5010_hosting", debit: "499.90", credit: null, memo: null },
      { account_id: "1010_cash", debit: null, credit: "499.90", memo: null },
    ],
  },
];

export function formatCents(cents: number): string {
  const absDollars = (Math.abs(cents) / 100).toLocaleString("en-US", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
  return cents < 0 ? `-$${absDollars}` : `$${absDollars}`;
}
