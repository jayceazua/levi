#!/usr/bin/env bash
set -euo pipefail

# Canonical zero-PII Cloud Run deployment script for Levi's public preview.
# Prevents stale-bundle mistakes by staging from deploy/cloud-run into public/
# and asserting the live URL serves the exact newly built JS and CSS hashes.

DRY_RUN=false
if [[ "${1:-}" == "--dry-run" ]]; then
  DRY_RUN=true
fi

REPO_ROOT="$(git rev-parse --show-toplevel)"
SERVICE_NAME="${LEVI_CLOUD_RUN_SERVICE:-levi-preview}"
GCP_PROJECT="${LEVI_CLOUD_RUN_PROJECT:-alpine-epoch-w4flp}"
GCP_REGION="${LEVI_CLOUD_RUN_REGION:-us-east1}"
LIVE_URL="${LEVI_LIVE_URL:-https://levi-tax.cloud.run}"

extract_asset_path() {
  local html_content="$1"
  local extension="$2"
  python3 - "$html_content" "$extension" <<'PY'
import sys
from html.parser import HTMLParser

html_text = sys.argv[1]
target_ext = sys.argv[2]
found = []

class AssetParser(HTMLParser):
    def handle_starttag(self, tag, attrs):
        attr_map = dict(attrs)
        candidate = attr_map.get("src") if tag == "script" else attr_map.get("href")
        if candidate and candidate.startswith("/assets/") and candidate.endswith(target_ext):
            found.append(candidate)

AssetParser().feed(html_text)
if not found:
    sys.exit(1)
print(found[0])
PY
}

audit_bundle_content() {
  local target_directory="$1"
  local private_origin_slug=""
  if git -C "${REPO_ROOT}" remote get-url origin >/dev/null 2>&1; then
    private_origin_slug="$(git -C "${REPO_ROOT}" remote get-url origin | sed -E 's#^https?://github\.com/##; s#^git@github\.com:##; s#\.git$##')"
  fi

  python3 - "${target_directory}" "${private_origin_slug}" "${REPO_ROOT}/app/src/data/localSnapshot.json" <<'PY'
import json
import pathlib
import sys

dist_root = pathlib.Path(sys.argv[1])
private_slug = sys.argv[2].strip().lower()
snapshot_path = pathlib.Path(sys.argv[3])

sensitive_tokens = set()
if snapshot_path.is_file():
    snapshot_data = json.loads(snapshot_path.read_text(encoding="utf-8"))
    for key in ("taxpayerName", "spouseName", "email", "address"):
        raw_value = str(snapshot_data.get(key, "") or "")
        for piece in raw_value.replace("&", " ").replace("/", " ").split():
            cleaned = piece.strip(".,;:()[]{}\"'")
            if len(cleaned) >= 4:
                sensitive_tokens.add(cleaned.lower())

for asset_file in sorted(dist_root.rglob("*")):
    if not asset_file.is_file():
        continue
    text = asset_file.read_text(encoding="utf-8", errors="ignore")
    lower_text = text.lower()

    if "github.com/" in lower_text:
        print(f"ERROR: Disallowed github.com/ URL found in {asset_file}", file=sys.stderr)
        sys.exit(1)

    if private_slug and private_slug in lower_text:
        print(f"ERROR: Private repository slug ({private_slug}) found in {asset_file}", file=sys.stderr)
        sys.exit(1)

    # Vite emits an empty stub `{"../data/localSnapshot.json":{}}` under VITE_PUBLIC_DEMO=true.
    # Reject any non-empty localSnapshot payload.
    marker = "localSnapshot.json"
    search_index = 0
    while True:
        found_index = text.find(marker, search_index)
        if found_index == -1:
            break
        snippet = text[found_index : found_index + 32]
        if not snippet.startswith('localSnapshot.json":{}'):
            print(f"ERROR: Non-empty localSnapshot reference found in {asset_file}: {snippet!r}", file=sys.stderr)
            sys.exit(1)
        search_index = found_index + len(marker)

    for token in sensitive_tokens:
        if token in lower_text:
            print(f"ERROR: Personal snapshot token leaked into {asset_file}", file=sys.stderr)
            sys.exit(1)
PY
}

echo "[deploy] Checking repository state..."
CURRENT_BRANCH="$(git -C "${REPO_ROOT}" rev-parse --abbrev-ref HEAD)"
if [[ "${DRY_RUN}" == "false" ]]; then
  if [[ "${CURRENT_BRANCH}" != "main" ]]; then
    echo "ERROR: Live deploys are restricted to 'main' (currently on '${CURRENT_BRANCH}')." >&2
    exit 1
  fi
  if ! git -C "${REPO_ROOT}" diff --quiet || ! git -C "${REPO_ROOT}" diff --cached --quiet; then
    echo "ERROR: Working tree has uncommitted changes. Commit and merge before deploying." >&2
    exit 1
  fi
  git -C "${REPO_ROOT}" fetch origin main --quiet
  LOCAL_HEAD="$(git -C "${REPO_ROOT}" rev-parse HEAD)"
  REMOTE_HEAD="$(git -C "${REPO_ROOT}" rev-parse origin/main)"
  if [[ "${LOCAL_HEAD}" != "${REMOTE_HEAD}" ]]; then
    echo "ERROR: Local main (${LOCAL_HEAD}) does not match origin/main (${REMOTE_HEAD})." >&2
    exit 1
  fi
