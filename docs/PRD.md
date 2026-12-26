# Levi (`levi_taxman`) — Product Requirements Document (v2.1)

**Status:** Active Blueprint (Shipped Core + Desktop v0.1.x)  
**Last Updated:** December 24, 2026  
**License:** MIT (Open Source)  
**Scope:** U.S. Federal taxes only (`Form 1040` + `Schedule C` primary focus; starter FormPacks for `1041`, `1065`, `1120`, `1120-S`, and `990`; no state income tax engines in core)

> _Levi is named after Levi (Matthew), the tax collector who left the old system behind for something honest._

---

## 1. Executive Summary

Millions of freelancers, side-hustlers, and small business owners dread tax season because existing options force a bad trade-off:

- **Paid preparers** hide their math, rush through disorganized folders, and introduce costly rollover mistakes.
- **Commercial AI tax apps** lock sensitive financial records inside a third-party cloud, bind your tax history to one vendor's model, and charge recurring markups.

**Levi is a free, open-source, local-first U.S. Federal tax bookkeeping, reconciliation, and Schedule C engine powered by Tax RSI Intel — a local Recursive Self-Improvement (RSI) personal knowledge graph.** Users own 100% of their data inside a folder of their choice (local drive or synced cloud folder such as Dropbox, Google Drive, iCloud, or OneDrive). Levi owns **zero servers, zero databases, zero user accounts, and zero telemetry**. AI is optional and bring-your-own (local models via Ollama for `$0` or user-supplied API keys for Gemini, Claude, or OpenAI), strictly gated behind an auditable privacy firewall (`core/src/privacy.rs`).

---

## 2. Evolution from v1 (Aug 2025 SaaS Draft) to v2.1 (Open-Source Local-First + Tax RSI Intel)

Levi began in August 2025 as a cloud SaaS concept (`Levi PRD` & `PR/FAQ`). Moving to an open-source, local-first desktop architecture resolves every major operational, trust, and cost risk identified in v1:

| Area                        | v1 Draft (Aug 2025 — Cloud SaaS)                                           | v2.1 Shipped Architecture (Dec 2026 — Open Source)                                                                                                 | Why v2.1 Wins                                                                   |
| --------------------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| **Data Custody & Security** | Cloud DB, user accounts/MFA, SOC 2, AES-256 hosted storage, built-in Plaid | **Zero Levi servers**; plain folders on user's chosen drive or synced cloud folder                                                                 | Eliminates centralized breach liability, hosting cost, and user distrust        |
| **Learning & Intelligence** | Siloed provider-hosted LLM with no portable user memory                    | **Tax RSI Intel** (`_levi/knowledge/`): local Markdown knowledge graph with Recursive Self-Improvement (RSI) write-back across years & model swaps | Compounds accuracy at Tier 0 (`$0` tokens) with zero model lock-in              |
| **Expert Review Cost**      | In-house tax experts reviewing user transactions _(high ongoing cost)_     | **Free MIT core**; optional flat-fee external **EA / CPA / tax attorney** review only when desired                                                 | Removes fixed staffing burn while serving complex filers                        |
| **AI & Privacy**            | Cloud LLM / custom ML + internal HITL access                               | **Hard allowlist firewall** (`core/src/privacy.rs`) + 3 explicit privacy modes + BYO model                                                         | Auditable directly in source code; zero black-box data exposure                 |
| **IRS Export Risk**         | Single dependency on **IRS Direct File** XML/JSON specs                    | **Pre-filled official IRS AcroForm PDFs + Audit Binder + workbook** via modular exporter                                                           | No external dependency on Direct File availability or Schedule C coverage       |
| **Accuracy Safeguard**      | Target `>90%` AI classification accuracy                                   | **Hard `$0.00` balance reconciliation gate** + exact `Decimal` math + clickable source-proof lineage + 7-scenario Playwright EDD evals             | Stops silent OCR, row-shift, and hallucination errors before tax math ever runs |

---

## 3. Target Personas

### 3.1 Primary Persona — Alex (Freelancer / Solopreneur)

