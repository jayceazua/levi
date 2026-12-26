#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel)"
cd "${REPO_ROOT}"

chmod +x .githooks/pre-push scripts/check-repo-rules.sh scripts/install-hooks.sh
git config core.hooksPath .githooks

echo "Installed Levi presubmit hook: core.hooksPath -> .githooks"
echo "Every 'git push' will now run .githooks/pre-push automatically."
