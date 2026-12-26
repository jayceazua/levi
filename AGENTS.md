# Levi Repository Engineering Rules (Always On)

These rules apply unconditionally to **every** change in this repository across Rust (`core/`, `src-tauri/`), TypeScript/React (`app/`), Python (`evals/`), and Bazel configs.

> **Rule of thumb — Self-Documenting Code:** Any human engineer should be able to open any file and understand what it does on the first read without deciphering magic numbers, anonymous tuple indices (`.0`/`.1`/`.2`), cryptic abbreviations, or sprawling monolithic components.

## 1. Naming & Readability

- **No single-character variable names** (no `i`, `j`, `k`, `x`, `y`, `m`, `n`, `e`, `v`, `p`, `c`, `r`, `t`, `d`, `s`, `a`, `b`, etc.).
- **No magic numbers or anonymous tuple fields.** Extract domain thresholds, rates, tax-year cutoffs, and layout dimensions into named constants (e.g., `EMPLOYEE_SOCIAL_SECURITY_RATE`, `NEXUS_APPROACHING_PERCENT`, `FIRST_DRAFT_RULE_YEAR`, `ROW_VERTICAL_SPACING`). Use named structs instead of multi-field tuples accessed via `.0`/`.1`/`.2`/`.3`.
- **No cryptic domain abbreviations** in local variables, parameters, or internal helpers:
  - Write `selfEmployment` / `self_employment`, **not** `se`.
  - Write `socialSecurityTax` / `social_security_tax`, **not** `ss` or `ss_tax`.
  - Write `medicareTax` / `medicare_tax`, **not** `med` or `med_tax`.
  - Write `federalWithholding` / `federal_withholding`, **not** `fed`.
  - Write `additionalMedicareTax` / `additional_medicare_tax`, **not** `addl`.
  - Write `standardDeduction` / `standard_deduction`, **not** `std_ded`.
  - Write `response` / `result`, **not** `res`.
  - Write `option` / `filterOption` / `tierOption`, **not** `opt`.
  - Write `previous` / `previousState`, **not** `prev`.
  - Write `transactions` / `transaction`, **not** `txns` / `txn`.
  - Write `directory` / `executablePath` / `tempPath` / `character`, **not** `dir` / `exe` / `tmp` / `ch`.
  - Write `thresholdConfig` / `yearToDateGross` / `estimatedIncomeTax`, **not** `cfg` / `ytd` / `estIncTax`.
- Keep serialized JSON wire keys and documented public API fields backward-compatible unless changing the contract intentionally.

## 2. React / TypeScript Modularity & Anti-Spaghetti Rules

- **Keep components small and single-responsibility** (target ≤ 120–140 lines per `.tsx` component). Split tables, drawers, filter bars, and calculator mode panels into focused child components.
- **No copy-pasted async `useEffect` + `cancelled` blocks.** Always use shared hooks (such as [`useTauriQuery`](app/src/hooks/useTauriQuery.ts)) for async Tauri IPC queries with fallback values.
- **No deeply nested inline event handlers in JSX.** Extract named handlers (`handleToggleEdit`, `handleSaveChanges`, `handleTierSelect`) with early returns and flat control flow. Never nest `if`/`else` inside `.then()` inside a ternary inside a JSX prop.
- **No pure data/fixture dumps or response mappers inside components.** Put demo snapshots in `app/src/data/` and pure transformation helpers in `app/src/lib/`.
- Strict TypeScript only: zero `any`, zero `as` casts, zero non-null `!` assertions, satisfy `exactOptionalPropertyTypes: true` and `@typescript-eslint/no-unnecessary-condition`.

## 3. Rust Cleanliness & Zero-Hallucination Rules

- `unsafe_code = "forbid"`, `clippy::pedantic`, zero `unwrap()`, explicit typed errors (`LeviError`).
- Exact `rust_decimal::Decimal` math for all money/tax calculations — never binary floats for accounting logic.
- Reuse existing crates (`chrono`, `petgraph`, `sha2`, `serde`, `rust_decimal`) and shared helpers in `core/src/validation.rs`.
- Never fabricate tax brackets, dates, citations, or SHA-256 hashes. Keep `sha256: null` in `rules/*.sources.lock.json` until computed from archived official IRS/SSA files.
- Keep unit/integration tests in `core/tests/` and `src-tauri/tests/`, separate from production source files.

## 4. Verification Gate Before Every Push

The version-controlled `.githooks/pre-push` hook (installed via `bash scripts/install-hooks.sh` or `pnpm --dir app install`) automatically enforces these checks on every `git push`:

