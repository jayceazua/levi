# Tax-Year Rule Packs

Levi stores Federal tax law and annual IRS/SSA parameters locally using **single-hop inheritance** — zero network scraping and zero runtime GitHub dependency (**GitHub is used strictly for CI/CD**).

## Layout

- **`rules/common/federal_baseline.json`** — Durable statutory constants that rarely change (`self_employment` rates, `payroll_fica` rates & Additional Medicare Tax thresholds, `ordinary_bracket_rates_percent`, and `schedule_c_lines`).
- **`rules/common/irc_provisions.json`** — Compact catalog of core federal IRC sections with `effective_window` dates (shared across verification checks and the knowledge graph).
- **`rules/common/sources.lock.json`** — Local SHA-256 manifest for durable statutory source documents.
- **`rules/YYYY.json`** — Annual pack extending `"common/federal_baseline"` with **only what changes** for that tax year (`standard_deduction`, `social_security_wage_base`, `standard_mileage_rate_business`, optional `mileage_rate_periods`, `ordinary_bracket_thresholds`, and optional `provision_overrides`).
- **`rules/YYYY.sources.lock.json`** — Local SHA-256 manifest for that year's IRS/SSA drops (`Rev. Proc.`, `Notice`, `Announcement`, SSA wage base), plus optional `extends_lock` and `resolved_pack_sha256`.

## Checksums & Verification

- **External source `sha256`:** Remains `null` until you archive the official IRS/SSA document locally under your sources folder. Never fabricate digests.
- **Canonical `resolved_sha256`:** Computed deterministically from sorted-key JSON after merging `common/federal_baseline.json` + `YYYY.json`. Changing _either_ file immediately changes the resolved checksum.
- **Check a year locally:** `levi_cli check-rules --rules-dir rules --year 2026` (add `--for-filing` to enforce `"status": "final"` and pinned hashes).
- **See what changed year over year:** `levi_cli diff-rules --rules-dir rules --from 2025 --to 2026`

## Conventions

- All monetary values and rates are stored as **decimal strings** (parsed into `Decimal` at runtime — never floats).
- Cite the exact public IRS/SSA source (`Rev. Proc.`, `Notice`, `Announcement`, `IRB`, `Pub.`) for every value.
- Only **single-hop** `"extends"` is permitted (nested chains and path traversal are rejected by `levi_core::rules::resolve_rule_pack_json`).
- Use optional `mileage_rate_periods` whenever the IRS changes rates mid-year (e.g., 2022 and 2026).
- Adding a new tax year (such as `2027.json` from `Rev. Proc. 2026-35`) requires only a new JSON pack + lockfile — **no Rust recompilation**.
- Keep state-specific rules out of core Federal packs.
