import type { AppTab } from "../types/levi";

export interface JourneyStep {
  readonly number: string;
  readonly title: string;
  readonly summary: string;
  readonly detail: string;
  readonly targetTab: AppTab;
}

export interface ShowcaseRow {
  readonly title: string;
  readonly meta: string;
  readonly tag: string;
  readonly tone: "red" | "green" | "neutral";
}

export interface ShowcaseTabItem {
  readonly id: "firstpass" | "flags" | "diff" | "research" | "mcp";
  readonly tabLabel: string;
  readonly heading: string;
  readonly description: string;
  readonly bullets: readonly string[];
  readonly ctaLabel: string;
  readonly targetTab: AppTab;
  readonly previewTitle: string;
  readonly previewMeta: string;
  readonly previewRows: readonly ShowcaseRow[];
}

export interface ComparisonRow {
  readonly capability: string;
  readonly levi: string;
  readonly blueJ: string;
  readonly turboTax: string;
  readonly taxGpt: string;
}

export interface PreviewShortcut {
  readonly label: string;
  readonly meta: string;
  readonly tab: AppTab;
}

export const SHOWCASE_TABS: readonly ShowcaseTabItem[] = [
  {
    id: "firstpass",
    tabLabel: "First-Pass Prep",
    heading: "Drop a messy pile. Get a sourced Form 1040 in seconds.",
    description:
      "Drop W-2s, Consolidated Brokerage 1099s (INT + DIV + B), K-1s, 1098s, and receipts into one dropzone. Levi removes duplicates, sorts folders, fills lines with green source badges, and flags judgment decisions in red.",
    bullets: [
      "Splits a single Consolidated 1099 straight onto Lines 2b, 3b, and 7",
      "Detects CSV, OFX, QIF, MT940, and CAMT.053 statements even when files are misnamed",
      "Never guesses gray-area tax choices — flags Home Office, Itemized, and Dependents inline",
    ],
    ctaLabel: "Open Tax Forms",
    targetTab: "forms",
    previewTitle: "Prepared Form 1040 · First Pass",
    previewMeta: "Local only · Verified",
    previewRows: [
      {
        title: "Line 1a Wages · $84,200.00",
        meta: "✓ W-2 · Northwind Co. (Box 1)",
        tag: "Sourced",
        tone: "green",
      },
      {
        title: "Lines 2b / 3b / 7 · Brokerage 1099",
        meta: "✓ Consolidated 1099 · Vanguard (INT + DIV + B)",
        tag: "Multi-Box",
        tone: "green",
      },
      {
        title: "Line 8 Other Income · $6,950.00",
        meta: "✓ Schedule K-1 · Ridge LLC (1065 / 1120-S)",
        tag: "Sourced",
        tone: "green",
      },
      {
        title: "Attention: Home office & Standard vs. Itemized",
        meta: "Pick Simplified ($5/sq ft), Schedule A, or flag for your CPA",
        tag: "Attention",
        tone: "red",
      },
    ],
  },
  {
    id: "flags",
    tabLabel: "Review Flags",
    heading: "Catch errors early. Keep every valid write-off.",
    description:
      "Levi sorts every item on your return into three clear buckets so you focus only on decisions that matter before filing.",
    bullets: [
      "Flags missing apartment numbers, W-9s, and mismatched bank totals",
      "Locks tax math until your imported statement totals match to the penny",
      "Links deductions to their statement page and matching IRS code",
    ],
    ctaLabel: "Open Review Flags",
    targetTab: "merchants",
    previewTitle: "Return Review Queue",
    previewMeta: "Example · TY 2024",
    previewRows: [
      {
        title: "Verify apartment / unit number",
        meta: "Form 1040 Header · Prevents missed IRS notices",
        tag: "Attention",
        tone: "red",
      },
      {
        title: "Confirm W-9 on legal counsel payment",
        meta: "Schedule C Line 17 · Harbor Legal Counsel LLP",
        tag: "Needs Proof",
        tone: "red",
      },
      {
        title: "2024 IRS business mileage ($0.67/mi)",
        meta: "Schedule C Line 9 · Verify mileage log before claiming",
        tag: "Deduction",
        tone: "green",
      },
      {
        title: "Statement balance ties to the cent",
        meta: "Deposits and outflows match your bank total ($0.00 variance)",
        tag: "Cleared",
        tone: "neutral",
      },
    ],
  },
  {
    id: "diff",
    tabLabel: "Prior-Year Check",
    heading: "Spot silent changes from last year's return.",
    description:
      "Compare two tax years side by side to catch dropped forms, moved addresses, state residency changes, and unusual shifts in deductions.",
    bullets: [
      "Catches missing W-2s or 1099s that appeared in previous years",
      "Tracks current domicile separately from prior-year state of residence",
      "Carries forward capital losses and depreciation across tax years",
    ],
    ctaLabel: "Open Prior-Year Check",
    targetTab: "diff",
    previewTitle: "Year-over-Year Comparison",
    previewMeta: "TY 2023 → TY 2024",
    previewRows: [
      {
        title: "State residency override",
        meta: "Current domicile TX kept separate from prior-year CA return",
        tag: "Protected",
        tone: "green",
      },
      {
        title: "Apartment / Unit",
        meta: "Changed since prior filed return",
        tag: "Attention",
        tone: "red",
      },
      {
        title: "Form 1099-NEC",
        meta: "Verify expected client payouts are present",
        tag: "Review",
        tone: "green",
      },
    ],
  },
  {
    id: "research",
    tabLabel: "Cited Research",
    heading: "Ask federal tax questions with verified IRS citations.",
    description:
      "Look up year-pinned IRS rules and worked math estimates locally. Personal identifiers are stripped automatically.",
    bullets: [
      "Every answer cites primary IRS code sections (such as IRC §199A, §274, and §280A)",
      "Automatically scopes rules to the selected tax year so expired limits never apply",
      "Optionally saves verified research memos straight into your local knowledge graph",
    ],
    ctaLabel: "Open Cited Research",
    targetTab: "workflows",
    previewTitle: "Cited Tax Research Q&A",
    previewMeta: "Offline · Verified",
    previewRows: [
      {
        title: "IRC §199A · Qualified Business Income",
        meta: "20% QBI estimate net of deductible half of SE tax (Form 8995)",
        tag: "Verified",
        tone: "green",
      },
      {
        title: "IRC §274(n) · Business Meals",
        meta: "50% limit for 2024+ with itemized receipt and purpose log",
        tag: "TY 2024",
        tone: "neutral",
      },
      {
        title: "IRC §280A · Home Office",
        meta: "Simplified $5/sq ft up to 300 sq ft ($1,500 cap)",
        tag: "Verified",
        tone: "green",
      },
    ],
  },
  {
    id: "mcp",
    tabLabel: "Local MCP",
    heading: "Bring your own AI via Local MCP with exact tax math.",
    description:
      "Connect Claude, Cursor, Antigravity, or any MCP-compatible assistant straight to Levi on your computer. Your AI calls verified local tax tools instead of guessing.",
    bullets: [
      "Exposes 6 local MCP tools: statement reconciliation, messy doc prep, Form 1120-S, Form 1065, cited IRS research, and Tax RSI",
      "Runs directly on your computer over stdio with no open network ports",
      "Returns exact decimal math tied to IRS rules instead of AI guesses",
    ],
    ctaLabel: "View Local MCP Setup",
    targetTab: "privacy",
    previewTitle: "Local MCP Server (6 Tools)",
    previewMeta: "Stdio · Local only",
    previewRows: [
      {
        title: "Reconcile Bank Statements",
        meta: "CSV, OFX, QIF, MT940 & CAMT.053 verified to $0.00 variance",
        tag: "MCP",
        tone: "green",
      },
      {
        title: "Organize Messy Tax Drop",
        meta: "Extracts W-2, Consolidated 1099, K-1, and 1098 boxes locally",
        tag: "MCP",
        tone: "green",
      },
      {
        title: "Evaluate Form 1120-S (S-Corp)",
        meta: "Form 7203 basis, Schedule M-2 AAA, and Rev. Rul. 74-44 checks",
        tag: "MCP",
        tone: "green",
      },
      {
        title: "Evaluate Form 1065 (Partnership)",
        meta: "Partner K-1 allocations, guaranteed payments, and §704(b) capital",
        tag: "MCP",
        tone: "green",
      },
      {
        title: "Cited Federal Tax Research",
        meta: "Year-pinned IRS rule lookup with local PII redaction",
        tag: "MCP",
        tone: "neutral",
      },
      {
        title: "Local Tax RSI Engine",
        meta: "Tests and saves confirmed vendor rules into your knowledge graph",
        tag: "MCP",
        tone: "neutral",
      },
    ],
  },
];

