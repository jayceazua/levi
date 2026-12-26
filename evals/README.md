# Levi Evaluation Suites (`evals/`)

All datasets in this directory are **100% synthetic or generic public merchant descriptors** — zero personal data or real taxpayer statements are ever committed here.

Rust (`core/`) is the single source of truth for all runtime and tax logic. Python in `evals/` is strictly an offline dev/CI harness for validating shared `.jsonl` eval fixtures and invoking `levi_cli`.

## Suites

1. **`privacy_eval.jsonl` + `privacy_eval.py`** — Adversarial red-team fixtures proving `core/src/privacy.rs` and `core/src/classifier_memory.rs` leak **zero** SSNs, EINs, routing/account numbers, card digits, emails, phones, or street addresses. Authoritative checks run in `cargo test --test eval_suites_tests`; `privacy_eval.py` also exercises the compiled `levi_cli check-privacy` binary end-to-end.
2. **`merchant_eval.jsonl` + `validate_evals.py`** — Golden benchmark of tricky bank descriptors (garbled prefixes, mixed retailers that must abstain as `needs_receipt`, gas vs. food vs. software collisions, P2P transfers, loan/transfer edge cases). `validate_evals.py` checks schema/uniqueness/Schedule C lines against `rules/2024.json`; Rust tests enforce authoritative PII scanning.
3. **`citation_trap_eval.jsonl` + `verification_eval.py`** — `ChainOfEvidence` hard-rejection, citation-trap, and Brier-score calibration checks (shared with `core/tests/decision_tests.rs`).

## Run Locally

```bash
# Authoritative Rust evals (privacy + merchant PII + citation traps)
cd core && cargo test --test eval_suites_tests --test decision_tests

# Hermetic Bazel schema, verification & Ruff checks
bazel test //...

# Optional end-to-end Python -> Rust CLI privacy check
cd core && cargo build --bin levi_cli && cd ..
python3 evals/privacy_eval.py
```