- **Profile:** Freelance designer/developer with variable 1099-NEC and project income, co-mingling business and personal spending in one checking account.
- **Goals:** Capture every legitimate Schedule C deduction, compare conservative vs. expanded audit posture transparently, backfill older tax years as records surface, and avoid year-end panic.
- **Pain Points:** _"I don't know what I can safely write off,"_ _"I dread sorting a year of bank statements,"_ and _"CPA retainers are expensive for my stage."_

### 3.2 Secondary Persona — Maria (W-2 + Side Hustler)

- **Profile:** Full-time W-2 employee running a profitable side business (e.g., Etsy shop or consulting LLC) who moved states between tax years.
- **Goals:** Cleanly separate side-business revenue/expenses from personal spending, track current domicile separately from prior-year state of residence, maintain audit-proof receipts, and catch rollover mistakes against prior-year returns.
- **Pain Points:** _"Receipts and materials are scattered everywhere,"_ and _"I worry one careless rollover error will trigger an IRS notice."_

---

## 4. Core Principles (Non-Negotiable)

1. **Zero Data Custody:** Levi operates no backend servers, no database, no login, and no analytics. All state lives exclusively inside `<user_root>/_levi/` and `<user_root>/<YYYY>/`.
2. **Exact Arithmetic:** Every monetary value uses exact `rust_decimal::Decimal` arithmetic quantized to cents (`$0.01`) — never binary `float`.
3. **Fail-Closed Reconciliation:** Levi refuses to run tax math on statements that fail `Beginning + Inflows − Outflows == Ending` to `$0.00`.
4. **Fail-Closed Privacy Firewall:** Outbound AI calls accept only validated allowlist payloads built by `core/src/privacy.rs`. SSNs, EINs, routing/account numbers, full legal names, street addresses, and raw statements never leave the device.
5. **Compounding Portable Memory (Tax RSI Intel):** Every confirmed classification, receipt policy, and correction writes back into a plain-text local knowledge graph (`_levi/knowledge/`). Users super-learn across tax years without fine-tuning remote models or locking into any single AI provider.
6. **Full Provenance:** Every dollar on the output Schedule C / Form 1040 links back to its exact source document, page/line reference, classification layer, and IRS rule citation.
7. **Non-Dev Friendly:** Distributed as native desktop installers (macOS Apple Silicon & Intel `.dmg`, Windows `.msi`/`.exe`, Linux `.AppImage`/`.deb`/`.rpm` with `SHA256SUMS.txt`) via automated GitHub Releases — no terminal or runtime setup required.

---

## 5. User-Owned Storage Structure

