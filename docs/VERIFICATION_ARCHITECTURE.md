# Verification & Anti-Hallucination Architecture (RFC)

**Status:** Draft RFC  
**Scope:** Local-first verification pipeline for U.S. federal tax workflows (`1040`, `1065`, `1120-S`, `1120`, `1041`)  
**Clean-room notice:** Uses only public engineering patterns (deterministic engines, discriminative decision models, structured evidence records, and adversarial peer review). Contains zero proprietary or employer-internal code or designs.

## 1. Why RAG + Citations Alone Isn't Enough

Commercial AI tax platforms market _"built-in hallucination control"_, which in practice usually means a frontier LLM wrapped in Retrieval-Augmented Generation (RAG) with inline citations filtered by jurisdiction and tax year.

| Failure Mode                                                 | RAG + Citations Alone | Levi 4-Layer Pipeline                                  |
| ------------------------------------------------------------ | --------------------- | ------------------------------------------------------ |
| Fabricated citation or wrong-year threshold                  | Mostly mitigated      | Eliminated for numbers by Layer 0; verified by Layer 1 |
| Real citation, **wrong application** or **missed exception** | **Not solved**        | Caught by Layers 2 & 3                                 |
| Arithmetic drift or date-window error                        | **Not solved**        | **0% LLM** in math/date path (Layer 0)                 |
| Runaway BYO-token spend on trivial items                     | Often unbounded       | Gated by cheap Layer 1 confidence routing              |

## 2. Four-Layer Verification Pipeline

```text
Layer 0: Deterministic Core (0 tokens, exact)
  rules/<year>.json + sources.lock.json (sha256) + rust_decimal
  + petgraph/zen-expression DAG (form_graph.rs) + accounting-core (ledger.rs)
        │
        ▼ (only non-deterministic classification, routing & prose claims)
Layer 1: System-1 Decision Gate (DecisionProvider trait)
  Typed outputs: Yes/No (noul), Choice, Rubric Score + calibrated probabilities
  Providers: gemini-decision-2 | Jev | OpenAI Decisions | local openjev / gemma-to-jev
        │
        ├── p >= high_threshold  ──► Pre-fill (editable, logged)
        ├── p <  low_threshold   ──► Safe default (e.g., Personal) + human prompt
        └── middle / high-dollar / notice / tax-position claim
                  │
                  ▼
Layer 2: Chain-of-Evidence Builder (structured JSON only)
  claim + tax_year + fact_refs + pdf_spans + primary_authority + exceptions
        │
        ▼ (missing link = auto-reject before UI)
Layer 3: Adversarial Peer-Review Sub-Agent (fresh context)
  Independent critic (optionally different model family) tries to refute claim
        │
        ├── pass   ──► Ready for user approval (status: "evidence_checked")
        └── object ──► Demoted to Red Flag ("Human Judgment Required")
```

## 3. Layer 1 — Pluggable `DecisionProvider` Contract

Discriminative ("System One") decision models return **typed answers and calibrated probabilities with zero output tokens** in a single prefill pass (e.g., `gemini-decision-2`, TypeSafe `Jev`, OpenAI Decisions API, or self-hosted open-weights models such as `openjev` / `gemma-to-jev` / `DiffusionGemma`).

### Proposed Rust Trait Sketch (`core/src/decision.rs`, future PR)

```rust
pub enum DecisionQuestion {
    YesNo { id: String, prompt: String },
    Choice { id: String, prompt: String, options: Vec<String> },
    Rubric { id: String, prompt: String, levels: Vec<String> },
}

pub struct DecisionAnswer {
    pub id: String,
    pub selected: String,
    /// Calibrated probability in [0.0, 1.0]. Model-specific — must recalibrate on evals/.
    pub probability: f64,
    pub confidence: Option<f64>,
}

pub trait DecisionProvider {
    fn model_id(&self) -> &str;
    /// True only when running locally or on an explicit zero-training paid tier.
    fn is_zero_retention(&self) -> bool;
    fn decide(&self, shared_state: &str, questions: &[DecisionQuestion]) -> Result<Vec<DecisionAnswer>, DecisionError>;
}
```

### Mandatory Guardrails

1. **Zero math / date logic in decision models:** Decision models are weak at arithmetic and date math. Split-year windows (e.g., 2026 H1 `$0.725/mi` vs. H2 `$0.76/mi`), basis roll-forwards, and trial-balance checks remain strictly in Rust (`core/src/rules.rs`, `core/src/form_graph.rs`, `core/src/ledger.rs`).
2. **Model-specific threshold calibration:** Probabilities are not portable across models or versions (e.g., `gemini-decision-1` → `gemini-decision-2` → `Jev`). Each `model_id` stores its own tuned cutoffs validated against `evals/`.
3. **Privacy warning & opt-in:** Never route real tax strings or PDFs through cloud free tiers that permit product-improvement training (e.g., Google AI Studio free tier). Default guidance: local open-weights decision server or paid zero-training API tier. Keep privacy checks covered by `evals/privacy_eval.py`.
4. **High-volume batching:** Pack up to 1,000 independent questions over one shared anonymized context (e.g., grouped merchant summary + filing-year rule excerpts) so users only pay input cost once.

## 4. Layer 2 — Chain-of-Evidence Schema

Freeform prose is never marked "verified." Any non-trivial claim (deduction position, Red/Green flag, IRS notice response, memo) must serialize as a `ChainOfEvidence` record:

```json
{
  "schema_version": "1.0",
  "claim_id": "clm-2026-schc-mileage-h2",
  "tax_year": 2026,
  "law_status": "enacted",
  "claim": "Trips dated on or after July 1, 2026 qualify for $0.76/mi business standard mileage.",
  "fact_refs": ["tx_group:mileage_h2", "mileage_log:2026-07-01..2026-12-31"],
  "pdf_spans": [
    {
      "file": "02_supporting_docs/mileage_log_2026.pdf",
      "page": 3,
      "sha256": "<hex>",
      "excerpt": "Odometer start/end and business purpose recorded contemporaneously."
    }
  ],
  "primary_authority": [
    {
      "kind": "admin",
      "jurisdiction": "FED",
      "citation": "Announcement 2026-11 (IRB 2026-29)",
      "effective_window": "2026-07-01..2026-12-31",
      "source_lock_key": "announcement_2026_11",
      "verbatim_excerpt": "..."
    }
  ],
  "contrary_or_exceptions": [
    "Requires contemporaneous substantiation under IRC §274(d) (date, miles, business purpose).",
    "Actual expenses cannot be deducted alongside standard mileage for the same vehicle in the same year."
  ],
  "decision_scores": {
    "model_id": "gemini-decision-2",
    "entailment_yes_prob": 0.94,
    "threshold_version": "evals-v1"
  },
  "status": "pending_peer_review"
}
```

### Hard Schema Rejection Rules

- `primary_authority` is empty → **reject** (never show as verified).
- `law_status != "enacted"` when preparing a filing → **block filing export** (mirrors `core/src/rules.rs` `draft` vs. `final` gate).
- Missing `effective_window` overlap with `tax_year` → **reject**.
- Commentary-only source (`secondary`) without underlying primary authority (`statute` / `regulation` / `admin` / `case`) → **downgrade to advisory note**.

## 5. Layer 3 — Adversarial Peer-Review Sub-Agent

Triggered **only** for claims that escalate past Layer 1 (ambiguous probability band, high-dollar deductions above user-configured materiality, Red flags, `needsJudgment` workflow steps, IRS notice responses, or entity elections).

### Isolation & Contract

- Runs in a **fresh context** containing only the `ChainOfEvidence` JSON and referenced primary-source excerpts — never the generator's chain-of-thought or persuasive phrasing.
- Optionally uses a **different model family** (e.g., generator = Gemini, critic = Claude or local DeepSeek/Qwen) to reduce correlated errors.
- Fixed critique checklist (evaluated as structured JSON + optional Layer 1 `YesNo` checks):
  1. **Temporal match:** Does the cited authority govern `tax_year` and the transaction date?
  2. **Authority validity:** Is it enacted law / final guidance rather than a bill, blog post, or superseded notice?
  3. **Exception check:** Did the claim omit a common statutory limitation (`§274(d)`, passive loss, QBI cap, stock/debt basis, `1099-NEC` processor exemption)?
  4. **Overclaim check:** Is the conclusion strictly entailed by `verbatim_excerpt` and `pdf_spans`?
  5. **Determinism check:** Does every dollar figure originate from Layer 0 outputs rather than LLM prose?

### Outcome Routing

- **Pass** (`0` blocking objections) → `status: "evidence_checked"` (still requires human sign-off on `needsJudgment` steps).
- **Any blocking objection** → `status: "needs_review"`, surfaced in `Review Flags` as a **Red Flag** with the critic's objection and exact missing proof.

## 6. Token-Cost Escalation Policy (BYO-AI)

Users pay their own API tokens, so Levi never runs multi-agent debate on every `$6` receipt:

1. **Tier 0 (Free / Local):** Exact rules, prior-year merchant hash cache (`classifier_data`), and `petgraph`/`accounting-core` checks.
2. **Tier 1 (Pennies / Batch):** One Layer 1 decision call per batch of ambiguous merchants or citation entailment checks.
3. **Tier 2 (Targeted System 2):** Layers 2 + 3 invoked **only** for escalated items (configurable materiality floor, e.g., `$500+`, Red flags, notice replies, and `needsJudgment` workflow steps).

## 7. Calibration & `evals/` Plan

Extend the existing evaluation suite (`evals/merchant_eval.jsonl`, `evals/validate_evals.py`, `evals/privacy_eval.py`) with:

- **Brier score & reliability bins** per `model_id` (measures whether `p = 0.90` is actually right ~90% of the time).
- **Threshold sweep report** outputting recommended `(low_threshold, high_threshold)` for auto-tag vs. escalate vs. safe-default.
- **Citation entailment eval set** containing planted traps: wrong-year thresholds, omitted `§274(d)` exceptions, proposed vs. enacted text, and real-but-unrelated IRC sections (e.g., citing `§63(c)` for an address rollover).
- **Peer-review catch rate & false-positive rate** (synthetic flawed `ChainOfEvidence` packets that Layer 3 must demote to Red Flag).
- **Zero-PII regression** verifying no raw SSNs, EINs, full account numbers, or street addresses enter outbound provider payloads.

## 8. Phased Rollout

1. **Now (this RFC):** Lock architecture, schema, and clean-room boundaries.
2. **Phase A:** Add JSON schema + synthetic trap fixtures to `evals/` and validate in Bazel/CI (`ci.yml` only — no scheduled scrapers).
3. **Phase B:** Implement `DecisionProvider` trait in `core/src/decision.rs` with a mock/offline provider + optional `gemini-decision-2` / `openjev` adapters.
4. **Phase C:** Wire Chain-of-Evidence JSON + Peer-Review runner behind Tauri commands and display verification badges inside `Review Flags` and `Workflows`.
