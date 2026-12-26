"""Hermetic Ruff entrypoint for Bazel lint and format targets."""

from __future__ import annotations

import os
import pathlib
import subprocess
import sys


def _resolve_ruff_cmd() -> list[str]:
    """Finds the native Ruff binary inside Bazel's extracted wheel runfiles."""
    try:
        import ruff  # pylint: disable=import-outside-toplevel
    except ImportError:
        return [sys.executable, "-m", "ruff"]

    exe_name = "ruff.exe" if os.name == "nt" else "ruff"
    wheel_root = pathlib.Path(ruff.__file__).resolve().parents[2]
    candidate = wheel_root / "bin" / exe_name
    if candidate.is_file():
        return [str(candidate)]
    return [sys.executable, "-m", "ruff"]


def _run_ruff(args: list[str], *, cwd: pathlib.Path | None = None) -> int:
    return subprocess.run(
        [*_resolve_ruff_cmd(), *args], cwd=cwd, check=False
    ).returncode


def _run_format_mode(paths: list[str]) -> int:
    workspace = os.environ.get("BUILD_WORKSPACE_DIRECTORY")
    if not workspace:
        print("BUILD_WORKSPACE_DIRECTORY is not set.", file=sys.stderr)
        return 2
    root = pathlib.Path(workspace)
    targets = paths or ["."]
    check_rc = _run_ruff(
        ["check", "--fix", "--config", "pyproject.toml", *targets], cwd=root
    )
    fmt_rc = _run_ruff(
        ["format", "--config", "pyproject.toml", *targets], cwd=root
    )
    return check_rc or fmt_rc


def _run_readonly_mode(mode: str, paths: list[str]) -> int:
    base = ["--no-cache", "--config", "pyproject.toml", *paths]
    if mode == "check":
        return _run_ruff(["check", *base])
    if mode == "format-check":
        return _run_ruff(["format", "--check", *base])
    print(f"Unknown mode: {mode!r}", file=sys.stderr)
    return 2


def main(argv: list[str]) -> int:
    """Dispatches Ruff in ``check``, ``format-check``, or ``format`` mode.

    Args:
        argv: CLI arguments starting with mode, followed by target paths.

    Returns:
        Exit code from Ruff.
    """
    if len(argv) < 2:
        print(
            "Usage: ruff_runner.py <check|format-check|format> [paths...]",
            file=sys.stderr,
        )
        return 2

    mode, *paths = argv[1:]
    if mode == "format":
        return _run_format_mode(paths)
    return _run_readonly_mode(mode, paths)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
