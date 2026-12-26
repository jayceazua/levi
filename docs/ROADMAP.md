# Levi (`levi_taxman`) Master Roadmap

Levi is free, MIT-licensed, zero-server U.S. Federal tax bookkeeping, reconciliation, and audit-binder software. All user data stays strictly inside `<user_root>/_levi/` and `<user_root>/<YYYY>/` (local drive, Dropbox, Google Drive, iCloud, or OneDrive).

## Shipped on `main` (through PR #17 + Gap-Closure Branch)

- **Exact-decimal Rust core (`core/`):** Single source of truth (no Python runtime engine). CSV/OFX/QFX ingest with categorized-column hints & duplicate-path protection, `$0.00` reconciliation gate, `petgraph` + `zen-expression` cross-form DAG, `accounting-core` double-entry ledger & Schedule L.
- **Common tax baseline & rule packs (`rules/`):** `rules/common/federal_baseline.json`, `irc_provisions.json`, single-hop `extends` / `extends_lock`, verified 2018–2026 packs, canonical sorted-key `resolved_sha256`, `levi_cli diff-rules`, and `scripts/pin_tax_sources.py` (user-invoked local SHA-256 pinning).
- **Anti-hallucination verification (`core/src/decision/`):** 4-layer `ChainOfEvidence` verification, `run_verification_pipeline` Layer 1–3 orchestrator, peer-review critic demotion, privacy firewall (`core/src/privacy.rs`), and feature-gated `live-ai` HTTP backend (loopback Ollama, BYO Gemini / OpenAI-compatible).
- **Local storage artifacts (`_levi/` & `04_audit_binder/`):**
  - `_levi/classifier_data.md` & `_levi/knowledge/` Markdown knowledge graph (`petgraph`).
  - `_levi/carryforwards.json`, `_levi/network_log.jsonl`, `_levi/merchant_cache.sqlite` (`rusqlite` bundled), and portable passphrase-encrypted `_levi/pii_vault.enc` (`Argon2id` + `ChaCha20-Poly1305` with pluggable `DeviceKeyStore` trait for future iOS Secure Enclave / Face ID and Android Keystore / StrongBox).
  - Binary PDF text extraction (`lopdf`), safe optional local `tesseract` hook, read-only inbox scanner, IRS Return/Account Transcript parser (2018–2024+), `Books_Workbook.xlsx` (`rust_xlsxwriter`), `Tax_Summary.csv`, and XFDF pre-fill export.
- **Desktop & Responsive UI (`src-tauri/` + `app/`):** 36 Tauri IPC commands (including OS Keychain `keyring` storage and `fill_irs_pdf_form` local `lopdf` AcroForm filler), CSP `connect-src 'none'`, modular SCSS Obsidian Charcoal & Champagne Gold design system, mobile 5-tab nav + full **More** drawer, and cross-platform release workflow (`.github/workflows/release.yml`).
- **Interactive Tax Forms, Domicile Override & Source Lineage (PR #22):**
  - Current State of Domicile vs. Prior-Year State of Residence Override across `UserProfile`, `prior_year_diff.rs` (works even without a mailing address), `About You`, `Prior-Year Check`, `Check & Export`, and `Tax Forms`.
  - Interactive `Form 1040` / `Schedule C` sheet color-coding source vs. calculated figures, click-to-source proof card, `Σ` formula breakdown with cross-form jumps, clickable `BooksTable` source proof panel, and fixed `formCalculator.ts` ↔ `rules/forms/*.json` key alignment.
  - Real `lopdf` AcroForm PDF filler (`core/src/pdf_fill.rs`) writing `Form_1040_<YEAR>_PREFILLED.pdf` from user-supplied local blank IRS templates (`/NeedAppearances true`), plus `Source Page` column and `Source_Lineage` worksheet in `Books_Workbook.xlsx`.
- **Clean-Slate Desktop, 6-Step Guided Setup, Anytime Multi-Year Backfill & Auto Releases (PR #23):**
  - Clean-slate desktop startup (`!isSamplePreviewMode()`): defaults to Tax Year `2025`, zero dummy rows/merchants/forms, opens straight to Step 1 of Guided Setup until a vault folder is set, and lists only years uploaded/created by the user.
  - 6-step Guided Setup wizard (`app/src/components/onboarding/`) with native OS folder picker (`tauri-plugin-dialog`), extended `UserProfile` & `BusinessProfile` fields, Form 1040 Digital Assets question, and HSA/1095-A/1098-E/2441 form checklist.
  - Anytime Multi-Year Backfill engine (`core/src/backfill.rs`, `BackfillDropPanel.tsx`) + pure-Rust `.xlsx`/`.xls` bookkeeping workbook reader (`core/src/xlsx_ingest.rs` via `calamine`), classifying W-2s, 1099s, K-1s, completed Form 1040s, IRS transcripts, bank PDFs, and spreadsheets with user confirmation and read-only SHA-256 deduplicated copy.
  - Cross-platform Tauri icons (`icon.icns`, `icon.ico`, `32x32`/`128x128`), Landing Page `#download` section, and automatic `main`-branch GitHub Releases publishing macOS (Apple Silicon + Intel), Windows (`.msi`/`.exe`), Linux (`.AppImage`/`.deb`), and `SHA256SUMS.txt`.

## Remaining Future Milestones

- **Pin official IRS/SSA SHA-256 locks:** User runs `scripts/pin_tax_sources.py --download` to flip `filing_gate_passed: true` once verified against official publications.
- **Full line-by-line IRS FormPacks & AcroForm field maps:** Expand `1040`/`1041`/`1065`/`1120`/`1120-S`/`990` starter DAGs to full worksheet schedules and live-bind every Form 1040 / Schedule C AcroForm field ID to real ingested data.
- **Levi Pro (Coming Soon — Multi-Client Tax Professionals):** See [docs/LEVI_PRO_PLAN.md](LEVI_PRO_PLAN.md) for the planned opt-in `preparer_pro` mode, 4-box Form 8867 notes, calendar-year `§6695(g)` scoping, FTC Safeguards WISP checklists, and Drake/Lacerte/UltraTax/ProSeries/ProConnect export adapters.
- **Prior-Year PDF Switcher & Notice/Depreciation Kits:** Add Credit Karma-style prior-year PDF carryover intake, fixed-asset/depreciation tracking, and IRS notice response checklists.
- **Mobile Tauri v2 packaging:** Add `tauri-plugin-biometric` / iOS Files picker / Android SAF implementations of `DeviceKeyStore` for Face ID & Android Keystore unlock.
- **2025 real-data E2E pass:** Repeat Dropbox E2E once 2025 statements are populated.

## Explicit Non-Goals

- **Direct IRS MeF e-file & state sales-tax AutoFile remittance:** Require regulated EFIN / transmitter compliance.
- **Hosted cloud accounts, telemetry, or Dropbox OAuth servers:** Users keep 100% custody of their synced folders.
- **Bundled multi-GB OCR/ML model weights:** Digital PDFs parse offline in Rust; scanned pages use local `tesseract` if installed or route cleanly to manual review / optional BYO AI.