export const JOURNEY_STEPS: readonly JourneyStep[] = [
  {
    number: "01",
    title: "Answer a few quick questions",
    summary: "Pick your filing status, dependents, and income types.",
    detail:
      "W-2 job, freelance work, investments, or pass-through business. Levi builds your missing-docs checklist right away.",
    targetTab: "onboarding",
  },
  {
    number: "02",
    title: "Choose a folder on your device",
    summary: "Save everything locally or inside your own synced cloud folder.",
    detail:
      "Statements and notes stay in ordinary folders you control, with no mandatory cloud account.",
    targetTab: "storage",
  },
  {
    number: "03",
    title: "Pick your privacy boundary",
    summary: "Stay completely offline or connect your own AI key.",
    detail:
      "SSNs, EINs, emails, phone numbers, street addresses, and account numbers are removed before anything leaves your computer. Offline mode sends zero bytes.",
    targetTab: "privacy",
  },
  {
    number: "04",
    title: "Drop messy docs and review flags",
    summary:
      "Add bank statements, W-2s, Consolidated 1099s, K-1s, and prior returns.",
    detail:
      "Levi removes duplicates, balances totals to $0.00, extracts Form 1040 boxes, and flags judgment calls inline.",
    targetTab: "forms",
  },
  {
    number: "05",
    title: "Export your filing binder",
    summary: "Take a clean, cited packet to free filing or your CPA.",
    detail:
      "Every figure links back to its source statement page and matching IRS citation.",
    targetTab: "export",
  },
];

