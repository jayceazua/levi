# Levi Pro — Coming Soon Plan (Multi-Client Tax Professionals)

> **Status:** `Coming Soon (Planned — Post Non-Pro)`  
> **Scope Boundary:** No Pro navigation, PTIN/WISP controls, or multi-client vault code is shipped inside the default Self-Filer UI until explicitly opted in. All Self-Filer features remain free, open-source, and single-household.

---

## 1. Purpose & Audience

Levi Pro extends Levi's zero-server, exact-`Decimal` Rust core into an opt-in workspace for **solo practitioners, EAs, CPAs, AFSP preparers, and small tax prep shops** managing multiple clients on local or synced-folder storage — **without** Levi-hosted cloud accounts, per-seat AI lock-in, or uploading client SSNs/W-2s to vendor servers.

It delivers full local-first parity with modern firm platforms (**Planning · Tax Prep · Return Review · Cited Research · Compliance**) while keeping every client's files encrypted on firm-controlled storage.

---

## 2. Multi-Client Local Vault Layout

Opting into `preparer_pro` mode switches storage from a single household root to a firm root with strict client isolation:

```text
<firm_root>/
├── _firm/
│   ├── preparer_profile.json      # Preparer name, PTIN status, AFSP / EA / CPA credentials (separate buckets)
│   ├── wisp_checklist.json        # FTC Safeguards Rule Written Information Security Plan tracker
│   ├── stakeholder_liaison.json   # Local IRS Stakeholder Liaison contacts
│   ├── penalty_schedule.json      # Calendar-year IRC §6695(g) penalty amounts (NEVER tax-year keyed!)
│   ├── knowledge/                 # Opt-in anonymized firm-wide Tier-0 playbook & Super Learner priors (0 client PII)
│   └── clients_index.json         # Multi-client pipeline state, deadlines, and assigned reviewer roles
└── clients/
    └── <client_slug>/
        ├── _levi/                 # Identical Self-Filer vault layout per client (strictly isolated PII vault & RSI)
        └── <YYYY>/
            ├── 01_intake/         # Engagement letter, photo-ID checklist, 5-row dependent intake sheet
            ├── 02_due_diligence/  # 4-box Form 8867 case sheet, Q-A-W-D notes, Form 8948 + Rev. Proc. 2011-25
            ├── 03_workpapers/     # Exact Decimal ledgers, cross-year diffs, tax plans, cited research memos
            └── 04_audit_binder/   # Signed PDF binder, Form 8879 tracker, suite export files, destroy_after_date labels
```

---

## 3. Firm Workflow & Advisory Modules (Planned)

### 3.1 Multi-Client Season Command Center & Team Review Queue

- **Client Roster & Switcher:** Instant switching across `<firm_root>/clients/<client_slug>/` with hard memory/vault isolation so client A's PII, documents, or overrides can never leak into client B.
- **Season Pipeline Board:** Tracks every return across `Intake → Reconciling → First-Pass Prep → Partner Review → Ready for Suite Export → Signed Off`, surfacing per-client `"N items need your call"` counts and upcoming `Form 4868` / `Form 7004` / `IRC §7503` deadlines.
- **Role-Based Sign-Off Chain (`Preparer → Reviewer → Partner`):** Extends `audit_log.jsonl` with multi-reviewer approvals bound to SHA-256 input digests so any late bank statement or W-2 change automatically invalidates prior approvals.

### 3.2 Multi-Client Tax Planning & Client-Facing Advisory Memos

- **Scenario Planner (`2026 Tax Plan · <Client>`):** Side-by-side exact-`Decimal` planning scenarios per client:
  - Entity comparison (`Schedule C` vs. `S-Corp 1120-S` reasonable compensation & FICA savings).
  - Retirement contribution modeling (`SEP-IRA` vs. `Solo 401(k)` employee/employer caps).
  - High-income QBI (`IRC §199A`) W-2 wage / UBIA & SSTB phase-out optimization.
  - Quarterly `1040-ES` safe-harbor schedules and capital-gain / tax-loss harvesting estimates.
- **Client-Ready Advisory Packet Export:** Generates clean Markdown and PDF planning memos where every projected dollar links directly to the underlying `TaxYearRules` formula and IRC authority.

### 3.3 Pro Cited Tax Research & Formal Client Memoranda

- **Expanded Primary Authority Corpus:** Extends `core/src/research.rs` beyond core IRC sections to local/pinned **Treasury Regulations (`Treas. Reg.`)**, **Revenue Procedures (`Rev. Proc.`)**, **Revenue Rulings**, and **IRS Publications**, strictly scoped by effective date window.
- **Optional Local / BYO LLM Research Synthesis (Fail-Closed):** Allows opt-in synthesis using the firm's Ollama server or BYO API key strictly under `aggregates_only_strategy` (zero client PII transmitted), passing every generated answer through `verify_research_citations` so any uncited or hallucinated authority is hard-rejected.
- **Formal Tax Research Memo Export:** Produces structured audit-ready memoranda (`Issue → Short Answer → Scoped Facts → Primary Authorities → Exact Calculation → Risk & Disclosure Notes`) saved into `03_workpapers/` and linked in `04_audit_binder/`.

