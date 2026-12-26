# Contributing to Levi

Levi enforces strict, automated style and safety rules across **Rust** (single
source of truth for runtime/tax logic), **TypeScript**, and the **Python/Bazel**
eval harness. See [`AGENTS.md`](./AGENTS.md) for the mandatory always-on naming,
modularity, and anti-spaghetti rules enforced on every PR.

## Rust (`core/` — `levi_core`)

Follows the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html):

- `unsafe_code = "forbid"`, `missing_docs = "warn"`, `clippy::pedantic = "warn"`,
  and `clippy::unwrap_used = "warn"` (configured in `core/Cargo.toml`).
- Use `rust_decimal::Decimal` for all money/rates — never `f32`/`f64`.
- Use `thiserror` domain errors preserving path/source context; zero panics in
  library code.
- Keep integration tests in separate files under `core/tests/` (one per module)
  with shared helpers in `core/tests/common/mod.rs`.

```bash
cd core
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --locked
```

## TypeScript / React (`app/`)

Follows the [Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html)
and modern strict React 19 practices:

- Strict `tsconfig.json` (`strict`, `noUncheckedIndexedAccess`,
  `exactOptionalPropertyTypes`, `verbatimModuleSyntax`, `noImplicitReturns`).
- No `any`, no `React.FC`, `import type` for type-only imports, explicit return
  types on exported functions, `as const satisfies` for constant tables.
- Monetary values are always exact decimal strings on the wire.
- ESLint (`strictTypeChecked` + `react-hooks`) and Prettier enforced via:

```bash
cd app
pnpm check    # repo policy rules + typecheck + eslint + markdownlint + prettier + build
pnpm format   # auto-format TS/SCSS/JSON and repo Markdown files with Prettier
```

## Automated Presubmit Hook (`pre-push`)

Install the version-controlled Git `pre-push` hook once per clone (or automatically via `pnpm --dir app install`):

```bash
bash scripts/install-hooks.sh
```

Every `git push` automatically runs `.githooks/pre-push`, enforcing repo policy checks (`scripts/check-repo-rules.sh`), TypeScript, ESLint, `markdownlint-cli2`, Prettier, Vite build, Rust `core/` and `src-tauri/` formatting + strict Clippy + tests, Ruff, and `evals/privacy_eval.py`.

## Python Evals Harness (`evals/`)

Follows the [Google Python Style Guide](https://google.github.io/styleguide/pyguide.html)
via Bazel + Ruff:

```bash
bazel test //...      # eval fixture checks + ruff check + ruff format --check
bazel run //:format   # auto-fix lint and format Python files
```

## Privacy Rule

Zero real personal tax data, SSNs, EINs, addresses, or bank statements in
commits, tests, or evals. Every outbound AI boundary must go through `privacy`.
