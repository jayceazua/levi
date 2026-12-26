import type { CitationRef, ReviewFlag, WorkflowTemplate } from "../types/levi";

export const CITATIONS: Record<string, CitationRef> = {
  irc63: {
    id: 1,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §63(c) — Standard Deduction",
    detail:
      "Defines basic standard deduction amounts indexed annually (amended by OBBBA for TY2025+).",
    url: "https://www.irs.gov/irb/2025-45_IRB",
  },
  irc162: {
    id: 2,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §162(a) — Trade or Business Expenses",
    detail:
      "Allows ordinary and necessary expenses paid or incurred in carrying on a trade or business.",
    url: "https://www.irs.gov/publications/p334",
  },
  irc199a: {
    id: 3,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §199A — Qualified Business Income",
    detail:
      "Governs pass-through QBI deduction and negative QBI loss carryforwards on Form 8995.",
    url: "https://www.irs.gov/forms-pubs/about-form-8995",
  },
  irc274d: {
    id: 4,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §274(d) — Substantiation Requirements",
    detail:
      "Requires contemporaneous records (amount, date, business purpose, attendees) for auto, travel, and meals.",
    url: "https://www.irs.gov/publications/p463",
  },
  irc702: {
    id: 5,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §702(a) — Partner Income & Credits",
    detail:
      "Separately stated and ordinary business items passed through via Schedule K-1 (Form 1065).",
    url: "https://www.irs.gov/forms-pubs/about-form-1065",
  },
  irc1366: {
    id: 6,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §1366(a) — S-Corp Pass-Through & Basis",
    detail:
      "Pro-rata shareholder pass-through items limited by stock and debt basis (Form 7203).",
    url: "https://www.irs.gov/forms-pubs/about-form-1120-s",
  },
  reg6041: {
    id: 7,
    kind: "regulation",
    jurisdiction: "FED",
    title: "Treas. Reg. §1.6041-1 — Information Reporting",
    detail:
      "Determines when Form 1099-NEC is required for contractor payments (exempting card/payment-processor settlements).",
    url: "https://www.irs.gov/forms-pubs/about-form-1099-nec",
  },
  reg3019100: {
    id: 8,
    kind: "regulation",
    jurisdiction: "FED",
    title: "Treas. Reg. §301.9100-3 — Discretionary Relief",
    detail:
      "Fallback relief standards when automatic late S-Corp election provisions do not apply.",
    url: "https://www.irs.gov/forms-pubs/about-form-2553",
  },
  rp201330: {
    id: 9,
    kind: "admin",
    jurisdiction: "FED",
    title: "Rev. Proc. 2013-30 — Late S-Corp Election Relief",
    detail:
      "Simplified automatic late-election procedure within 3 years and 75 days of intended effective date.",
    url: "https://www.irs.gov/pub/irs-drop/rp-13-30.pdf",
  },
  rp202532: {
    id: 10,
    kind: "admin",
    jurisdiction: "FED",
    title: "Rev. Proc. 2025-32 — TY2026 Inflation Adjustments",
    detail:
      "Official IRS tax-year 2026 standard deduction and bracket inflation adjustments.",
    url: "https://www.irs.gov/pub/irs-drop/rp-25-32.pdf",
  },
  ann202611: {
    id: 11,
    kind: "admin",
    jurisdiction: "FED",
    title: "Announcement 2026-11 (IRB 2026-29)",
    detail:
      "Mid-year 2026 revision raising business standard mileage from $0.725 (Jan–Jun) to $0.76 (Jul–Dec).",
    url: "https://www.irs.gov/pub/irs-irbs/irb26-29.pdf",
  },
  notice202610: {
    id: 12,
    kind: "admin",
    jurisdiction: "FED",
    title: "Notice 2026-10 — H1 2026 Mileage Rates",
    detail:
      "Sets $0.725/mile business standard mileage rate for Jan 1 – Jun 30, 2026.",
    url: "https://www.irs.gov/pub/irs-drop/n-26-10.pdf",
  },
  irc6212: {
    id: 13,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §6212(b) — Last Known Address",
    detail:
      "Governs where IRS statutory notices and verification letters are mailed; report address or apartment/unit changes accurately (Form 8822).",
    url: "https://www.irs.gov/forms-pubs/about-form-8822",
  },
  irc61: {
    id: 14,
    kind: "statute",
    jurisdiction: "FED",
    title: "IRC §61 — Gross Income Defined",
    detail:
      "Requires reporting all income from whatever source derived, including wages, interest, dividends, and business receipts.",
    url: "https://www.irs.gov/forms-pubs/about-form-1040",
  },
};