fi

echo "[deploy] Verifying deploy/cloud-run/main.go serves from public/..."
if ! grep -Fq 'publicRoot  = "public"' "${REPO_ROOT}/deploy/cloud-run/main.go"; then
  echo "ERROR: deploy/cloud-run/main.go does not declare publicRoot = \"public\"." >&2
  exit 1
fi

echo "[deploy] Building zero-PII public preview bundle (VITE_PUBLIC_DEMO=true)..."
VITE_PUBLIC_DEMO=true pnpm --dir "${REPO_ROOT}/app" build

echo "[deploy] Auditing built bundle for zero PII and zero private repo links..."
audit_bundle_content "${REPO_ROOT}/app/dist"

EXPECTED_INDEX_HTML="$(cat "${REPO_ROOT}/app/dist/index.html")"
EXPECTED_JS_PATH="$(extract_asset_path "${EXPECTED_INDEX_HTML}" ".js")"
EXPECTED_CSS_PATH="$(extract_asset_path "${EXPECTED_INDEX_HTML}" ".css")"
echo "[deploy] Expected live assets: JS=${EXPECTED_JS_PATH} CSS=${EXPECTED_CSS_PATH}"

STAGING_DIR="$(mktemp -d)"
cleanup() {
  rm -rf "${STAGING_DIR}"
}
trap cleanup EXIT

