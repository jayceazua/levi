#!/usr/bin/env python3
"""User-invoked helper to download official IRS/SSA/OLRC sources locally and pin SHA-256 locks.

Never runs automatically in CI or inside the Levi desktop binary. Downloaded source
documents are written outside Git (`--cache-dir`, defaulting to `~/.cache/levi_sources`);
only SHA-256 digests are written into `rules/*.sources.lock.json`.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import urllib.request

DEFAULT_TIMEOUT_SECS = 60


def sha256_file(path: pathlib.Path) -> str:
  digest = hashlib.sha256()
  with path.open("rb") as handle:
    for chunk in iter(lambda: handle.read(65536), b""):
      digest.update(chunk)
  return digest.hexdigest()


def process_lockfile(
    lock_path: pathlib.Path,
    cache_dir: pathlib.Path,
    download: bool,
    dry_run: bool,
) -> tuple[int, int]:
  data = json.loads(lock_path.read_text(encoding="utf-8"))
  updated = 0
  missing = 0
  for entry in data.get("sources", []):
    local_rel = entry.get("local_path")
    source_url = entry.get("url")
    if not local_rel or not source_url:
      continue
    local_file = cache_dir / local_rel
    if download and not local_file.is_file():
      local_file.parent.mkdir(parents=True, exist_ok=True)
      request = urllib.request.Request(
          source_url,
          headers={"User-Agent": "levi-taxman-source-pinner/0.1"},
      )
      with urllib.request.urlopen(request, timeout=DEFAULT_TIMEOUT_SECS) as response:
        local_file.write_bytes(response.read())
    if not local_file.is_file():
      missing += 1
      print(f"[missing] {lock_path.name}: {local_rel}")
      continue
    computed = sha256_file(local_file)
    if entry.get("sha256") != computed:
      entry["sha256"] = computed
      updated += 1
      print(f"[pin] {lock_path.name}: {local_rel} -> {computed}")
  if updated > 0 and not dry_run:
    lock_path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
  return updated, missing


def main() -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument(
      "--rules-dir",
      type=pathlib.Path,
      default=pathlib.Path("rules"),
      help="Path to the repository rules directory.",
  )
  parser.add_argument(
      "--cache-dir",
      type=pathlib.Path,
      default=pathlib.Path.home() / ".cache" / "levi_sources",
      help="Directory outside Git storing downloaded official IRS/SSA/OLRC files.",
  )
  parser.add_argument(
      "--year",
      type=int,
      default=None,
      help="Optional single tax year lockfile to update (defaults to common + all years).",
  )
  parser.add_argument(
      "--download",
      action="store_true",
      help="Fetch missing source URLs from official hosts into --cache-dir.",
  )
  parser.add_argument(
      "--dry-run",
      action="store_true",
      help="Print SHA-256 changes without modifying lockfiles.",
  )
  args = parser.parse_args()

  lock_files: list[pathlib.Path] = []
  if args.year is None:
    common_lock = args.rules_dir / "common" / "sources.lock.json"
    if common_lock.is_file():
      lock_files.append(common_lock)
    lock_files.extend(sorted(args.rules_dir.glob("*.sources.lock.json")))
  else:
    target = args.rules_dir / f"{args.year}.sources.lock.json"
    if not target.is_file():
      raise FileNotFoundError(f"lockfile not found: {target}")
    lock_files.append(target)

  total_updated = 0
  total_missing = 0
  for lock_file in lock_files:
    updated, missing = process_lockfile(
        lock_file, args.cache_dir, args.download, args.dry_run
    )
    total_updated += updated
    total_missing += missing

  print(
      f"Summary: lockfiles={len(lock_files)}, updated={total_updated},"
      f" missing={total_missing}"
  )
  return 0


if __name__ == "__main__":
  raise SystemExit(main())