function cite(key: keyof typeof CITATIONS): CitationRef {
  const found = CITATIONS[key];
  if (!found) {
    throw new Error(`Unknown citation key: ${key}`);
  }
  return found;
}

export const WORKFLOW_TEMPLATES: readonly WorkflowTemplate[] = [
  {
    id: "f1065-technical-review",
    title: "1065 Technical Review",
    category: "Entities",
    forms: "Form 1065 · K-1 · Sch L",
    description:
      "Review a draft Form 1065 against the double-entry trial balance and prior-year return: tie-outs, Schedule L, tax capital, K-1 allocations, and severity-tagged findings.",
    deliverable: "Form_1065_Review_Memo.md + Red/Green Flags",
    steps: [
      {
        title: "Lock Trial Balance & Accounting Method",
        detail:
          "Confirm your trial balance is off by exactly $0.00 and your cash or accrual method matches last year.",
        needsJudgment: false,
        citations: [cite("irc702")],
      },
      {
        title: "Tie Out Schedule L Balance Sheet",
        detail:
          "Check Assets = Liabilities + Partners' Capital and compare beginning balances to prior-year ending Schedule L.",
        needsJudgment: false,
        citations: [cite("irc702")],
      },
      {
        title: "Reconcile M-1 / M-2 Book-to-Tax Differences",
        detail:
          "Surface nondeductible meals (50%), penalties, and tax-exempt income bridging book income to ordinary business income.",
        needsJudgment: false,
        citations: [cite("irc274d")],
      },
      {
        title: "Validate Partner Capital & §704(b)/(c) Allocations",
        detail:
          "Confirm special allocations follow the signed partnership agreement before finalizing K-1 Box 1–20.",
        needsJudgment: true,
        citations: [cite("irc702")],
      },
      {
        title: "Verify Guaranteed Payments & SE Exposure",
        detail:
          "Separate guaranteed payments from distributions and confirm Box 14 self-employment earnings coding.",
        needsJudgment: true,
        citations: [cite("irc702")],
      },
      {
        title: "Confirm Debt Allocation & At-Risk Basis",
        detail:
          "Classify recourse, nonrecourse, and qualified nonrecourse liabilities across partner K-1s.",
        needsJudgment: false,
        citations: [cite("irc702")],
      },
      {
        title: "Cross-Check Depreciation (Form 4562)",
        detail:
          "Reconcile fixed-asset rollforward, MACRS lives, and §179 / bonus elections.",
        needsJudgment: false,
        citations: [cite("irc162")],
      },
      {
        title: "Check 1099-NEC Compliance & W-9 Status",
        detail:
          "Flag contractor payments paid via ACH/check/cash requiring Form 1099-NEC vs. card/processor exemptions.",
        needsJudgment: true,
        citations: [cite("reg6041")],
      },
      {
        title: "Validate K-1 → Personal 1040 Schedule E Bridge",
        detail:
          "Carry K-1 income lines directly into Schedule E on your personal return and verify totals match.",
        needsJudgment: false,
        citations: [cite("irc702"), cite("irc199a")],
      },
      {
        title: "Confirm Final Tax-Year Rules Before Export",
        detail:
          "Verify the active tax year uses finalized IRS rules and limits before saving your filing packet.",
        needsJudgment: false,
        citations: [cite("rp202532")],
      },
      {
        title: "Create Cited Review Summary",
        detail:
          "Save a plain-text review summary with color-coded flags and exact form line references.",
        needsJudgment: false,
        citations: [cite("irc702")],
      },
    ],
  },
  {
    id: "f1040-yoy-email",
    title: "1040 Client Results Summary",
    category: "Returns",
    forms: "Form 1040 · Sch 1–3",
    description:
      "Turn a completed 1040 and prior-year return into a clear year-over-year summary covering income, deductions, carryovers, address/routing checks, and refund delta.",
    deliverable: "1040_YoY_Summary_Memo.md",
    steps: [
      {
        title: "Verify Header, Apt / Unit & Direct Deposit",
        detail:
          "Prevent silent prior-year address rollovers and confirm Lines 35b–35d routing and account numbers.",
        needsJudgment: true,
        citations: [cite("irc6212")],
      },
      {
        title: "Compare Material Income & Deduction Lines",
        detail:
          "Diff W-2, 1099-DIV/B, Schedule C, and Schedule E totals against the prior filed return.",
        needsJudgment: false,
        citations: [cite("irc61"), cite("irc162")],
      },
      {
        title: "Check Carryovers & Credit Limitations",
        detail:
          "Track QBI loss carryforwards (Form 8995), capital loss carryovers, and excess Social Security tax.",
        needsJudgment: false,
        citations: [cite("irc199a")],
      },
      {
        title: "Generate Plain-English Results Summary",
        detail:
          "Produce an audit-traceable summary citing every IRS line and local document source.",
        needsJudgment: false,
        citations: [cite("irc63")],
      },
    ],
  },
  {
    id: "f1120s-basis-check",
    title: "1120-S Basis & Reasonable Comp Check",
    category: "Entities",
    forms: "Form 1120-S · 7203 · K-1",
    description:
      "Audit S-Corp shareholder stock/debt basis, AAA/OAA accounts, pro-rata K-1 allocations, and officer reasonable compensation risk before filing.",
    deliverable: "1120S_Basis_And_Comp_Report.md",
    steps: [
      {
        title: "Confirm Pro-Rata Ownership Percentage",
        detail:
          "Ensure income, losses, and distributions allocate strictly by daily stock ownership.",
        needsJudgment: false,
        citations: [cite("irc1366")],
      },
      {
        title: "Roll Forward Stock & Debt Basis (Form 7203)",
        detail:
          "Apply ordering rules (income, distributions, nondeductible items, deductible losses).",
        needsJudgment: false,
        citations: [cite("irc1366")],
      },
      {
        title: "Review Officer W-2 Reasonable Compensation",
        detail:
          "Flag shareholder distributions exceeding W-2 officer wages for reasonableness documentation.",
        needsJudgment: true,
        citations: [cite("irc162"), cite("irc1366")],
      },
      {
        title: "Tie Out Schedule L & AAA Balance",
        detail:
          "Verify balance sheet and Accumulated Adjustments Account balance to the penny.",
        needsJudgment: false,
        citations: [cite("irc1366")],
      },
      {
        title: "Verify QBI Wage / Property Limitations",
        detail:
          "Pass W-2 wages and UBIA figures on K-1 Box 17 for personal Form 8995 calculation.",
        needsJudgment: false,
        citations: [cite("irc199a")],
      },
      {
        title: "Export K-1 Packet & Review Notes",
        detail:
          "Write shareholder K-1 JSON payloads feeding personal 1040 Schedule E.",
        needsJudgment: false,
        citations: [cite("irc1366")],
      },
    ],
  },
  {
    id: "late-scorp-relief",
    title: "Late S-Corp Election Relief",
    category: "Notices",
    forms: "Form 2553 · Form 8832",
    description:
      "Evaluate eligibility for automatic late S-corporation relief under Rev. Proc. 2013-30, flagging when Form 8832 or discretionary §301.9100-3 relief is required.",
    deliverable: "Late_S_Corp_Relief_Statement.md",
    steps: [
      {
        title: "Check Intended Effective Date Window",
        detail:
          "Confirm request falls within 3 years and 75 days of intended effective date.",
        needsJudgment: false,
        citations: [cite("rp201330")],
      },
      {
        title: "Verify Entity Eligibility & Shareholder Consents",
        detail:
          "Check domestic entity status, single class of stock, and signed shareholder consent statements.",
        needsJudgment: true,
        citations: [cite("rp201330")],
      },
      {
        title: "Confirm Consistent Tax Filing History",
        detail:
          "Verify entity and all shareholders reported income consistent with S-Corp treatment.",
        needsJudgment: true,
        citations: [cite("rp201330")],
      },
      {
        title: "Check Concurrent Form 8832 Requirement",
        detail:
          "Determine whether a deemed LLC classification election is needed alongside Form 2553.",
        needsJudgment: false,
        citations: [cite("rp201330")],
      },
      {
        title: "Assess Discretionary Relief Fallback",
        detail:
          "If automatic criteria fail, flag requirements under Treas. Reg. §301.9100-3.",
        needsJudgment: true,
        citations: [cite("reg3019100")],
      },
      {
        title: "Draft Reasonable Cause Statement",
        detail:
          "Assemble required Rev. Proc. 2013-30 header language and factual chronology.",
        needsJudgment: true,
        citations: [cite("rp201330")],
      },
      {
        title: "Assemble Filing Checklist",
        detail:
          "Bundle signature locations, attachments, and IRS mailing/fax guidance.",
        needsJudgment: false,
        citations: [cite("rp201330")],
      },
    ],
  },
  {
    id: "schedule-c-audit-proof",
    title: "Schedule C Audit-Proofing Pass",
    category: "Returns",
    forms: "Schedule C · SE · 8995",
    description:
      "Reconcile bank statements to $0.00 delta, separate mixed retailers, enforce standard-mileage vs. fuel mutual exclusion, and verify split-year 2026 rates.",
    deliverable: "Schedule_C_Audit_Binder.zip",
    steps: [
      {
        title: "Lock Bank & Card Reconciliation at $0.00",
        detail:
          "Block categorization until beginning + inflows - outflows equals closing statement balance.",
        needsJudgment: false,
        citations: [cite("irc162")],
      },
      {
        title: "Deduplicate Overlapping Statement Exports",
        detail:
          "Preserve legitimate same-day identical charges while dropping overlapping date ranges.",
        needsJudgment: false,
        citations: [cite("irc162")],
      },
      {
        title: "Enforce Standard Mileage vs. Actual Fuel Rule",
        detail:
          "Exclude gas/oil/routine repair charges whenever standard mileage rate is active.",
        needsJudgment: false,
        citations: [cite("irc274d")],
      },
      {
        title: "Split Mid-Year 2026 Mileage Logs",
        detail:
          "Apply $0.725/mi before July 1, 2026 and $0.76/mi on or after July 1, 2026.",
        needsJudgment: false,
        citations: [cite("notice202610"), cite("ann202611")],
      },
      {
        title: "Flag Unsubstantiated Meals & Mixed Retailers",
        detail:
          "Hold ambiguous rows in Needs Receipt until purpose, attendee, or invoice proof is linked.",
        needsJudgment: true,
        citations: [cite("irc274d")],
      },
      {
        title: "Check 1099-NEC Exemptions & Lock Tier A",
        detail:
          "Document card/platform settlement exemptions and lock conservative Tier A totals.",
        needsJudgment: true,
        citations: [cite("reg6041")],
      },
    ],
  },
  {
    id: "irs-notice-response",
    title: "IRS Notice & Transcript Response",
    category: "Notices",
    forms: "CP2000 · Transcripts · 1040-X",
    description:
      "Compare an IRS notice against your local filed return, Wage & Income transcript, and bank proof to build a cited deadline-tracked response package.",
    deliverable: "IRS_Notice_Response_Packet.md",
    steps: [
      {
        title: "Extract Notice Code, Tax Year & Deadline",
        detail:
          "Capture response deadline locally and verify your mailing address includes the correct apartment or unit number.",
        needsJudgment: true,
        citations: [cite("irc6212")],
      },
      {
        title: "Diff Wage & Income Transcript vs. Filed Return",
        detail:
          "Match every W-2, 1099-NEC, 1099-B, and 1099-DIV line against local source docs.",
        needsJudgment: false,
        citations: [cite("irc61")],
      },
      {
        title: "Check Identity Verification / Direct Deposit Status",
        detail:
          "Verify whether an address change or return variance triggered an IRS verification hold.",
        needsJudgment: true,
        citations: [cite("irc6212")],
      },
      {
        title: "Draft Cited Point-by-Point Explanation",
        detail:
          "Attach only the specific supporting statements proving each contested dollar.",
        needsJudgment: true,
        citations: [cite("irc162")],
      },
      {
        title: "Package Certified-Mail Response Checklist",
        detail:
          "Keep copies, proof of mailing, and dated log inside your tax year folder.",
        needsJudgment: false,
        citations: [cite("irc6212")],
      },
    ],
  },
];