On first run, users choose any directory (`~/Taxes/`, `D:\Levi_Taxes\`, or a locally synced Dropbox / Google Drive / iCloud / OneDrive folder — zero OAuth required):

```text
<User-Chosen Root>/
├── _levi/                           # App metadata (kept out of year folders)
│   ├── profile.json                 # Guided Setup answers & residency overrides (user-owned only)
│   ├── classifier_data.md           # Editable standing policies (model-agnostic)
│   ├── knowledge/                   # Tax RSI Intel — local Markdown knowledge graph
│   │   ├── index.md                 # Auto-generated node & edge index
│   │   ├── merchants/               # Timeless vendor notes & confirmed categories
│   │   ├── policies/                # Standing user rules (e.g., mixed-retailer gate)
│   │   ├── categories/              # Schedule/Line nodes linked via [[wikilinks]]
│   │   ├── entities/                # Taxpayer / business scope notes
│   │   └── years/                   # Year-scoped tax rules (auto-guarded against stale leaks)
│   ├── settings.json                # Privacy mode, model choice (no raw API keys)
│   ├── user_rules.json              # Highest-priority user overrides across years
│   ├── merchant_cache.sqlite        # Deduplicated local verified merchant cache
│   ├── pii_vault.enc                # Optional encrypted SSN/EIN/address/bank vault
│   └── network_log.jsonl            # Audit log of every outbound byte (0 lines offline)
│
├── 2024/                            # Created only when user selects or uploads a year
│   ├── 01_inbox/                    # Drop zone for new PDFs, CSVs, OFX, XLSX, W-2s, 1099s, receipts
│   ├── 02_source_docs/              # Read-only originals sorted by type
│   │   ├── bank_statements/
│   │   ├── income_forms/
│   │   ├── prior_year/
│   │   └── receipts/
│   ├── 03_working/
│   │   ├── ledger_verified.csv      # Reconciled, classified transactions + source refs
│   │   ├── year_snapshot.json       # Parsed prior-year return / IRS transcript snapshot
│   │   └── reconciliation.json      # Exact $0.00 proof per statement
│   └── 04_audit_binder/             # Final deliverables for DIY filing or EA/CPA review
│       ├── Form_1040_PREFILLED.pdf  # Official IRS AcroForm PDFs (PII injected locally or blank)
│       ├── Books_Workbook.xlsx      # Multi-tab reconciled workbook + Source_Lineage sheet
│       └── Tax_Summary.csv          # Clean 5-column preparer-compatible export
│
└── 2025/                            # Same clean layout (default active clean-slate tax year)
```

- Original source files are strictly **read-only**.
- API keys (when using a remote BYO LLM) live in the **OS Keychain** (macOS Keychain / Windows Credential Manager / Secret Service), never in plain-text config files.

---

## 6. End-to-End User Journey (Clean-Slate 6-Step Guided Setup + Anytime Backfill)

On first desktop launch, Levi opens in **Clean-Slate Mode** (default active tax year `2025`, zero dummy rows, zero fabricated prior-year folders) directly to **Guided Setup**:

1. **Folder & Tax Year (Step 1):** Pick a local drive or synced cloud folder (native OS folder picker) and choose the active tax year to start with. Prior years are never mandatory during onboarding.
2. **Filing Status & Household Checks (Step 2):** Filing status cards (including `Qualifying Surviving Spouse`) with live IRS standard deductions, age 65+ / blindness flags, dependent-claim check, Identity Protection PIN (IP PIN), and prior credit disallowance (Form 8862).
3. **Mailing Address & Domicile Override (Step 3):** Street + separate **`Apt / Unit`** plus **Current State of Domicile vs. Prior-Year State of Residence Override** (with move date and explanation note) to eliminate rollover bugs.
4. **Dependents & Care (Step 4):** Smart-branching dependent builder (relationship, age, ID type, nights lived, income, full-time student, Form 8332 custody release) plus daycare/after-school care (Form 2441).
5. **Income, Schedule C Business & Digital Assets (Step 5):** Income sources, optional Schedule C business profile (business name, principal activity, NAICS, cash/accrual, owner, 1099-NEC contractor & home-office/mileage flags), and the mandatory Form 1040 Digital Assets Yes/No check.
6. **Deductions, Privacy & Live Form Checklist (Step 6):** HSA (Form 8889), Marketplace Form 1095-A / Form 8962 warning, student loan interest (1098-E), college tuition (1098-T / 8863), retirement contributions, estimated taxes (1040-ES), privacy mode (`air_gapped_local` / `redacted_merchant_lookup` / `aggregates_only_strategy`), and live IRS form checklist. Answers save solely to `_levi/profile.json`.
7. **Anytime Multi-Year Backfill (`Vault`):** Whenever a user locates prior-year W-2s, 1099s, K-1s, completed Form 1040/Schedules, IRS transcripts, bank statements, or `.xlsx`/`.xls`/`.csv` bookkeeping workbooks (including pre-2018 historical years), they can select files or scan an existing folder, review and edit detected year/subfolder routing, and copy read-only into `<root>/<YYYY>/02_source_docs/` (parsing transcripts into `03_working/year_snapshot.json`). Only uploaded/created years appear in the vault.
8. **Books, Interactive Forms, Tax RSI Intel & Audit Binder Export:** Reconcile statements to `$0.00 delta`, review grouped merchants and Red/Green/Cleared flags, inspect clickable source-linked Form 1040 & Schedule C lines, refine standing rules in **Tax RSI Intel**, and export the Audit Binder (`Form_1040_<YEAR>_PREFILLED.pdf`, `Books_Workbook.xlsx`, `Tax_Summary.csv`).

---

## 7. Functional Requirements

| ID        | Requirement                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | Status                                                                    |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| **FR-1**  | 6-step guided onboarding questionnaire driving dynamic IRS form list & checklist (including opt-in `sales_tax_seller` toggle and **Current State of Domicile vs. Prior-Year State of Residence Override**); saved strictly in `<user_root>/_levi/profile.json`.                                                                                                                                                                                                                                                               | **Shipped**                                                               |
| **FR-2**  | Cross-platform user-selected storage root creating the clean `_levi/` + `YYYY/` folder tree; read-only source handling; zero fabricated empty years.                                                                                                                                                                                                                                                                                                                                                                          | **Shipped**                                                               |
| **FR-3**  | Fail-closed PII firewall (`core/src/privacy.rs`) enforcing the 3 privacy modes + local `_levi/network_log.jsonl` audit logger + `_levi/merchant_cache.sqlite` + portable encrypted `_levi/pii_vault.enc` (`Argon2id` + `ChaCha20-Poly1305` + `DeviceKeyStore` trait).                                                                                                                                                                                                                                                         | **Shipped**                                                               |
| **FR-4**  | Folder-drop / drag-and-drop import (`CSV`, `OFX/QFX`, `XLSX/XLS`, `PDF`) into `<YYYY>/01_inbox/` with column auto-mapping, categorized-workbook hints (`deductible_amount`), and deduplication (`AcrossDistinctFiles` + duplicate-input-path guard).                                                                                                                                                                                                                                                                          | **Shipped**                                                               |
| **FR-5**  | Exact `Decimal` statement reconciliation gate (`core/src/reconcile.rs`) enforcing `$0.00` delta before tax calculations run.                                                                                                                                                                                                                                                                                                                                                                                                  | **Shipped**                                                               |
| **FR-6**  | **Tax RSI Intel** — real K-fold cross-validated **Super Learner** (`core/src/rsi/super_learner.rs`: Frank-Wolfe convex stacking + precision-floored `ThresholdConfig` calibration), **verifier-gated RSI loop** (`core/src/rsi/loop_engine.rs`: override mining, zero-regression shadow backtesting, mixed-retailer/P2P safety guard, atomic `_levi/knowledge/` write-back, `_levi/rsi_evals.jsonl`, and rollback), plus `petgraph` knowledge graph & modular `core/src/rules/{mod,schema,parser,loader,diff}.rs`.            | **Shipped**                                                               |
| **FR-7**  | Local binary PDF text extraction (`lopdf`), read-only inbox copier into `02_source_docs/`, safe optional local `tesseract` hook (zero shell interpolation, no bundled weights), and deterministic IRS transcript parser (`core/src/transcript.rs`, 2018–2024+).                                                                                                                                                                                                                                                               | **Shipped**                                                               |
| **FR-8**  | Prior-year diff & drift engine (`core/src/prior_year_diff.rs`) flagging address/`apt_unit` rollovers, **domicile vs. prior-year residence overrides/changes** (even without a mailing address), routing/account changes, carryforwards, dropped forms, and category spending drift.                                                                                                                                                                                                                                           | **Shipped**                                                               |
| **FR-9**  | Multi-form deterministic calculation packs (`petgraph` + `zen-expression`) across `1040`, `1065`, `1120`, `1120-S`, `1041`, and `990` + Carryforward Ledger + XFDF & **real `lopdf` AcroForm PDF filling** (`fill_irs_pdf_form`, using user-supplied local blank IRS PDF templates) + multi-tab `Books_Workbook.xlsx` (including `Source Page` & **`Source_Lineage`** sheet) & `Tax_Summary.csv`.                                                                                                                             | **Shipped (starter FormPacks; full IRS line-by-line field maps ongoing)** |
| **FR-10** | 4-layer anti-hallucination pipeline (`core/src/decision/`, `run_verification_pipeline`, peer-review critic demotion, `evals/citation_trap_eval.jsonl`), feature-gated `live-ai` HTTP providers (loopback Ollama, BYO Gemini/OpenAI-compatible) + OS Keychain (`keyring`), and `scripts/pin_tax_sources.py` SHA-256 lock helper.                                                                                                                                                                                               | **Shipped**                                                               |
| **FR-11** | **Interactive Tax Forms view** (`Form 1040` / `Schedule C` color-coding source vs. calculated lines, clickable source proof card, `Σ` formula breakdown with cross-form jumps & `"Adds up"` verification), live clean-slate sheets (`liveTaxForms.ts` + `liveScheduleC.ts`) populated strictly from ingested statements in desktop mode, clickable `BooksTable` source proof panel, + `Draft → Reviewed → Approved` sign-off audit log (`audit_log.jsonl`) wired to SHA-256 input digest invalidation.                        | **Shipped**                                                               |
| **FR-12** | Free local calculators suite (income tax/refund, paycheck/FICA, `W-4`, `1099` SE + quarterly `1040-ES`, IRC §7503 federal deadline tracker).                                                                                                                                                                                                                                                                                                                                                                                  | **Shipped**                                                               |
| **FR-13** | Opt-in small-business Sales Tax module (hidden unless `sales_tax_seller` is enabled): 50-state economic nexus tracker, marketplace vs. direct splitter, offline rate/taxability packs, free DOR portal links.                                                                                                                                                                                                                                                                                                                 | **Shipped**                                                               |
| **FR-14** | **Anytime Multi-Year Historical Backfill & `.xlsx`/`.xls` Bookkeeping Ingest** (`core/src/backfill.rs`, `core/src/xlsx_ingest.rs`): detects year & document category across prior-year W-2s, 1099s, K-1s, 1040s, transcripts, bank statements, and Excel workbooks (including pre-2018 years), allows user overrides before commit, deduplicates by SHA-256, and never creates empty year folders.                                                                                                                            | **Shipped**                                                               |
| **FR-15** | **Eval-Driven Development (EDD) E2E Suite & Automated Cross-Platform Releases**: 7-scenario Playwright suite (`app/e2e/`) with Node-side stateful mock desktop IPC + loopback Mock LLM server (with PII leak audit & citation hallucination trap) + CI Eval Scorecard; automated 4-platform Tauri releases gated on all Rust, Tauri, TypeScript, and E2E checks.                                                                                                                                                              | **Shipped**                                                               |
| **FR-16** | **Interactive Cited Tax Research Q&A** (`core/src/research.rs`, `TaxResearchPanel.tsx`): year-scoped federal research grounded in `rules/common/irc_provisions.json` + annual rule packs with exact `Decimal` worked estimates (`IRC §199A` QBI, split mileage, `§274` meals, `§280A` home office, `§1401`/`§164(f)` SE tax), fail-closed primary-authority citation verification, automatic PII prompt redaction, `0` outbound bytes in local mode, and optional Markdown memo persistence into `_levi/knowledge/research/`. | **Shipped**                                                               |

---

## 8. Tax RSI Intel — Recursive Self-Improvement & Super-Learning Across Years

Levi never fine-tunes remote models on user data and never traps learned behavior inside one provider's cloud. Instead, **Tax RSI Intel** (`_levi/knowledge/` + `_levi/classifier_data.md`) runs a closed-loop, user-owned **Recursive Self-Improvement (RSI)** waterfall:

1. **Tier 0 — Local Knowledge Graph & User Overrides (`_levi/knowledge/merchants/*.md` & `_levi/user_rules.json`)** — Highest priority. Every time a user confirms or corrects a merchant, category, or standing policy, Levi writes it back as a plain-text Markdown node connected with `[[wikilinks]]`. Repeat vendors resolve instantly at `$0` token cost across future imports, tax years, and AI model swaps.
2. **Prior-Year Verified Books & Return (`prior_year_diff.rs`)** — Compares baseline spending patterns, rollover addresses, residency overrides, and audit posture to flag year-over-year drift automatically.
3. **MCC Code + Offline Public Merchant Pack** — Deterministic, zero-token mappings for standard business categories and MCC codes.
4. **1-Hop Privacy-Scrubbed Graph Retrieval + BYO AI (`privacy.rs` firewall)** — Runs _only_ on unseen, deduplicated merchants. Injects only privacy-scrubbed 1-hop knowledge-graph neighbors (never the whole vault) into whichever model the user selects (local Ollama, Gemini, Claude, or OpenAI) and automatically blocks stale year-specific rules from leaking into a different tax year.
5. **Human Review Queue (`Needs Receipt`)** — Mixed retailers, P2P transfers, cash/ATM, splits, and unreadable scanned PDFs are never guessed silently; once resolved by the user, the decision feeds back into Step 1 to compound future accuracy.

**Key architectural separation:**

- **Vendor Identity** (`"What is this business?"`) → stored timelessly (`timeless: true`).
- **Tax Treatment** (`"How is it taxed in YYYY?"`) → re-evaluated every year against `rules/YYYY.json` and `_levi/profile.json`.

---

## 9. Non-Functional Requirements & Engineering Guardrails

- **Privacy & Security:** Zero telemetry, zero hardcoded vendor keys, fail-closed allowlist firewall, optional encrypted `pii_vault.enc`, OS keychain integration for BYO API keys, zero-PII public web build guard (`VITE_PUBLIC_DEMO=true` strips `localSnapshot.json`).
- **Accuracy:** Exact `rust_decimal::Decimal` arithmetic throughout; unit-tested annual IRS rule packs (`2018–2026+`) with public IRS citations (`Rev. Proc.`, `Notice`, Form Instructions) and SHA-256 lockfiles.
- **UI & Accessibility:** WCAG 2.1 Level AA target; light-first paper theme (`#ffffff` / `#f7f7f6`) + neutral dark mode + System toggle, flat monochrome geometric Ledger-L brand mark (`LeviMark.tsx`), streamlined 6-item sidebar (`Overview`, `Vault`, `Books`, `Forms`, `Review`, `Export`), horizontal hairline summary strip, and responsive mobile navigation with `0px` horizontal overflow (verified by Playwright).
- **Enforced Code Quality Guardrails (CI-Blocking):**
  - **TypeScript (`src/` + `e2e/`):** Strict `tsc --noEmit` (`tsconfig.json` + `tsconfig.e2e.json`), ESLint `complexity <= 12`, `max-lines <= 200` (excluding blank lines & comments), `max-depth <= 3`, `no-nested-ternary`, `no-explicit-any`, zero `as unknown as` / `@ts-ignore` hacks, Prettier formatting, and SCSS partials ≤ 200 lines with color tokens centralized in `_tokens.scss`.
  - **Rust (`core/` + `src-tauri/`):** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (pedantic + missing docs + `#![forbid(unsafe_code)]`), locked unit/integration tests + `live-ai` loopback tests.
  - **Eval-Driven E2E (`app/e2e/`):** 5 end-to-end Playwright scenarios covering clean-slate freelancer onboarding, MFJ + dependents + TX/CA domicile override, anytime multi-year backfill including 2012, Mock LLM citation-trap & PII-leak audit, and `$0.01` reconciliation lock + desktop/mobile responsive checks.
- **Packaging & Releases:** Native desktop installers via **Tauri v2** (`src-tauri/`) + **Rust core** (`core/`) + **React 19 / strict TypeScript** (`app/`), built and published automatically on `main` via GitHub Actions (`.github/workflows/release.yml`) for macOS (Apple Silicon & Intel), Windows, and Linux with `SHA256SUMS.txt`, gated on all frontend, E2E, Rust, and Tauri checks.

---

## 10. Success Metrics (KPIs)

- **Reconciliation Integrity:** `100%` of unlocked statements pass `$0.00` balance delta.
- **Privacy Guarantee:** `0` unintended outbound bytes in `air_gapped_local` mode and `0` PII leaks across outbound payloads (verified by Rust privacy tests, Playwright Mock LLM evals, and local `network_log.jsonl`).
- **Tax RSI Intel Compounding:** `>60%` AI lookup reduction via deduplication + local Tier-0 `_levi/knowledge/` resolution by Year 2; `>90%` first-pass Schedule C classification accuracy.
- **Activation:** `>40%` of new users complete Guided Setup + import & reconcile their first statement in session 1.

---

## 11. Out of Scope & Explicit Non-Goals

- **Direct IRS MeF e-file transmission** & **state sales-tax AutoFile remittance** (require regulated EFIN / transmitter compliance — Levi exports audit-ready PDFs and box-by-box worksheets for free official filing portals or optional paid CPA/EA review).
- **99.999% real-time checkout sales-tax webhook API** (hosted server infrastructure; Levi handles nexus monitoring, reconciliation, and worksheets locally).
- **Bundled multi-GB OCR/ML model weights** inside the desktop binary (folder-drop intake + optional runtime `tesseract` + BYO-AI keeps downloads tiny).
- **Hosted cloud accounts, telemetry, or proprietary vendor lock-in.**

---

## 12. Resolved Architecture Decisions

1. **Desktop stack:** **Rust (`core/`) + Tauri v2 (`src-tauri/`) + React 19 / strict TypeScript (`app/`)** (shipped).
2. **Multi-form scope:** Support `1040`, `1065`, `1120`, `1120-S`, `1041`, and a `990` stub via `petgraph` + `zen-expression` (no hand-rolled DAG).
3. **Sales tax:** Opt-in module gated strictly behind `sales_tax_seller` onboarding toggle so W-2 filers see zero clutter.
4. **Offline PDF / OCR UX:** Users drop files straight into `<YYYY>/01_inbox/` or **Vault** backfill; digital PDFs parse locally, scanned pages use `tesseract` if installed or flag cleanly for manual entry / user-opted BYO-AI.
5. **License:** **MIT** (free, open-source).

---

## 13. Non-Advisory Disclaimer

Levi is **open-source bookkeeping, reconciliation, and tax-worksheet software** built solely from public IRS publications, instructions, and official forms. It does **not** constitute licensed CPA, EA, or legal tax advice. Users should verify calculations against official [IRS.gov](https://www.irs.gov/) publications and consult a qualified tax professional for complex filings or IRS representation.

---

## 14. Non-Pro Credits Expansion & Coming-Soon Levi Pro Plan

- **Shipped (Non-Pro Self-Filer):**
  - `FilingStatus::QualifyingSurvivingSpouse` (`IRC §2(a)`), TY 2025/2026 `rules/*.json` credit & dependent sections (`status: "draft"`), and exact-`Decimal` evaluators in `core/src/credits.rs`: CTC/ACTC/ODC (ceiling `$1,000` phase-out rounding, 3-way ACTC `min()`), EITC (unrounded SE-tax halving, `$11,950`/`$12,200` investment cliff, `$50` band, TY 2026 **`Schedule 3-A`**), Form 8863 AOTC/LLC (school EIN, AOTC-only felony drug rule, TY 2026 work-valid SSN), Qualifying Child/Relative (`Form 2120`, `Form 8332`, joint-return refund-only exception), HOH Pub. 501 Worksheet 1 exclusions, leap-year-aware tie-breakers, and inclusive **`>= $400`** SE threshold (`IRC §1402(b)(2)`).
  - Filing-season dates in `core/src/calculators.rs` and `app/src/lib/deadlines.ts`: `Feb 1` W-2/1099-NEC furnished deadline (`IRC §7503` shifted) and `Feb 15` PATH Act refund hold (`IRC §6402(m)`, unshifted).
  - Public responsive Landing Page (`https://levi-tax.cloud.run`) with **See demo** entry, zero-PII `VITE_PUBLIC_DEMO=true` build guard, and automated native desktop downloads (`https://github.com/jayceazua/levi/releases/latest`).
- **Coming Soon (Multi-Client Tax Professionals):** See [docs/LEVI_PRO_PLAN.md](LEVI_PRO_PLAN.md) (`preparer_pro` opt-in mode, multi-client local vault, 4-box Form 8867 case sheet, calendar-year `IRC §6695(g)` tracker, `Form 8948` + `Rev. Proc. 2011-25`, and FTC Safeguards WISP checklists).
