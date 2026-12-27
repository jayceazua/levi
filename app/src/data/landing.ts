import type { AppTab } from "../types/levi";

export interface LandingFeatureCard {
  readonly id: string;
  readonly label: string;
  readonly title: string;
  readonly description: string;
  readonly ctaLabel: string;
  readonly targetTab: AppTab;
}

export interface ComparisonRow {
  readonly capability: string;
  readonly levi: string;
  readonly blueJ: string;
  readonly turboTax: string;
  readonly taxGpt: string;
}

export const LANDING_FEATURES: readonly LandingFeatureCard[] = [
  {
    id: "forms",
    label: "Forms & Books",
    title: "Reconcile statements and prepare worksheets locally",
    description:
      "Drop W-2s, brokerage 1099s, K-1s, and bank exports (CSV, OFX, QIF, and international statements). Levi removes duplicates, balances totals to the penny, and prepares Form 1040, Schedule C, 1120-S, and 1065 worksheets.",
    ctaLabel: "Open Tax Forms",
    targetTab: "forms",
  },
  {
    id: "memory",
    label: "Self-Learning Rules",
    title: "Remember your tax rules from year to year",
    description:
      "Confirm an expense or vendor rule once and Levi saves it on your computer for next year. New rules are checked against past returns before saving, expired IRS rules stay blocked, and mixed stores like Amazon or Venmo still require a receipt.",
    ctaLabel: "Open Tax Memory",
    targetTab: "knowledge",
  },
  {
    id: "research",
    label: "Research & Prior-Year Diff",
    title: "Check IRS citations and spot year-over-year changes",
    description:
      "Look up federal tax rules offline with direct IRS code citations (such as IRC §199A, §274, and §280A), and compare two tax years side by side to catch missing forms, address changes, or residency moves.",
    ctaLabel: "Open Cited Research",
    targetTab: "workflows",
  },
  {
    id: "mcp",
    label: "Local AI Agent Tools",
    title: "Connect Claude, Cursor, or any MCP assistant locally",
    description:
      "Expose 6 local tax tools directly on your machine over a private local channel with no open network ports. Your AI calls exact decimal calculations and IRS rules instead of guessing.",
    ctaLabel: "View Local MCP Setup",
    targetTab: "privacy",
  },
];

export const COMPARISON_ROWS: readonly ComparisonRow[] = [
  {
    capability: "Where your files & SSNs live",
    levi: "Your computer + encrypted ID vault",
    blueJ: "Cloud platform",
    turboTax: "Intuit cloud",
    taxGpt: "Company cloud",
  },
  {
    capability: "AI privacy",
    levi: "Offline by default, or scrubbed before sending",
    blueJ: "Cloud AI prompts",
    turboTax: "Intuit Assist (cloud)",
    taxGpt: "Raw docs uploaded",
  },
  {
    capability: "Forms & brokerage 1099s",
    levi: "1040, Schedule C, 1120-S, 1065 K-1 & consolidated 1099s",
    blueJ: "Research only (no forms)",
    turboTax: "Paid tiers & cloud import",
    taxGpt: "Cloud upload",
  },
  {
    capability: "Self-learning rules",
    levi: "Saved locally on your machine with 1-click undo",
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
    levi: "Free · Exports ready-to-file binder (e-filing separate)",
    blueJ: "Enterprise subscription · Research",
    turboTax: "Paid tiers & upsells · E-file",
    taxGpt: "Subscription · Assisted",
  },
];
