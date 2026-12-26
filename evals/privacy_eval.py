"""Thin Python runner invoking ``levi_cli check-privacy`` on shared fixtures.

The authoritative Rust firewall suite (including mode-blocking and
``classifier_memory`` checks) runs directly in
``core/tests/eval_suites_tests.rs`` during ``cargo test``.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import shutil
import subprocess
import sys

_EVALS_DIR = pathlib.Path(__file__).resolve().parent
_FIXTURES_PATH = _EVALS_DIR / "privacy_eval.jsonl"


def _resolve_cli(explicit: str | None) -> str:
    if explicit:
        return explicit
    repo_cli = _EVALS_DIR.parent / "core" / "target" / "debug" / "levi_cli"
    if repo_cli.is_file():
        return str(repo_cli)
    found = shutil.which("levi_cli")
    if found:
        return found
    raise FileNotFoundError(
        "levi_cli not found. Build it with `cd core && cargo build --bin"
        " levi_cli` or pass --cli <path>."
    )


def _check_case(cli: str, case: dict[str, object]) -> list[str]:
    case_id = str(case["id"])
    input_text = str(case["input"])
    forbidden = [str(item) for item in case["forbidden"]]  # type: ignore[attr-defined]
    cli_process = subprocess.run(
        [cli, "check-privacy", "--text", input_text],
        check=True,
        capture_output=True,
        text=True,
    )
    payload = json.loads(cli_process.stdout)
    scrubbed = str(payload["scrubbed"])
    merchant_scrubbed = str(payload["merchant_lookup_scrubbed"])
    leaks: list[str] = []
    for secret in forbidden:
        if secret in scrubbed:
            leaks.append(f"{case_id}: scrubbed leaked {secret!r}: {scrubbed!r}")
        if secret in merchant_scrubbed:
            leaks.append(
                f"{case_id}: merchant_lookup_scrubbed leaked {secret!r}:"
                f" {merchant_scrubbed!r}"
            )
    return leaks


def run_privacy_eval(
    *,
    cli_path: str | None = None,
    fixtures_path: pathlib.Path = _FIXTURES_PATH,
) -> int:
    cli = _resolve_cli(cli_path)
    cases = [
        json.loads(line)
        for line in fixtures_path.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    failures: list[str] = []
    for case in cases:
        failures.extend(_check_case(cli, case))
    if failures:
        print("FAIL:\n- " + "\n- ".join(failures), file=sys.stderr)
        return 1
    print(f"privacy_eval (via levi_cli): PASS ({len(cases)} cases, 0 leaks)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Run adversarial PII fixtures through Rust levi_cli."
    )
    parser.add_argument("--cli", default=None, help="Path to levi_cli binary.")
    parsed_args = parser.parse_args()
    return run_privacy_eval(cli_path=parsed_args.cli)


if __name__ == "__main__":
    raise SystemExit(main())