export const INITIAL_REVIEW_FLAGS: readonly ReviewFlag[] = [
  {
    id: "flag-addr-apt",
    severity: "red",
    formRef: "Form 1040 · Header",
    title: "Verify apartment / unit number before filing",
    summary:
      "Confirm prior-year rollover did not append or drop an apartment or unit number on the mailing address.",
    impact: "Prevents missed IRS verification letters",
    citations: [cite("irc6212")],
  },
  {
    id: "flag-w9-1099",
    severity: "red",
    formRef: "Sch C · Line 17",
    title: "Confirm W-9 & 1099-NEC status on legal counsel payment",
    summary:
      "Harbor Legal Counsel LLP ($1,250.00 in Jan-Apr.pdf p.7) requires a W-9 on file and Form 1099-NEC reporting if paid by check or ACH (legal services are reportable even for corporations).",
    impact: "$1,250.00 deduction needs W-9 proof",
    citations: [cite("reg6041"), cite("irc162")],
  },
  {
    id: "flag-travel-receipt",
    severity: "green",
    formRef: "Sch C · Line 24a",
    title: "Attach trip itinerary for Delta Air Lines ($612.00)",
    summary:
      "Airfare in May-Dec.pdf p.12 requires a dated receipt and business-purpose note under IRC §274(d) before claiming.",
    impact: "$612.00 travel deduction",
    citations: [cite("irc274d"), cite("irc162")],
  },
  {
    id: "flag-qbi-carryforward",
    severity: "green",
    formRef: "Form 8995 · QBI",
    title: "Check prior-year negative QBI carryforward",
    summary:
      "Confirm any prior-year Schedule C or K-1 loss carryforward rolls properly into current-year Form 8995.",
    impact: "Audit continuity & future offset",
    citations: [cite("irc199a"), cite("irc702")],
  },
  {
    id: "flag-sch-l-balanced",
    severity: "cleared",
    formRef: "1065 / 1120-S · Sch L",
    title: "Schedule L balance sheet ties to $0.00",
    summary:
      "Assets equal Liabilities + Equity across the reconciled trial balance.",
    impact: "Exact zero-cent balance",
    citations: [cite("irc702"), cite("irc1366")],
  },
  {
    id: "flag-k1-dag",
    severity: "cleared",
    formRef: "K-1 → 1040 Sch E",
    title: "Pass-through K-1 totals tie to Schedule E",
    summary:
      "Form 1065 Box 1 and 1120-S Box 1 sum directly into Schedule E Line 32 with zero rounding errors.",
    impact: "Checked automatically",
    citations: [cite("irc702"), cite("irc1366")],
  },
];
