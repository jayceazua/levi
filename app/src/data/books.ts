import type { BookRow } from "../types/levi";

const STATEMENT_PAIRS_BY_YEAR: Readonly<
  Record<number, readonly [string, string]>
> = {
  2018: ["Q1-Statements.pdf", "Q4-Statements.pdf"],
  2021: ["03-March.pdf", "09-September.pdf"],
  2024: ["Jan-Apr.pdf", "May-Dec.pdf"],
};

/** Purely synthetic multi-year ledger rows illustrating CSV ↔ PDF traceability. */
function makeYearBooks(year: number): readonly BookRow[] {
  const yearLabel = String(year);
  const [firstHalf, secondHalf] = STATEMENT_PAIRS_BY_YEAR[year] ?? [
    "Jan-Jun.pdf",
    "Jul-Dec.pdf",
  ];

  return [
    {
      id: `${yearLabel}-1`,
      taxYear: year,
      date: `${yearLabel}-01-14`,
      owner: "primary",
      merchant: "Acme Cloud Hosting",
      category: "Sch C · Hosting",
      tier: "tier_a_conservative",
      amountCents: -18500,
      sourcePdf: firstHalf,
      sourcePage: 3,
      verification: "verified",
    },
    {
      id: `${yearLabel}-2`,
      taxYear: year,
      date: `${yearLabel}-02-09`,
      owner: "primary",
      merchant: "Harbor Legal Counsel LLP",
      category: "Sch C · Legal",
      tier: "tier_a_conservative",
      amountCents: -125000,
      sourcePdf: firstHalf,
      sourcePage: 7,
      verification: "verified",
    },
    {
      id: `${yearLabel}-3`,
      taxYear: year,
      date: `${yearLabel}-03-19`,
      owner: "primary",
      merchant: "Office Depot Supplies",
      category: "Sch C · Supplies",
      tier: "needs_receipt",
      amountCents: -21480,
      sourcePdf: firstHalf,
      sourcePage: 10,
      verification: "needs_proof",
    },
    {
      id: `${yearLabel}-4`,
      taxYear: year,
      date: `${yearLabel}-04-04`,
      owner: "spouse",
      merchant: "Studio Design Tools",
      category: "Sch C · Software",
      tier: "tier_a_conservative",
      amountCents: -4900,
      sourcePdf: "Spouse-" + firstHalf,
      sourcePage: 2,
      verification: "verified",
    },
    {
      id: `${yearLabel}-5`,
      taxYear: year,
      date: `${yearLabel}-05-12`,
      owner: "primary",
      merchant: "Sweetgreen Lunch",
      category: "Personal · Dining",
      tier: "personal",
      amountCents: -2260,
      sourcePdf: secondHalf,
      sourcePage: 1,
      verification: "personal",
    },
    {
      id: `${yearLabel}-6`,
      taxYear: year,
      date: `${yearLabel}-07-22`,
      owner: "primary",
      merchant: "Delta Air Lines",
      category: "Sch C · Travel",
      tier: "tier_b_expanded",
      amountCents: -61200,
      sourcePdf: secondHalf,
      sourcePage: 12,
      verification: "needs_proof",
    },
    {
      id: `${yearLabel}-7`,
      taxYear: year,
      date: `${yearLabel}-08-08`,
      owner: "primary",
      merchant: "Stripe Merchant Payout",
      category: "Sch C · Gross Receipts",
      tier: "tier_a_conservative",
      amountCents: 485000,
      sourcePdf: secondHalf,
      sourcePage: 14,
      verification: "verified",
    },
    {
      id: `${yearLabel}-8`,
      taxYear: year,
      date: `${yearLabel}-10-18`,
      owner: "spouse",
      merchant: "Local Postage & Shipping",
      category: "Sch C · Postage",
      tier: "tier_a_conservative",
      amountCents: -3840,
      sourcePdf: "Spouse-" + secondHalf,
      sourcePage: 5,
      verification: "verified",
    },
  ];
}

export function getDemoBookRows(taxYear: number): readonly BookRow[] {
  return makeYearBooks(taxYear);
}