### 3.4 Firm-Wide Tax RSI Intel & Super Learner (Zero Cross-Client PII)

- **Two-Tier Learning Boundary:**
  - **Client Vault (`clients/<client_slug>/_levi/`):** Stores client-specific vendor rules, overrides, and Super Learner calibrations locally per client.
  - **Anonymized Firm Playbook (`_firm/knowledge/`):** Opt-in promotion of PII-scrubbed, generalized vendor/category mappings and firm substantiation policies into a shared firm Super Learner ensemble (`core/src/rsi/`), gated by the same **zero-regression shadow backtest**, mixed-retailer/P2P safety guard, and 1-click rollback.

### 3.5 Full Complex IRS Schedules & Tax-Suite Export Adapters

- **Extended Pro FormPacks & AcroForm Maps:** Full line-by-line calculation graphs and IRS AcroForm field maps for `Form 8995-A` (complex QBI/SSTB), `Form 4562` (MACRS depreciation & `§179` carryovers), `Form 8829` (actual-expense home office), `Schedule D / Form 8949`, `Schedule E` + `Form 8582` (passive activity limits), `Form 7203` (S-Corp stock & debt basis), and part-year/nonresident multi-state splits.
- **Tax-Suite Export Adapters (Cranston-Inspired):** Structured local export adapters targeting **Drake**, **Lacerte**, **UltraTax CS**, **ProSeries**, and **Intuit ProConnect** — mapping Levi's verified exact-`Decimal` form lines and `Source_Lineage` proofs into each suite's import format without cloud lock-in.
- **Client Missing-Document Follow-Up Drafts:** Generates local email/checklist drafts strictly from unresolved `Needs Proof` rows and prior-year dropped-form findings (reviewed and sent manually by the preparer, never auto-emailed).

### 3.6 Email-Native Intake, Firm Approval Queue, Accounting Connectors & Practice Ops (Maxed Audit Findings)

- **Opt-In Local Email-Native Intake & Drafted Replies:** Local read-only IMAP / Microsoft 365 / Gmail adapter that matches incoming client attachments to `<firm_root>/clients/<client_slug>/<YYYY>/01_intake/`, runs Levi's magic-byte sniffer (`file_sniff.rs`) + Consolidated 1099 / statement extractor (`first_pass.rs`), and drafts client follow-up emails strictly behind a **CPA Approval Gate** (`Approve / Edit / Reject` — never auto-sent, every action written to `audit_log.jsonl`).
- **Firm-Wide PBC Document Chasing & Annual Re-Engagement Questionnaires:** Scales Levi's single-household Missing Documents checklist into a multi-client PBC tracker per engagement, generating individualized missing-form requests (`W-2`, `Consolidated 1099`, `K-1`, `1098`, prior-year dropped forms) and annual re-engagement questionnaires comparing prior-year profiles against current-year life events.
- **Read/Diff Accounting Connectors (No Silent Cloud Mutations):** Optional local adapters for **QuickBooks Online, Xero, Bill.com, Plaid, FreshBooks, and Wave** that normalize external ledgers into Levi's exact-`Decimal` model (`statement_formats.rs` / `ledger.rs`), reconcile bank balances to `$0.00`, and surface discrepancies as read-only diff workpapers before a CPA approves any journal adjustment.
- **Open Workpaper Exchange Schema (`cpa-workpaper-spec` Compatible):** Deterministic JSON Schema import/export for trial balances, tax classification schedules, K-1 rollforwards, and audit trails so firms can interoperate with external MCP agents (`levi-mcp`) and open-source accounting tooling without vendor lock-in.
- **Firm Practice Operations & Multi-Tenant Isolation:** Engagement letter & scope tracking, time/billing workpaper timers, month-end close checklists, AP coding queues, and strict local/self-hosted multi-tenant vault encryption (distinct per-client encryption keys and RBAC role boundaries so staff only unlock assigned clients).

---

## 4. Core IRS Preparer Compliance & Due-Diligence Modules (Planned)

1. **4-Box Form 8867 Case Sheet & Q-A-W-D Notes:** Structured local intake capturing _Question → Answer → Who/When → Document_ contemporaneous notes for EITC, CTC/ACTC/ODC, AOTC, and HOH due-diligence audits.
2. **5-Row Dependent Intake Sheet:** Printable/local worksheet capturing relationship, student months, temporary absences, Form 8332, Form 2120, taxable-only gross income, and joint-return refund-only exception.
3. **Calendar-Year `IRC §6695(g)` Penalty Tracker:** Strictly keyed by **filing calendar year** (never tax year!):
   - Returns filed in **2025**: `$635` per failure (Rev. Proc. 2024-40).
   - Returns filed in **2026**: `$650` per failure (Rev. Proc. 2025-32).
   - Returns filed in **2027**: verify against official IRS `Rev. Proc. 2026-35` PDF before locking (secondary summaries cite `$665`).
   - Flags **employer liability** when a firm permits insufficient due diligence.
