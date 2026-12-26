import type { AuthorityCitation } from "../types/levi";

export const RESEARCH_QUICK_PROMPTS: readonly string[] = [
  "How does IRC §199A QBI apply to my Schedule C net profit?",
  "What are the business mileage rules and split rates?",
  "What is the business meal deduction limit under IRC §274?",
  "How do I qualify for the IRC §280A home office deduction?",
  "How does current domicile differ from prior-year state residency?",
];

export const IRC_AUTHORITIES = {
  qbi199A: {
    citation: "IRC §199A",
    title: "Qualified Business Income (QBI) deduction (Form 8995)",
    effective_window: "2018-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Allows eligible sole proprietors and pass-through owners to deduct up to 20% of qualified business income, subject to taxable-income, W-2 wage/property, and SSTB limits.",
  },
  seHalf164F: {
    citation: "IRC §164(f)",
    title: "Deduction for one-half of base self-employment taxes",
    effective_window: "1990-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Reduces qualified business income by the deductible half of base self-employment tax before computing the 20% QBI deduction.",
  },
  substantiation274D: {
    citation: "IRC §274(d)",
    title: "Substantiation required for travel, meals, and vehicle logs",
    effective_window: "1963-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Requires contemporaneous date, destination, business purpose, and itemized receipts or odometer logs.",
  },
  meals274N: {
    citation: "IRC §274(n)",
    title: "Standard 50% limitation on business meal deductions",
    effective_window: "1994-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Limits ordinary and necessary business food and beverage expenses to 50% unless a specific statutory exception applies.",
  },
  homeOffice280A: {
    citation: "IRC §280A",
    title: "Business use of home (Home Office, Form 8829)",
    effective_window: "1976-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Allows a home office deduction only for space used regularly and exclusively as a principal place of business.",
  },
  ordinary162A: {
    citation: "IRC §162(a)",
    title: "Ordinary and necessary trade or business expenses",
    effective_window: "1954-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Allows deducting ordinary and necessary expenses paid or incurred during the tax year in carrying on a trade or business.",
  },
  lastKnownAddress6212B: {
    citation: "IRC §6212(b)",
    title: "Last known address for IRS statutory notices",
    effective_window: "1954-01-01..9999-12-31",
    status: "enacted",
    summary:
      "Keeps current mailing domicile accurate for IRS notices without overwriting prior-year state residency.",
  },
} as const satisfies Record<string, AuthorityCitation>;
