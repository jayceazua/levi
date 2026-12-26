"""Evaluates ChainOfEvidence schema rules, citation traps, and calibration.

Implements Phase A of docs/VERIFICATION_ARCHITECTURE.md using only the Python
standard library so it runs hermetically under Bazel CI.
"""

from __future__ import annotations

import datetime
import json
import pathlib
import sys
from typing import Any

_HEX_DIGITS = frozenset("0123456789abcdef")
_VALID_LAW_STATUS = frozenset(
    {"enacted", "proposed", "draft_guidance", "superseded"}
)
_VALID_KINDS = frozenset(
    {"statute", "regulation", "admin", "case", "secondary"}
)
_PRIMARY_KINDS = frozenset({"statute", "regulation", "admin", "case"})


_MIN_TAX_YEAR = 2018
_MAX_TAX_YEAR = 2035
_DEFAULT_HIGH_THRESHOLD = 0.85
_DEFAULT_LOW_THRESHOLD = 0.45
_MAX_BRIER_SCORE = 0.15


def _is_valid_sha256(value: str) -> bool:
    return len(value) == 64 and all(ch in _HEX_DIGITS for ch in value)


def _parse_effective_window(window: str) -> tuple[int, int] | None:
    parts = window.split("..")
    if len(parts) != 2 or len(parts[0]) != 10 or len(parts[1]) != 10:
        return None
    try:
        start_date = datetime.date.fromisoformat(parts[0])
        end_date = datetime.date.fromisoformat(parts[1])
    except ValueError:
        return None
    return (start_date.year, end_date.year)


def validate_evidence_packet(
    packet: dict[str, Any], *, for_filing: bool
) -> tuple[str, list[str]]:
    """Validates a ChainOfEvidence packet against hard rejection rules.

    Returns:
      Tuple of (resulting_status, list_of_reasons).
    """
    reasons: list[str] = []
    if packet.get("schema_version") != "1.0":
        return ("rejected", ["unsupported schema_version"])
    tax_year = packet.get("tax_year")
    if not isinstance(tax_year, int) or not (
        _MIN_TAX_YEAR <= tax_year <= _MAX_TAX_YEAR
    ):
        return ("rejected", ["invalid tax_year"])
    if not str(packet.get("claim", "")).strip():
        reasons.append("empty claim")
    if not packet.get("fact_refs"):
        reasons.append("missing fact_refs")

    law_status = packet.get("law_status")
    if law_status not in _VALID_LAW_STATUS:
        reasons.append(f"invalid law_status '{law_status}'")
    elif for_filing and law_status != "enacted":
        reasons.append(
            f"non-enacted law_status '{law_status}' blocked for filing"
        )

    for span in packet.get("pdf_spans", []):
        if not _is_valid_sha256(str(span.get("sha256", ""))):
            reasons.append("invalid pdf_span sha256")

    authorities = packet.get("primary_authority", [])
    if not isinstance(authorities, list) or not authorities:
        reasons.append("primary_authority is empty")
        return ("rejected", reasons)

    has_primary = False
    has_year_overlap = False
    for authority in authorities:
        kind = authority.get("kind")
        if kind not in _VALID_KINDS:
            reasons.append(f"invalid authority kind '{kind}'")
            continue
        if kind in _PRIMARY_KINDS:
            has_primary = True
        window = str(authority.get("effective_window", ""))
        parsed_window = _parse_effective_window(window)
        if parsed_window is None:
            reasons.append(f"invalid effective_window '{window}'")
            continue
        start_year, end_year = parsed_window
        if start_year <= tax_year <= end_year:
            has_year_overlap = True

    if not has_year_overlap:
        reasons.append(
            f"no authority effective_window overlaps tax_year {tax_year}"
        )
    if reasons:
        return ("rejected", reasons)
    if not has_primary:
        return (
            "needs_review",
            ["secondary commentary only; missing primary authority"],
        )
    return ("pending_peer_review", [])