export const COMPARISON_ROWS: readonly ComparisonRow[] = [
  {
    capability: "Where your files & SSNs live",
    levi: "Your local folder + encrypted ID vault",
    blueJ: "Cloud platform",
    turboTax: "Intuit cloud",
    taxGpt: "Company cloud",
  },
  {
    capability: "Outbound AI privacy",
    levi: "0-byte offline mode or scrubbed filter",
    blueJ: "Cloud AI prompts",
    turboTax: "Intuit Assist (cloud)",
    taxGpt: "Raw docs uploaded",
  },
  {
    capability: "Messy drop & Consolidated 1099",
    levi: "Auto-organizes & extracts locally (0 bytes)",
    blueJ: "Research only (no prep)",
    turboTax: "Brokerage cloud import",
    taxGpt: "Cloud upload",
  },
  {
    capability: "Business & pass-through forms",
    levi: "Schedule C + 1120-S / 1065 K-1 & basis",
    blueJ: "Research only (no forms)",
    turboTax: "Paid Business tier",
    taxGpt: "Paid tiers",
  },
  {
    capability: "Knowledge graph & self-learning",
    levi: "Local Tax RSI + Super Learner + 1-click undo",
    blueJ: "Vendor-owned",
    turboTax: "None",
    taxGpt: "Vendor-owned",
  },
  {
    capability: "Local AI agent tools (MCP)",
    levi: "Built-in local MCP server (Claude, Cursor & AI tools)",
    blueJ: "None",
    turboTax: "None",
    taxGpt: "None",
  },
  {
    capability: "Price & filing",
    levi: "Free · Exports verified filing binder",
    blueJ: "Enterprise subscription · Research",
    turboTax: "Paid tiers & upsells · E-file",
    taxGpt: "Subscription · Assisted",
  },
];

export const PREVIEW_SHORTCUTS: readonly PreviewShortcut[] = [
  {
    label: "Tax Forms & Messy Upload",
    meta: "Form 1040, Schedule C, 1120-S & 1065 + K-1",
    tab: "forms",
  },
  {
    label: "Books & Statements",
    meta: "CSV, OFX, QIF, MT940 & CAMT.053 tied to $0.00",
    tab: "books",
  },
  {
    label: "Cited Research",
    meta: "Offline IRS rule Q&A with verified citations",
    tab: "workflows",
  },
  {
    label: "Knowledge Graph",
    meta: "Local Tax RSI memory & Super Learner rules",
    tab: "knowledge",
  },
];
