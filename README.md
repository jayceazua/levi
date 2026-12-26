# Levi (`levi_taxman`)

> Open-source, local-first U.S. Federal tax bookkeeping, reconciliation, and Schedule C engine — powered by **Tax RSI Intel** (a local **K-fold Super Learner** + verifier-gated recursive self-improvement knowledge graph), exact `Decimal` math, and a fail-closed PII privacy firewall.

_Named after Levi (Matthew) — the tax collector who left the old system behind for something honest._

- **Live Web Preview (Zero-PII Sample Mode):** <https://levi-tax.cloud.run>
- **Desktop Installers (macOS Apple Silicon & Intel, Windows, Linux + `SHA256SUMS.txt`):** <https://github.com/jayceazua/levi/releases/latest>

---

## Why Levi Exists

Most tax tools force a bad trade-off:

- **Paid preparers** hide their math, rush through messy folders, and introduce costly rollover mistakes.
- **Commercial AI tax apps** lock your sensitive financial records in their cloud, tie your tax memory to a single vendor's hosted model, and charge recurring markups.

**Levi flips that model:**

1. **Free & open-source core** — inspect every line of code and trace every dollar on Form 1040 / Schedule C directly to its source document page or formula breakdown.
2. **Clean-slate local-first storage** — bank PDFs, CSVs, OFX, Excel workbooks, SSNs, EINs, and account numbers stay in a folder you control (local drive or your own Dropbox / Google Drive / iCloud / OneDrive). Zero Levi servers, zero accounts, zero telemetry.
3. **Tax RSI Intel (Super Learner + Verifier-Gated RSI)** — runs a deterministic **K-fold cross-validated Super Learner** (Frank-Wolfe convex stacking minimizing out-of-fold Brier score + precision-floored threshold calibration) across your Tier-0 knowledge graph, MCC priors, and local or BYO models. Repeated overrides promote into plain-text Markdown notes (`_levi/knowledge/`) only after passing a **zero-regression shadow backtest** and mixed-retailer/P2P safety guard, with one-click atomic rollback.
4. **BYO AI (or no AI at all)** — run local models (Llama / DeepSeek via Ollama) for `$0`, or bring your own API key (Gemini, Claude, OpenAI) stored in your OS Keychain. Swap models anytime without losing what Levi learned.
5. **Hard `$0.00` reconciliation & privacy firewall** — tax math stays locked until statements reconcile to the penny (`core/src/reconcile.rs`), and outbound AI payloads pass through an auditable Rust allowlist (`core/src/privacy.rs`) that strips all personal identifiers.
6. **Anytime multi-year backfill & domicile override** — start clean on the current year, add historical tax years (including pre-2018 returns, W-2s, 1099s, transcripts, and Excel books) whenever you find them, and track **Current State of Domicile** separately from **Prior-Year State of Residence**.

---

## Three Explicit Privacy Modes

| Mode                       | What Leaves Your Machine                        | Best For                                                             |
| -------------------------- | ----------------------------------------------- | -------------------------------------------------------------------- |
| `air_gapped_local`         | **Nothing (0 bytes)**                           | Deterministic rules + local models (Ollama / llama.cpp)              |
| `redacted_merchant_lookup` | Deduplicated `{merchant_string, mcc_code}` only | Verifying messy bank merchant names without exposing PII or balances |
| `aggregates_only_strategy` | Category totals only (e.g., `Meals: $6,000`)    | Year-round tax planning and Q&A                                      |

SSNs, EINs, routing/account numbers, full legal names, street addresses, and raw bank statements are **never** sent to any remote AI provider.

---

## Architecture

```text
levi_taxman/
├── core/                # Rust core library (`levi_core`) + `levi_cli` binary
│   └── src/             # audit_trail, backfill, calculators, carryforward, credits,
│                        # decision, error, form_graph, ingest, knowledge_graph,
│                        # ledger, memory, merchant_cache, models, network_log,
│                        # pdf_intake, pii_vault, prior_year_diff, privacy, profile,
│                        # reconcile, research, rsi/{mod,super_learner,loop_engine},
│                        # rules/{mod,schema,parser,loader,diff}, sales_tax,
│                        # transcript, validation, workbook_export, xlsx_ingest
├── src-tauri/           # Tauri v2 desktop wrapper bridging `app/` to `levi_core`
├── app/                 # Strict TypeScript + React 19 + Vite + SCSS UI shell
│   ├── src/             # components/, hooks/, lib/ipc/, types/, styles/, data/
│   └── e2e/             # 7-scenario Playwright Eval-Driven E2E suite (Mock IPC + Mock LLM)
├── rules/               # Annual public IRS rule packs (2018–2026+, exact Decimal strings)
├── evals/               # Privacy red-team, citation-trap & merchant benchmarks (Bazel/Python)
├── docs/                # PRD.md, ROADMAP.md, ALL_FORMS_ARCHITECTURE.md, LEVI_PRO_PLAN.md
├── PRIVACY.md
└── SECURITY.md
```

See [docs/PRD.md](docs/PRD.md) for full product requirements, [docs/ALL_FORMS_ARCHITECTURE.md](docs/ALL_FORMS_ARCHITECTURE.md) for the MIT/Apache-2.0 library reuse stack powering `1040`/`1041`/`1120`/`1120-S`/`1065`, and [docs/LEVI_PRO_PLAN.md](docs/LEVI_PRO_PLAN.md) for the coming-soon multi-client tax professional plan.

---

## Quick Start & Verification

**Rust core (`levi_core`) & CLI (`levi_cli`):**

```bash
cd core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo test --features live-ai --locked
cargo run --bin levi_cli -- ingest --begin 1000.00 --end 3770.00 q1.csv full.csv march.ofx
```

**TypeScript UI & Eval-Driven E2E Suite (`app/`):**

```bash
cd app
pnpm install --frozen-lockfile
pnpm dev        # local Vite dev server (port 1420 for Tauri)
pnpm check      # tsc (src + e2e) + strict ESLint (complexity <= 12, max-lines <= 200) + Prettier + Vite build
pnpm test:e2e   # 5 Playwright EDD scenarios (clean-slate onboarding, domicile override, backfill, Mock LLM privacy/hallucination gate, $0.01 reconciliation lock + mobile/desktop audit)
```

**Tauri v2 desktop wrapper (`src-tauri/`):**

```bash
# Linux requires: libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev patchelf
cd app && pnpm install --frozen-lockfile && pnpm build
cd ../src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --locked
```

**Python evals harness & Ruff (Bazel):**

```bash
bazel test //...      # eval fixture checks + ruff check + ruff format --check
bazel run //:format   # auto-fix lint and format Python files
```

---

## Non-Advisory Disclaimer

Levi is **open-source bookkeeping, reconciliation, and tax-worksheet software** built solely from public IRS publications, instructions, and forms. It does **not** constitute licensed CPA, EA, or legal tax advice. Always verify calculations against official [IRS.gov](https://www.irs.gov/) publications and consult a qualified tax professional for complex filings or IRS representation.

## License

MIT — see [LICENSE](LICENSE).