def apply_peer_review(
    status: str, reasons: list[str], blocking_objections: list[str]
) -> tuple[str, list[str]]:
    """Applies Layer 3 peer-review critic objections deterministically."""
    if status == "rejected":
        return (status, reasons)
    if blocking_objections:
        return ("needs_review", [*reasons, *blocking_objections])
    if status == "needs_review":
        return (status, reasons)
    return ("evidence_checked", reasons)


def brier_score(pairs: list[tuple[float, bool]]) -> float:
    """Computes mean squared probability error across (probability, label)."""
    if not pairs:
        raise ValueError("pairs must be non-empty")
    return sum(
        (probability - (1.0 if label else 0.0)) ** 2
        for probability, label in pairs
    ) / len(pairs)


def sweep_thresholds(
    pairs: list[tuple[float, bool]],
    *,
    high_threshold: float = _DEFAULT_HIGH_THRESHOLD,
    low_threshold: float = _DEFAULT_LOW_THRESHOLD,
) -> dict[str, int]:
    """Counts auto-tag / escalate / safe-default routing outcomes."""
    auto_ok = 0
    false_confident_auto_tags = 0
    escalated = 0
    safe_default_ok = 0
    safe_default_miss = 0
    for yes_probability, label in pairs:
        if yes_probability >= high_threshold:
            if label:
                auto_ok += 1
            else:
                false_confident_auto_tags += 1
        elif yes_probability < low_threshold:
            if not label:
                safe_default_ok += 1
            else:
                safe_default_miss += 1
        else:
            escalated += 1
    return {
        "auto_ok": auto_ok,
        "auto_err": false_confident_auto_tags,
        "escalated": escalated,
        "safe_default_ok": safe_default_ok,
        "safe_default_miss": safe_default_miss,
    }


def main() -> int:
    evals_dir = pathlib.Path(__file__).resolve().parent
    schema_path = evals_dir / "chain_of_evidence.schema.json"
    fixtures_path = evals_dir / "citation_trap_eval.jsonl"

    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    assert schema.get("title") == "Levi ChainOfEvidence Packet"
    required_keys = set(schema["required"])

    calibration_pairs: list[tuple[float, bool]] = []
    failures: list[str] = []
    trap_total = 0
    trap_caught = 0

    for line_number, raw_line in enumerate(
        fixtures_path.read_text(encoding="utf-8").splitlines(), start=1
    ):
        if not raw_line.strip():
            continue
        case = json.loads(raw_line)
        packet = case["packet"]
        missing = required_keys - set(packet.keys())
        if missing:
            failures.append(
                f"line {line_number} ({case['case_id']}): missing {missing}"
            )
            continue

        status, reasons = validate_evidence_packet(
            packet, for_filing=bool(case["for_filing"])
        )
        final_status, final_reasons = apply_peer_review(
            status, reasons, list(case["peer_review_blocking_objections"])
        )
        if final_status != case["expected_status"]:
            failures.append(
                f"{case['case_id']}: expected {case['expected_status']}, got"
                f" {final_status} ({final_reasons})"
            )

        label_valid = bool(case["label_valid"])
        yes_probability = float(
            packet["decision_scores"]["entailment_yes_prob"]
        )
        calibration_pairs.append((yes_probability, label_valid))
        if not label_valid:
            trap_total += 1
            if final_status in {"rejected", "needs_review"}:
                trap_caught += 1

    mean_brier_score = brier_score(calibration_pairs)
    routing = sweep_thresholds(calibration_pairs)
    print(
        f"verification_eval: cases={len(calibration_pairs)}"
        f" traps_caught={trap_caught}/{trap_total}"
        f" brier={mean_brier_score:.4f}"
        f" routing={routing}"
    )

    if mean_brier_score > _MAX_BRIER_SCORE:
        failures.append(
            f"Brier score too high: {mean_brier_score:.4f} > {_MAX_BRIER_SCORE}"
        )
    if routing["auto_err"] != 0:
        failures.append(
            f"False-confident auto-tag errors: {routing['auto_err']}"
        )
    if trap_caught != trap_total:
        failures.append(f"Missed citation traps: {trap_total - trap_caught}")

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
