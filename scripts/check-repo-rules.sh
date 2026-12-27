#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel)"
cd "${REPO_ROOT}"

echo "[presubmit] Checking zero-PII git tracking guard..."
if git ls-files --error-unmatch app/src/data/localSnapshot.json >/dev/null 2>&1; then
  echo "ERROR: app/src/data/localSnapshot.json must never be tracked in Git." >&2
  exit 1
fi

echo "[presubmit] Checking SCSS partial max-lines (<= 200) and color token guard..."
for scss_file in app/src/styles/*.scss; do
  line_count="$(wc -l < "${scss_file}" | tr -d ' ')"
  if [ "${line_count}" -gt 200 ]; then
    echo "ERROR: ${scss_file} has ${line_count} lines (max 200 per AGENTS.md Rule 6)." >&2
    exit 1
  fi
done

raw_color_hits="$(grep -En '#[0-9a-fA-F]{3,8}\b|rgba?\(' app/src/styles/*.scss | grep -v '^app/src/styles/_tokens\.scss:' || true)"
if [ -n "${raw_color_hits}" ]; then
  echo "ERROR: Raw hex/rgb color literal found outside app/src/styles/_tokens.scss:" >&2
  echo "${raw_color_hits}" >&2
  exit 1
fi

echo "[presubmit] Checking TypeScript unsafe-cast guard (src/ and e2e/)..."
unsafe_ts_hits="$(grep -REn 'as unknown as|as any|@ts-ignore|@ts-expect-error' app/src app/e2e || true)"
if [ -n "${unsafe_ts_hits}" ]; then
  echo "ERROR: Disallowed TypeScript escape hatch found:" >&2
  echo "${unsafe_ts_hits}" >&2
  exit 1
fi

echo "[presubmit] Checking copy & zero-slop guard..."
slop_hits="$(grep -REin 'minimalist|tax map|sleek|cutting-edge|seamlessly' README.md docs app/src app/e2e || true)"
if [ -n "${slop_hits}" ]; then
  echo "ERROR: Disallowed stale or AI-slop phrase found:" >&2
  echo "${slop_hits}" >&2
  exit 1
fi

echo "[presubmit] Checking plain-English UI copy (no ML/crypto/dev jargon in landing/components)..."
jargon_hits="$(grep -REin 'ensemble|fail-closed|argon2id|chacha20|tier-0|tier 0|k-fold|convex|tax rsi|super learner|zero mock data|air-gapped|current stack|private pilot' app/src/components app/src/data/landing*.ts || true)"
if [ -n "${jargon_hits}" ]; then
  echo "ERROR: Disallowed engineering/ML jargon found in visible UI:" >&2
  echo "${jargon_hits}" >&2
  exit 1
fi
landing_slop_hits="$(grep -REin 'northwind|harbor legal|ridge llc|stdio|telemetry' app/src/components/Landing*.tsx app/src/data/landing*.ts || true)"
if [ -n "${landing_slop_hits}" ]; then
  echo "ERROR: Disallowed sample/dev slop found on landing page:" >&2
  echo "${landing_slop_hits}" >&2
  exit 1
fi

echo "[presubmit] Checking zero-regex policy guard (Rust core/tauri & Python evals)..."
rust_regex_hits="$(grep -REn '(^regex\s*=|use regex::|regex::Regex|Regex::new)' core/Cargo.toml src-tauri/Cargo.toml core/src src-tauri/src || true)"
if [ -n "${rust_regex_hits}" ]; then
  echo "ERROR: Disallowed Rust regex usage found:" >&2
  echo "${rust_regex_hits}" >&2
  exit 1
fi
py_regex_hits="$(grep -REn '(^import re\b|^from re import\b|\bre\.(compile|match|search|sub|findall)\b)' evals || true)"
if [ -n "${py_regex_hits}" ]; then
  echo "ERROR: Disallowed Python regex usage found in evals/:" >&2
  echo "${py_regex_hits}" >&2
  exit 1
fi

echo "[presubmit] Checking private-repo UI guard (no GitHub links or open-source claims in UI)..."
github_ui_hits="$(grep -REin 'github\.com/|open-source|open source' app/src/components app/src/App.tsx app/index.html || true)"
if [ -n "${github_ui_hits}" ]; then
  echo "ERROR: Disallowed GitHub link or open-source claim found in visible UI:" >&2
  echo "${github_ui_hits}" >&2
  exit 1
fi

echo "[presubmit] All repo policy checks passed."
