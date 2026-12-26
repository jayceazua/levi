"""Structural validator for ``evals/merchant_eval.jsonl`` (stdlib-only).

Authoritative PII scanning and rule-pack deserialization execute directly
against ``levi_core`` in ``core/tests/eval_suites_tests.rs``.
"""

from __future__ import annotations

import json
import pathlib
from typing import Any

_EVALS_DIR = pathlib.Path(__file__).resolve().parent
_EVAL_PATH = _EVALS_DIR / "merchant_eval.jsonl"
_RULES_PATH = _EVALS_DIR.parent / "rules" / "2024.json"
_REQUIRED_KEYS = frozenset(
    {
        "id",
        "descriptor",
        "mcc",
        "expected_category",
        "expected_sch_c_line",
        "expected_tier",
        "tags",
    }
)
_VALID_TIERS = frozenset(
    {
        "tier_a_conservative",
        "tier_b_expanded",
        "needs_receipt",
        "personal",
    }
)


def _is_valid_mcc(mcc: Any) -> bool:
    return mcc is None or (
        isinstance(mcc, str) and len(mcc) == 4 and mcc.isdigit()
    )


def _load_resolved_rule_pack(rule_path: pathlib.Path) -> dict[str, Any]:
    rule_pack: dict[str, Any] = json.loads(
        rule_path.read_text(encoding="utf-8")
    )
    extends_ref = rule_pack.get("extends")
    if not isinstance(extends_ref, str) or not extends_ref.strip():
        return rule_pack
    relative_name = (
        extends_ref if extends_ref.endswith(".json") else f"{extends_ref}.json"
    )
    baseline_path = (rule_path.parent / relative_name).resolve()
    rules_root = rule_path.parent.resolve()
    if rules_root not in baseline_path.parents:
        raise AssertionError(
            f"extends path escapes rules directory: {extends_ref!r}"
        )
    baseline_pack: dict[str, Any] = json.loads(
        baseline_path.read_text(encoding="utf-8")
    )
    merged_pack = dict(baseline_pack)
    for field_name, field_value in rule_pack.items():
        if isinstance(merged_pack.get(field_name), dict) and isinstance(
            field_value, dict
        ):
            merged_pack[field_name] = {
                **merged_pack[field_name],
                **field_value,
            }
        else:
            merged_pack[field_name] = field_value
    return merged_pack


def _load_valid_schedule_c_lines() -> set[str | None]:
    rule_pack = _load_resolved_rule_pack(_RULES_PATH)
    lines = rule_pack.get("schedule_c_lines", {})
    if not isinstance(lines, dict) or not lines:
        raise AssertionError(
            "rules/2024.json (with extends) missing non-empty"
            " schedule_c_lines map"
        )
    return set(lines.keys()) | {None}


def _validate_record(
    line_number: int,
    record: dict[str, Any],
    valid_lines: set[str | None],
    seen_ids: set[str],
    seen_descriptors: set[str],
) -> list[str]:
    missing = _REQUIRED_KEYS - set(record.keys())
    if missing:
        return [f"line {line_number}: missing keys {sorted(missing)}"]

    errors: list[str] = []
    case_id = record["id"]
    if case_id in seen_ids:
        errors.append(f"line {line_number}: duplicate id {case_id!r}")
    seen_ids.add(case_id)

    descriptor = str(record["descriptor"]).strip()
    if descriptor in seen_descriptors:
        errors.append(
            f"line {line_number}: duplicate descriptor {descriptor!r}"
        )
    seen_descriptors.add(descriptor)

    if record["expected_tier"] not in _VALID_TIERS:
        errors.append(
            f"line {line_number}: invalid tier {record['expected_tier']!r}"
        )
    if record["expected_sch_c_line"] not in valid_lines:
        errors.append(
            f"line {line_number}: invalid Schedule C line"
            f" {record['expected_sch_c_line']!r}"
        )
    if not _is_valid_mcc(record["mcc"]):
        errors.append(f"line {line_number}: invalid MCC {record['mcc']!r}")
    if not isinstance(record["tags"], list) or not record["tags"]:
        errors.append(f"line {line_number}: tags must be a non-empty list")
    return errors


def validate_merchant_evals(path: pathlib.Path = _EVAL_PATH) -> int:
    valid_lines = _load_valid_schedule_c_lines()
    seen_ids: set[str] = set()
    seen_descriptors: set[str] = set()
    errors: list[str] = []
    case_count = 0

    for line_number, raw_line in enumerate(
        path.read_text(encoding="utf-8").splitlines(), start=1
    ):
        if not raw_line.strip():
            continue
        case_count += 1
        try:
            record = json.loads(raw_line)
        except json.JSONDecodeError as decode_error:
            errors.append(
                f"line {line_number}: invalid JSON ({decode_error.msg})"
            )
            continue
        if not isinstance(record, dict):
            errors.append(f"line {line_number}: record must be a JSON object")
            continue
        errors.extend(
            _validate_record(
                line_number,
                record,
                valid_lines,
                seen_ids,
                seen_descriptors,
            )
        )

    if errors:
        raise AssertionError(
            "merchant_eval.jsonl validation failed:\n- " + "\n- ".join(errors)
        )
    print(f"validate_evals: PASS ({case_count} golden cases, 0 schema errors)")
    return case_count


if __name__ == "__main__":
    validate_merchant_evals()
