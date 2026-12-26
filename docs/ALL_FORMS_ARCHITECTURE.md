# All-Forms Reuse Architecture (`1040`, `1041`, `1120`, `1120-S`, `1065`)

Levi's goal is to support **individual, pass-through, corporate, and fiduciary U.S. Federal returns** (`1040`, `1041`, `1120`, `1120-S`, `1065`, plus `K-1` links) as free, open-source (MIT), zero-server software — **without reinventing graph schedulers, expression VMs, or accounting engines**.

---

## 1. Reused Libraries (MIT / Apache-2.0 Compatible)

Every dependency is checked for license compatibility with Levi's **MIT** license and **exact decimal arithmetic** (never binary floating point).

| Layer                                | Library / Source                       | License                                | Exact Arithmetic                                                                                                                                                   | Status in Repo                                                                                  |
| ------------------------------------ | -------------------------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| **DAG & Topological Sort**           | `petgraph` (`0.8.3`)                   | `MIT OR Apache-2.0`                    | N/A                                                                                                                                                                | **Wired** in `core/src/form_graph.rs`                                                           |
| **Turing-Incomplete Formula VM**     | `zen-expression` (`2.1.8`)             | `MIT`                                  | Native `rust_decimal::Decimal` (`#![forbid(unsafe_code)]`; no `serde_json/arbitrary_precision` needed because `Variable::Number(Decimal)` is constructed directly) | **Wired** in `core/src/form_graph.rs`                                                           |
| **Monetary Math**                    | `rust_decimal` (`1.43.0`, `serde-str`) | `MIT`                                  | Exact base-10 decimal                                                                                                                                              | **Wired** across `levi_core`                                                                    |
| **Double-Entry Bookkeeping**         | `accounting-core` (`0.2.2`)            | `MIT OR Apache-2.0`                    | Exact `bigdecimal` (`^0.4`)                                                                                                                                        | **Wired** in `core/src/ledger.rs` (`types`, `ledger::balances`, `reports`; GST modules skipped) |
| **Public Tax-Form Data & Citations** | `emmilco/us-tax-model`                 | `Apache-2.0` code / **`CC0 1.0` data** | Exact                                                                                                                                                              | Candidate source for structured IRS `forms/`, `params/`, `tables/`, `fixtures/`                 |
| **PDF AcroForm Filling**             | `acroform` (on `lopdf`)                | Permissive _(verify pinned version)_   | N/A                                                                                                                                                                | Planned for Phase 2                                                                             |
| **IRS MeF XML Export**               | `quick-xml` (pin `>= 0.42`)            | `MIT`                                  | N/A                                                                                                                                                                | Planned for Phase 5 _(avoids `RUSTSEC-2026-0194`)_                                              |

### Why `zen-expression` Instead of Full `zen-engine`

`zen-engine` (`2.1.8`) pulls in `reqwest`, `reqsign`, `rquickjs` (QuickJS), `swc_*` (JS/TS parser), `tokio`, and `zip`. Pairing **`petgraph`** (3 required deps) with **`zen-expression`** (zero network stack, zero JS engine, `#![forbid(unsafe_code)]`, native `rust_decimal`) keeps Levi's offline desktop binary lean, auditable, and strictly air-gappable.

### License Watchouts (References Only — Do Not Link Into MIT `levi_core`)

- **`IRS-Public/fact-graph`** (`GPL-3.0+`): Design reference for Fact Dictionaries and first-class unknown facts.
- **`filedcom/opentax`** (`AGPL-3.0`): External oracle for cross-checking `1040` outputs in CI only.
- **`rustledger`** (`GPL-3.0`): Fast Rust Beancount engine; usable only as an optional external CLI, never as a linked crate.

---

## 2. How Cross-Form Evaluation Works

`core/src/form_graph.rs` defines a single declarative `FormPack` format:

- **Nodes** carry a dotted ID (e.g., `f1065.k1.box1`, `f1120s.k1.box1`, `f1040.sch_e.line32`, `f1040.line8`), explicit `depends_on` edges, optional `zen-expression` formula, optional `round_scale`, and structured `FormCitation` (`source`, `line_ref`, `authority`).
- **`petgraph::algo::toposort`** validates dependencies and rejects cycles before evaluation.
- **`zen_expression::Isolate`** evaluates formulas directly over `Variable::Number(Decimal)` maps — **zero `f64` conversion hops**.
- Output preserves the exact `Decimal` values, topological execution order, and per-line citations for Audit Binder traceability.

---

## 3. Phased Rollout

1. **Phase 1 (Current):** `1040` + `Schedule C` / `SE` / `8995`, CSV/OFX ingestion + `$0.00` gate, Tauri v2 desktop wrapper, `K-1` → `1040` DAG PoC.
2. **Phase 2 (Shared Entity Substrate):** Wire `accounting-core` (`types`, `ledger`, trial balance, balance sheet, income statement) via exact string conversion to `rust_decimal`, add `Form 4562` depreciation & carryforward ledger, import `CC0` `1040` rule packs, and add AcroForm PDF pre-fill.
3. **Phase 3 (Pass-Throughs):** `1120-S` first (pro-rata ownership, `AAA`/`OAA`, reasonable comp), then `1065` (`704(b)`/`704(c)` allocations, partner capital accounts), both emitting typed `K-1` payloads straight into `1040 Schedule E`.
4. **Phase 4 (Corp & Fiduciary):** `1120` (C-Corp, `M-1`/`M-2`/`M-3`, `NOL`) and `1041` (Estates & Trusts, `DNI`, `K-1`).
5. **Phase 5 (Open Ecosystem & Filing):** Community form-pack PRs gated by golden evals, local IRC/IRS Pub RAG reviewer (BYO-AI), and IRS MeF XML export (keeping XML generation free and decoupled from paid ERO/EFIN transmission).
