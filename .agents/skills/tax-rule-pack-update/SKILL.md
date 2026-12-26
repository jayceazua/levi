---
name: tax-rule-pack-update
description: >-
  Verifies and updates annual IRS rule packs (rules/<YYYY>.json, schema.json,
  irc_provisions.json, sources.lock.json) or fact-checks external tax guides and
  PDFs against official irs.gov, ftc.gov, and statutory sources. Use when adding
  a new tax year, updating credits/penalties, or auditing a tax explainer PDF.
---

# Tax-Rule Pack Update & Source Fact-Check

## When to Use
- Adding or updating `rules/<YYYY>.json`, `rules/schema.json`, or `rules/common/irc_provisions.json`.
- Fact-checking an external tax guide, PDF explainer, or preparer study aid.

## Steps

1. **Separate Year Scopes First**
   - List each figure under either **tax year** (e.g., TY 2026 CTC, EITC `$12,200` cliff vs. TY 2025 `$11,950`, standard deduction, Qualifying Relative `$5,300` vs. `$5,200`) or **filing calendar year** (e.g., `§6695(g)` penalties on returns filed in 2026 vs. 2027).
   - Never assume a prior year's figure carries forward unchanged; watch for cross-document contradictions citing an older `Rev. Proc.` (e.g., `Rev. Proc. 2024-40` `$635` mislabeled as 2026 filings).

2. **Verify Against Primary Authorities Before Calling Errors**
   - Search `site:irs.gov`, `site:ftc.gov`, or enacted Public Laws (`Rev. Proc.`, `Pub 501`, `Pub 596`, `Pub 970`, `Pub 1345`, `Form 8862`/`8863`/`8867`/`8948` instructions, `16 CFR §314.4`).
   - Check *What's New* sections explicitly for newly required schedules (e.g., TY 2026 `Schedule 3-A`) and TIN/SSN eligibility changes.
   - Verify suspected "outdated" rules against current IRS instructions before flagging them as errors (e.g., felony drug conviction still disqualifies AOTC, not LLC), and check whether a form requires an accompanying signed statement (e.g., `Form 8948` + `Rev. Proc. 2011-25`).
   - Distinguish look-alike tests (HOH Worksheet 1 vs. dependency support; QC `<= 50%` self-support vs. QR `> 50%` taxpayer support) and inclusive boundaries (`>= $400` SE tax threshold).

3. **Handle Image-Heavy PDFs Honestly**
   - Run `pdftotext` per page and record which pages have selectable text vs. zero text (flat raster images).
   - Spot-check critical numeric/table/penalty/calendar pages with `pdftoppm` + image inspection to catch wrong `Rev. Proc.` citations, AI-generated typos, duplicated cards, or wrong-year calendar grids.
   - State exact audit coverage (text pages + inspected raster pages) in the final verdict.

4. **Update Rule Packs Without Fabricating Locks**
   - Update `rules/schema.json` with optional/backward-compatible keys so historical packs (`2018–2024`) remain valid.
   - Preserve unrounded `Decimal` precision through intermediate steps (e.g., `net_se_tax / 2` before rounding for EITC earned income).
   - Keep `status: "draft"` and `sha256: null` in `rules/<YYYY>.sources.lock.json` until official source files are downloaded and pinned via `scripts/pin_tax_sources.py`.
   - Record every statutory delta in `rules/common/irc_provisions.json` with concise, plain-English summaries.

5. **Verify Changes**
   - Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` on `core/` (and `src-tauri/` if touched).
   - Run `pnpm --dir app check`, `python3 evals/privacy_eval.py`, and `bazel test //...`.