stage_desktop_installers() {
  local staging_downloads_dir="$1"
  local raw_dir="${STAGING_DIR}/raw_release_assets"
  mkdir -p "${staging_downloads_dir}" "${raw_dir}"

  local release_tag="${LEVI_RELEASE_TAG:-}"
  if [[ -z "${release_tag}" ]]; then
    release_tag="$(gh release view --repo jayceazua/levi --json tagName --jq '.tagName')"
  fi
  echo "[deploy] Fetching desktop installers from release ${release_tag}..."

  gh release download "${release_tag}" \
    --repo jayceazua/levi \
    --dir "${raw_dir}" \
    --pattern '*aarch64.dmg' \
    --pattern '*x64.dmg' \
    --pattern '*x64-setup.exe' \
    --pattern '*x64_en-US.msi' \
    --pattern '*amd64.deb'

  if [[ "${USE_LOCAL_INSTALLERS:-false}" == "true" ]]; then
    local local_bundle
    for local_bundle in \
      "${REPO_ROOT}"/src-tauri/target/release/bundle/deb/*amd64.deb \
      "${REPO_ROOT}"/src-tauri/target/*/release/bundle/nsis/*x64-setup.exe \
      "${REPO_ROOT}"/src-tauri/target/release/bundle/nsis/*x64-setup.exe \
      "${REPO_ROOT}"/src-tauri/target/*/release/bundle/msi/*x64_en-US.msi \
      "${REPO_ROOT}"/src-tauri/target/*/release/bundle/dmg/*aarch64.dmg \
      "${REPO_ROOT}"/src-tauri/target/*/release/bundle/dmg/*x64.dmg; do
      if [[ -f "${local_bundle}" ]]; then
        echo "[deploy] Overlaying locally built installer: $(basename "${local_bundle}")"
        cp -f "${local_bundle}" "${raw_dir}/$(basename "${local_bundle}")"
      fi
    done
  fi

  local git_sha
  git_sha="$(git -C "${REPO_ROOT}" rev-parse --short HEAD)"

  python3 - "${raw_dir}" "${staging_downloads_dir}" "${release_tag}" "${git_sha}" <<'PY'
import hashlib, json, pathlib, shutil, sys

raw_dir = pathlib.Path(sys.argv[1])
out_dir = pathlib.Path(sys.argv[2])
tag = sys.argv[3]
git_sha = sys.argv[4]

mapping = [
    ("*aarch64.dmg", "Levi-macOS-Apple-Silicon.dmg"),
    ("*x64.dmg", "Levi-macOS-Intel.dmg"),
    ("*x64-setup.exe", "Levi-Windows-Setup.exe"),
    ("*x64_en-US.msi", "Levi-Windows.msi"),
    ("*amd64.deb", "Levi-Linux-amd64.deb"),
]

manifest = {"version": tag, "commit": git_sha, "files": {}}
for pattern, target_name in mapping:
    matches = sorted(raw_dir.glob(pattern))
    if not matches:
        print(f"ERROR: Missing release asset matching {pattern} in {tag}", file=sys.stderr)
        sys.exit(1)
    src = matches[0]
    size = src.stat().st_size
    if size < 1_000_000 or size > 30_000_000:
        print(f"ERROR: Unexpected size for {src.name}: {size} bytes (must be 1MB..30MB for Cloud Run)", file=sys.stderr)
        sys.exit(1)
    digest = hashlib.sha256(src.read_bytes()).hexdigest()
    shutil.copy2(src, out_dir / target_name)
    manifest["files"][target_name] = {
        "size": size,
        "sha256": digest,
        "source_asset": src.name,
    }
    print(f"[deploy] Staged /downloads/{target_name} ({size / 1_048_576:.1f} MB, sha256={digest[:12]})")

(out_dir / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
PY
}

echo "[deploy] Compiling static Go server binary and staging into public/..."
(
  cd "${REPO_ROOT}/deploy/cloud-run"
  CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -o "${STAGING_DIR}/server" .
)
cp "${REPO_ROOT}/deploy/cloud-run/Procfile" "${STAGING_DIR}/Procfile"
cp "${REPO_ROOT}/deploy/cloud-run/.gcloudignore" "${STAGING_DIR}/.gcloudignore"
cp -R "${REPO_ROOT}/app/dist" "${STAGING_DIR}/public"

if [[ ! -f "${STAGING_DIR}/public${EXPECTED_JS_PATH}" || ! -f "${STAGING_DIR}/public${EXPECTED_CSS_PATH}" ]]; then
  echo "ERROR: Staged public/ directory is missing expected asset files." >&2
  exit 1
fi
if [[ -e "${STAGING_DIR}/dist" ]]; then
  echo "ERROR: Staging directory must contain public/, never dist/." >&2
  exit 1
fi

if [[ "${DRY_RUN}" == "true" ]]; then
  echo "[deploy] Dry run PASSED: public/ staging, Go binary, zero-PII audit, and asset hashes verified."
  exit 0
fi

stage_desktop_installers "${STAGING_DIR}/public/downloads"

echo "[deploy] Deploying ${SERVICE_NAME} to Cloud Run (${GCP_PROJECT} / ${GCP_REGION})..."
(
  cd "${STAGING_DIR}"
  CLOUDSDK_CORE_INTERACTIVE_UX_STYLE=OFF gcloud alpha run deploy "${SERVICE_NAME}" \
    --project="${GCP_PROJECT}" \
    --source . \
    --no-build \
    --base-image=osonly24 \
    --run-upload \
    --region="${GCP_REGION}" \
    --allow-unauthenticated \
    --max=1 \
    --no-cpu-boost \
    --labels=managed-by=antigravity \
    --quiet
)

echo "[deploy] Verifying live deployment at ${LIVE_URL}..."
LIVE_HTML="$(curl -fsSL -H 'Cache-Control: no-cache' "${LIVE_URL}/")"
LIVE_JS_PATH="$(extract_asset_path "${LIVE_HTML}" ".js")"
LIVE_CSS_PATH="$(extract_asset_path "${LIVE_HTML}" ".css")"

if [[ "${LIVE_JS_PATH}" != "${EXPECTED_JS_PATH}" ]]; then
  echo "ERROR: Stale JS bundle detected on ${LIVE_URL}! Expected ${EXPECTED_JS_PATH}, got ${LIVE_JS_PATH}." >&2
  exit 1
fi
if [[ "${LIVE_CSS_PATH}" != "${EXPECTED_CSS_PATH}" ]]; then
  echo "ERROR: Stale CSS bundle detected on ${LIVE_URL}! Expected ${EXPECTED_CSS_PATH}, got ${LIVE_CSS_PATH}." >&2
  exit 1
fi

mkdir -p "${STAGING_DIR}/live_verify"
curl -fsSL "${LIVE_URL}${LIVE_JS_PATH}" -o "${STAGING_DIR}/live_verify/live_bundle.js"
audit_bundle_content "${STAGING_DIR}/live_verify"

for dl_file in Levi-macOS-Apple-Silicon.dmg Levi-Windows-Setup.exe Levi-Linux-amd64.deb; do
  DL_HEADERS="$(curl -fsSI "${LIVE_URL}/downloads/${dl_file}")"
  if ! echo "${DL_HEADERS}" | grep -qi "content-disposition: attachment"; then
    echo "ERROR: /downloads/${dl_file} missing Content-Disposition: attachment header." >&2
    exit 1
  fi
done
MISSING_STATUS="$(curl -s -o /dev/null -w '%{http_code}' "${LIVE_URL}/downloads/does-not-exist.dmg")"
if [[ "${MISSING_STATUS}" != "404" ]]; then
  echo "ERROR: Missing /downloads/ path returned HTTP ${MISSING_STATUS} instead of 404." >&2
  exit 1
fi

echo "[deploy] SUCCESS: ${LIVE_URL} verified serving ${LIVE_JS_PATH}, ${LIVE_CSS_PATH}, and self-hosted /downloads/* installers (0 PII, 0 private links)."