4. **Opt-Out Paper Filing (`Form 8948` + `Rev. Proc. 2011-25`):** Tracks that **`Form 8948` does not replace** a separate signed taxpayer paper-choice statement.
5. **Form 8879 & Pub. 1345 24-Hour Reject Countdown:** Tracks signed authorization status and 24-hour perfection/resubmission timers.
6. **Circular 230 & Penalty Guardrails:** Local checklists covering `§10.21` (knowledge of error), `§10.27` (fee rules), `§10.28` (return of client records), `§10.29` (conflicts), `§6695(f)` (refund-check endorsement ban), and `§7216` disclosure/use consents.
7. **PTIN & AFSP Independent Credential Buckets:** Tracks PTIN renewal and AFSP Record of Completion CE credits separately (never conflated).
8. **Document Hygiene & FTC Safeguards Rule WISP:**
   - Engagement letter & photo-ID intake checklist.
   - `destroy_after_date` retention labels (3-year baseline).
   - FTC Safeguards WISP readiness checklist (`500+` affected consumers / `30-day` FTC breach notice rule, warning against plain-email SSN transfers).
   - `IRC §6713` unauthorized disclosure reminders (`$1,000` identity-theft tier / `$50,000` cap context — verify exact current statutory text before locking).
   - Local IRS Stakeholder Liaison directory card.
9. **Multi-Entity & IRS Notice Resolution Extensions:**
   - Cross-entity linking (`1040` ↔ `1120-S` / `1065` / `1120` / `1041` K-1 context).
   - IRS notice response checklists (`CP2000`, `CP504`, `LT11`), `Form 433-A` ability-to-pay workpapers, and First-Time Abatement screening.

---

## 5. Phased Delivery Roadmap (Post-Activation)

| Wave        | Milestone                                        | Core Deliverables                                                                                        |
| ----------- | ------------------------------------------------ | -------------------------------------------------------------------------------------------------------- |
| **Wave P1** | Multi-Client Firm Vault & Pipeline               | Opt-in `preparer_pro` mode, `<firm_root>/clients/` isolation, client switcher, pipeline & sign-off log   |
| **Wave P2** | IRS Preparer Compliance & Due-Diligence Suite    | 4-box Form 8867, Q-A-W-D notes, calendar-year `§6695(g)` tracker, Form 8879/8948, Circular 230 & WISP    |
| **Wave P3** | Client Planning Memos & Pro Research Synthesis   | Multi-year tax plans (S-Corp / QBI / retirement), expanded Treas. Reg./Rev. Proc. corpus & memo export   |
| **Wave P4** | Complex Pro FormPacks & Suite Export Adapters    | `8995-A`, `4562`, `8829`, `7203`, `8582`, plus Drake / Lacerte / UltraTax / ProSeries / ProConnect       |
| **Wave P5** | Firm-Wide Anonymized RSI & Notice Resolution Kit | Cross-client PII-free firm playbook Super Learner, missing-doc drafts, `CP2000` / `433-A` workpapers     |
| **Wave P6** | Email Intake, Approval Queue & Accounting Sync   | Local IMAP/M365/Gmail intake, CPA approval queue, QBO/Xero/Bill.com/Plaid read-diff adapters & JSON spec |

---

## 6. Explicit Non-Goals

- **No direct IRS MeF e-file transmission or EFIN transmitter servers.** Levi Pro generates verified, audit-ready workpapers, Form 8867 notes, tax-suite import files, and binders for licensed filing software.
- **No hosted multi-tenant SaaS database or Levi-owned client portal.** Firms store `<firm_root>/` strictly on local/encrypted drives or their own synced storage.
- **No silent AI calls containing client PII.** Every client remains isolated under `core/src/privacy.rs`, and cross-client learning is strictly restricted to PII-scrubbed generic rules.

---

## 7. Activation Criteria

Self-Filer core prerequisites already shipped on `main`: TY 2018–2026 credits & dependent engine, K-fold Super Learner & Verifier-Gated RSI (`core/src/rsi/`), Interactive Cited Tax Research Q&A (`core/src/research.rs`), Messy Upload First-Pass Prep + Consolidated Brokerage 1099 multi-box extraction (`core/src/first_pass.rs`), magic-byte sniffing & `QIF`/`MT940`/`CAMT.053` statement normalizers (`core/src/file_sniff.rs`, `core/src/statement_formats.rs`), deterministic `Form 1120-S` & `Form 1065` + `Schedule K-1` / `Form 7203` engine (`core/src/passthrough.rs`), local stdio MCP server (`levi-mcp` + `llms.txt`), and the 10-scenario Playwright EDD E2E suite.

Levi Pro implementation (**Wave P1**) begins **only after**:

1. Official IRS/SSA rule-pack PDFs are locally SHA-256 pinned (`filing_gate_passed: true`).
2. Explicit user confirmation to activate the opt-in `preparer_pro` mode flag and start Wave P1.