1. `pnpm --dir app check` (`scripts/check-repo-rules.sh` + `tsc` + ESLint + `markdownlint-cli2` + Prettier on code & Markdown + Vite build).
2. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` on `core/` and `src-tauri/`.
3. `ruff check`, `ruff format --check`, `python3 evals/privacy_eval.py`, and `bazel test //...` when core/eval/build files change.
4. Re-check touched files for single-character variables, cryptic abbreviations, duplicated `useEffect` hooks, and oversized components.

## 5. Tax-Rule Accuracy & Dual-Audience Scope

- **Never conflate tax year with filing calendar year.** Key return-level thresholds (standard deductions, credits, dependent caps, EITC investment cliff) by `tax_year`, and key preparer penalties (e.g., `IRC §6695(g)`) by **filing calendar year** — never trust a prior season's `Rev. Proc.` figure or a secondary PDF without checking `irs.gov`.
- **Verify before declaring any tax rule outdated or complete.** Cross-check official `irs.gov` form instructions and publications (e.g., Form 8863 felony drug conviction still bars AOTC while allowing LLC; Form 8948 does not replace a signed `Rev. Proc. 2011-25` taxpayer paper-choice statement).
- **Keep intermediate `Decimal` precision unrounded.** Never round intermediate tax bases (e.g., SE tax before halving for EITC earned income) prior to final line rounding.
- **Check new-year statutory forms, TIN gates, and boundary operators.** Verify mandatory new schedules (TY 2026 `Schedule 3-A`), TIN restrictions (work-valid SSN vs. ITIN for CTC/AOTC/LLC), distinct statutory tests (HOH home cost vs. dependency support; QC `<= 50%` self-support vs. QR `> 50%` taxpayer support), and inclusive boundaries (`>= $400` SE tax).
- **Gate specialist modules behind opt-in toggles.** Features for niche filers (`sales_tax_seller`) or paid preparers (`preparer_pro`) must stay hidden from default Self-Filer navigation, and out-of-scope regulated transmission (MeF/EFIN) must never be added without explicit PRD revision.
- **Audit scope honesty.** When fact-checking PDFs or external guides, explicitly state which pages were text-extracted, which raster pages were visually inspected, and which items could not be verified against an official `irs.gov` / `ftc.gov` / statutory source.

## 6. SCSS & Plain-English UI Rules

- **Keep SCSS partials small and single-responsibility** (target ≤ 200 lines per partial; split growing sections into focused files imported via [`app/src/styles/main.scss`](app/src/styles/main.scss)).
- **Raw color literals live only in [`_tokens.scss`](app/src/styles/_tokens.scss).** All other partials must reference CSS custom properties (`var(--surface)`, `var(--border)`, `var(--accent-gold)`, `var(--on-danger)`).
- **Reuse shared mixins from [`_mixins.scss`](app/src/styles/_mixins.scss)** — use `@include respond-below("<name>")` instead of hardcoded pixel media queries, `@include text-control(...)` for inputs/selects, and `@include tone-pill(...)` for semantic badges.
- **Standard font weights and shallow nesting only.** Use `var(--weight-regular)` / `--weight-medium` / `--weight-semibold` / `--weight-bold` (no non-standard `450`/`550`/`750`), and keep selector nesting **≤ 3 levels deep**.
- **Keep user-facing copy free of engineering jargon and `snake_case`.** Never expose internal stack names (`Rust`, `Tauri`, `IPC`, `DAG`, `petgraph`, `SHA-256`, `XFDF`, `FR-8`) or raw identifiers (`apt_unit`, `profile.json`, `0 B sent`) in visible UI text. Use shared display helpers like [`humanizeIdentifier`](app/src/lib/formatLabels.ts) when formatting wire enums.

## 7. Zero-PII Cloud Run Public Preview Deployments

- **Never deploy ad-hoc from scratch folders or copy `app/dist/` manually.** Always run `bash scripts/deploy-cloud-run.sh` from a clean `main` branch synced with `origin/main`.
- **Single source of truth for static serving:** [`deploy/cloud-run/main.go`](deploy/cloud-run/main.go) serves strictly from `public/` with `Cache-Control: no-store` on `index.html` and immutable caching on hashed `/assets/*`.
- **Mandatory post-deploy live hash verification:** [`scripts/deploy-cloud-run.sh`](scripts/deploy-cloud-run.sh) builds `VITE_PUBLIC_DEMO=true`, audits zero PII and zero `github.com` links, stages into `public/`, deploys to Cloud Run Starter Tier, and fails loudly unless the live `https://levi-tax.cloud.run/` HTML serves the exact newly built JS and CSS asset hashes.
