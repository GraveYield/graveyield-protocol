#!/usr/bin/env bash
# D5 run-day copy-out tooling (run-day-checklist.md RC-1.2, blocker-closure plan Track A-2).
#
# Downloads the three Actions artifacts of a given graveyield-protocol
# `claims-snapshot.yml` run, computes sha256 + byte length for each extracted
# file, and exports the workflow log with secret-adjacent material redacted.
#
# Actions artifact retention is 30 days (claims-snapshot.yml); workflow logs
# are retained for a limited window — copy-out is MANDATORY (checklist R-2).
#
# Usage:
#   GH_TOKEN=<token> scripts/copy_out_run_artifacts.sh <run_id> [output_dir]
#   (optional) GY_EXPECTED_COMMIT=<sha>   pin the approved main-tip SHA
#   (test seam) GY_API_BASE=<url>         override the API base; the
#              PRODUCTION default is https://api.github.com and nothing in
#              the run-day flow sets this variable.
#   (test seam) GY_TEST_PRE_PROMOTE_CMD=<cmd>
#              shell command executed at the exact pre-promotion boundary
#              so the Finding-B regression tests can deterministically
#              create a colliding destination AFTER the startup check and
#              BEFORE promotion. It receives GY_TEST_STAGING and GY_TEST_OUT
#              in its environment. Nothing in the run-day flow sets it, and
#              it cannot weaken promotion: the atomic no-replace rename runs
#              after it, unchanged. A hook failure fails closed.
#
# Requirements: curl, unzip, jq, python3, sha256sum.
#
# ── CREDENTIAL HANDLING (actual security properties) ──────────────────────
# The GH_TOKEN value is written to a per-invocation temporary curl config
# file (mode 0600, directory 0700) and consumed by curl via `--config`.
# The token therefore does NOT appear in any command-line argument of any
# process (curl reads it from the config file; the write uses the shell
# `printf` builtin, so no child process argv ever carries it). Shell tracing
# is forcibly disabled (`set +x` is re-asserted after option parsing) so
# `bash -x` cannot echo the token. The log redactor receives the token via
# the inherited GH_TOKEN environment variable (not argv) and scrubs its
# value from exported logs as defense in depth.
#
# RESIDUAL LIMITATIONS (honest disclosure, not eliminated channels):
#   * While the script runs, the token exists in: the GH_TOKEN environment
#     of the script process tree, and the 0600 curl config file. A same-UID
#     process or root can read both (process memory / environ / the file).
#   * A core dump of the script or curl (if core dumps are enabled) could
#     capture the token. Core-dump capture is not disabled here; harden the
#     host (`ulimit -c 0` / coredump settings) if that matters.
#   * `ps`-style argv inspection does NOT expose the token, by design.
#   * The EXIT/INT/TERM trap removes the temporary credential directory on
#     normal exit, handled errors, and interrupt/termination signals.
#     SIGKILL cannot be handled by any shell — if the script is SIGKILLed,
#     the credential directory may remain in $TMPDIR until reboot; scan for
#     `gy-copyout-cred.*` if that happens.
#
# ── EVIDENCE SAFETY ───────────────────────────────────────────────────────
# The final destination directory must NOT exist: the script refuses to run
# if it (or a prior digest/manifest) is present, so previously collected
# evidence can never be overwritten or mixed. Collection happens in a unique
# staging directory and is promoted with renameat2(RENAME_NOREPLACE) — an
# ATOMIC NO-REPLACE operation: if the destination came into existence after
# the startup check (empty or nonempty, file, directory or symlink), the
# rename fails and the staging directory is discarded; an existing
# destination is never replaced, merged into or modified. Promotion is
# followed by verification of the completion marker
# (`COLLECTION-COMPLETE.txt`), written as the LAST file inside staging. A
# directory without the marker is not a completed collection. Archives are
# integrity-tested (`unzip -t`) and fully validated BEFORE extraction
# (absolute paths, `..`, backslashes, duplicate entries, size cap, control
# characters in entry names, and entry file types: only ordinary regular
# files and directory entries are accepted — symbolic links, FIFOs, device
# and socket entries, and entries with missing, non-Unix or ambiguous
# file-type metadata are rejected; the pre-extraction validator decides, not
# `unzip`). Extraction never uses overwrite modes. Producer artifact
# archives must additionally contain exactly the canonical producer file set
# for their artifact name, and the collected files are placed in the
# canonical D5 evidence-bundle layout (see
# docs/ops/d5-run-preparation/copyout-bundle-mapping.md).
set -euo pipefail
set +x  # defense in depth: never allow tracing to echo credential material

REPO="GraveYield/graveyield-protocol"
WORKFLOW_PATH=".github/workflows/claims-snapshot.yml"
WORKFLOW_NAME="grave-snapshotter-cli"     # MUST equal the workflow's `name:` (I-06 identity lock-step)
EXPECTED_EVENT="workflow_dispatch"        # the ONLY trigger the production workflow declares
EXPECTED_BRANCH="main"
MAX_ARCHIVE_BYTES=$((512 * 1024 * 1024))  # per-archive uncompressed size cap

RUN_ID="${1:?usage: copy_out_run_artifacts.sh <run_id> [output_dir]}"
OUT="${2:-01-producer-run-run-${RUN_ID}}"
API_BASE="${GY_API_BASE:-https://api.github.com}"
EXPECTED_COMMIT="${GY_EXPECTED_COMMIT:-}"

die() { echo "FAIL-CLOSED: $*" >&2; exit 1; }

# ── Argument validation ──
[ -n "${GH_TOKEN:-}" ] || die "GH_TOKEN not set (read-only token is sufficient)"
[[ "$RUN_ID" =~ ^[0-9]+$ ]] || die "run id must be numeric (got non-numeric input)"
case "$OUT" in
  */*|.*|'') die "destination must be a simple directory name with no path components (got '$OUT')";;
esac
[ ! -e "$OUT" ] && [ ! -L "$OUT" ] || die "destination '$OUT' already exists — refusing to overwrite or mix prior evidence"
[ ! -e "${OUT}.sha256" ] || die "prior digest file '${OUT}.sha256' exists — refusing"
[ ! -e "${OUT}.artifact-digests.txt" ] || die "prior digest file '${OUT}.artifact-digests.txt' exists — refusing"
command -v curl >/dev/null || die "curl required"
command -v jq >/dev/null || die "jq required"
command -v unzip >/dev/null || die "unzip required"
command -v python3 >/dev/null || die "python3 required"

# ── Temporary credential + staging directories with cleanup trap ──
umask 077
CRED_DIR=$(mktemp -d "${TMPDIR:-/tmp}/gy-copyout-cred.XXXXXXXX")
STAGING=$(mktemp -d "./${OUT}.staging.XXXXXXXX")
cleanup() { rm -rf -- "$CRED_DIR" "$STAGING"; }
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

CURLCFG="$CRED_DIR/curl.cfg"
printf 'header = "Authorization: Bearer %s"\n' "$GH_TOKEN" > "$CURLCFG"  # builtin printf: token never in a child argv
chmod 600 "$CURLCFG"

# http <url> <outfile> <expected-mime-prefix>
# Fail closed on any non-200 status, unexpected redirect, empty body, or
# wrong content type BEFORE anything parses the body. Never follows
# redirects: a redirect must not be silently honored with credentials
# attached.
http() {
  local url="$1" out="$2" want_mime="$3" res code mime curl_rc=0
  res=$(curl --config "$CURLCFG" -sS --connect-timeout 15 --max-time 300 \
             -o "$out" -w '%{http_code} %{content_type}' "$url" 2>"$STAGING/curl.err") || curl_rc=$?
  [ "$curl_rc" = "0" ] || die "request to $url failed (curl exit $curl_rc): $(tr '\n' ' ' < "$STAGING/curl.err" | head -c 300)"
  code=${res%% *}; mime=${res#* }
  case "$code" in
    200) ;;
    301|302|303|307|308) die "unexpected redirect (HTTP $code) for $url — refusing to follow" ;;
    401|403) die "authentication/authorization failure (HTTP $code) — check GH_TOKEN scopes" ;;
    404) die "not found (HTTP 404): $url" ;;
    429) die "rate limited (HTTP 429) — retry later" ;;
    500|502|503|504) die "server error (HTTP $code) — retry later" ;;
    *) die "unexpected HTTP status '$code' for $url" ;;
  esac
  [ -s "$out" ] || die "empty response body from $url"
  case "$mime" in
    "$want_mime"*) ;;
    *) die "unexpected content type '$mime' (wanted $want_mime*) from $url" ;;
  esac
}

json_ok() { jq -e . "$1" >/dev/null 2>&1 || die "malformed JSON response (saved for inspection: $1)"; }
zip_ok() {
  [ "$(head -c 2 "$1" 2>/dev/null)" = "PK" ] || die "not a ZIP archive (bad magic): $1"
  unzip -t -qq "$1" >/dev/null 2>&1 || die "ZIP integrity check failed (truncated/corrupt): $1"
}

# archive_safe <zip> [expected-file-set] — fail closed BEFORE extraction:
#   * absolute paths, '..' traversal, backslashes
#   * duplicate entries and oversized uncompressed totals
#   * control characters (Unicode category Cc: NUL, newline, carriage
#     return, tab, DEL, C1, ...) anywhere in an entry name — diagnostics
#     render names with repr() and a length cap, so raw control bytes or
#     terminal-escape sequences never reach the log/terminal
#   * entry file types: only ordinary regular files and directory entries
#     are accepted. Symbolic links, FIFOs, character/block devices and
#     sockets are rejected. Fail-closed on missing, non-Unix or malformed
#     file-type metadata (external_attr==0, create_system!=3, or a mode
#     whose format field is neither regular nor directory) — an ambiguous
#     entry is never silently treated as a safe regular file. The
#     PRE-EXTRACTION validator makes this decision; unzip is not trusted
#     to reject unsafe entries.
#   * if an expected file set (comma-separated) is given, the archive's
#     regular-file entries must match it EXACTLY (canonical producer
#     artifact contents for that artifact name).
archive_safe() {
  python3 - "$1" "$MAX_ARCHIVE_BYTES" "${2:-}" <<'PYEOF'
import sys, unicodedata, zipfile
path, cap, expected = sys.argv[1], int(sys.argv[2]), sys.argv[3]

def render(n):
    if len(n) > 240:
        n = n[:240] + "...<truncated>"
    return repr(n)  # escapes control bytes; safe for terminal/log output

S_IFMT, S_IFREG, S_IFDIR = 0o170000, 0o100000, 0o040000
SPECIAL = {0o120000: "symbolic link", 0o010000: "FIFO", 0o020000: "character device",
           0o060000: "block device", 0o140000: "socket"}
seen, file_names, total, bad = set(), set(), 0, []
with zipfile.ZipFile(path) as z:
    for i in z.infolist():
        n = i.filename
        if any(unicodedata.category(c) == "Cc" for c in n):
            bad.append(f"control character in entry name: {render(n)}")
        if n.startswith("/") or ".." in n.split("/") or "\\" in n:
            bad.append(f"unsafe entry: {render(n)}")
        if n in seen:
            bad.append(f"duplicate entry: {render(n)}")
        seen.add(n)
        total += i.file_size
        if total > cap:
            bad.append(f"uncompressed total exceeds {cap} bytes")
        mode = (i.external_attr >> 16) & 0xFFFF
        fmt = mode & S_IFMT
        if i.external_attr == 0:
            bad.append(f"missing file-type metadata (external_attr=0): {render(n)}")
        elif i.create_system != 3:
            bad.append(f"non-Unix file-type metadata (create_system={i.create_system}): {render(n)}")
        elif fmt not in (S_IFREG, S_IFDIR):
            kind = SPECIAL.get(fmt, f"unsupported file type {oct(fmt)}")
            bad.append(f"{kind} entry rejected: {render(n)}")
        elif fmt == S_IFREG:
            file_names.add(n)
if expected:
    want = {x for x in expected.split(",") if x}
    for m in sorted(want - file_names):
        bad.append(f"archive is missing expected file entry: {render(m)}")
    for e in sorted(file_names - want):
        bad.append(f"archive contains unexpected file entry: {render(e)}")
if bad:
    print("\n".join(bad), file=sys.stderr)
    sys.exit(1)
PYEOF
}

# canonical producer contents per artifact name (exact-byte files, no
# renaming or substitution: the archive's own file names ARE the canonical
# evidence-bundle names — see docs/ops/d5-run-preparation/
# evidence-bundle-template.md §1 and copyout-bundle-mapping.md)
CANONICAL_FILES=(claims-artifact.json claims-artifact.sha256 claims-artifact.bytes claims-artifact-provenance.json sink-ledger.json)
expected_inner() {
  case "$1" in
    claims-artifact.json)       printf 'claims-artifact.json';;
    claims-artifact-provenance) printf 'claims-artifact.sha256,claims-artifact.bytes,claims-artifact-provenance.json';;
    sink-ledger.json)           printf 'sink-ledger.json';;
    *) die "unknown producer artifact name '$1'";;
  esac
}

# ── 1. Run record: full identity lock-step before ANY download ──
run_json="$STAGING/run.json.http"
http "$API_BASE/repos/$REPO/actions/runs/$RUN_ID" "$run_json" "application/json"
json_ok "$run_json"

path=$(jq -r '.path // empty' "$run_json")
wf_name=$(jq -r '.name // empty' "$run_json")
event=$(jq -r '.event // empty' "$run_json")
head_branch=$(jq -r '.head_branch // empty' "$run_json")
status=$(jq -r '.status // empty' "$run_json")
conclusion=$(jq -r '.conclusion // empty' "$run_json")
repo_full=$(jq -r '.repository.full_name // empty' "$run_json")
head_sha=$(jq -r '.head_sha // empty' "$run_json")
run_attempt=$(jq -r '.run_attempt // empty' "$run_json")

[ "$repo_full" = "$REPO" ] || die "run $RUN_ID belongs to repository '$repo_full', not '$REPO'"
[ "$path" = "$WORKFLOW_PATH" ] || die "run $RUN_ID is not $WORKFLOW_PATH (path=$path)"
[ "$wf_name" = "$WORKFLOW_NAME" ] || die "workflow identity mismatch: name='$wf_name', expected '$WORKFLOW_NAME'"
[ "$event" = "$EXPECTED_EVENT" ] || die "run $RUN_ID event is '$event', expected '$EXPECTED_EVENT' (production dispatch)"
[ "$head_branch" = "$EXPECTED_BRANCH" ] || die "run $RUN_ID source branch is '$head_branch', expected '$EXPECTED_BRANCH'"
[ "$status" = "completed" ] || die "run $RUN_ID is not completed (status=$status)"
[ "$conclusion" = "success" ] || die "run $RUN_ID conclusion is '$conclusion' — refusing to copy out"
[[ "$head_sha" =~ ^[0-9a-f]{40}$ ]] || die "run $RUN_ID head_sha missing or malformed ('$head_sha')"

# Source SHA must be EXACTLY the approved main tip (fetched live; an
# optional strict pin via GY_EXPECTED_COMMIT must equal both).
main_json="$STAGING/main.json.http"
http "$API_BASE/repos/$REPO/branches/$EXPECTED_BRANCH" "$main_json" "application/json"
json_ok "$main_json"
main_tip=$(jq -r '.commit.sha // empty' "$main_json")
[[ "$main_tip" =~ ^[0-9a-f]{40}$ ]] || die "could not resolve $EXPECTED_BRANCH tip (malformed response)"
if [ -n "$EXPECTED_COMMIT" ]; then
  [ "$EXPECTED_COMMIT" = "$main_tip" ] || die "GY_EXPECTED_COMMIT $EXPECTED_COMMIT does not equal current $EXPECTED_BRANCH tip $main_tip"
fi
[ "$head_sha" = "$main_tip" ] || die "run $RUN_ID head_sha $head_sha is not the approved $EXPECTED_BRANCH tip ($main_tip) — refusing"

jq --arg tip "$main_tip" '{id, run_attempt, head_sha, head_branch, event, path, name,
   repository: .repository.full_name, conclusion, status, created_at, updated_at, workflow_id,
   copyout_verification: {main_tip_sha: $tip, source_sha_equals_main_tip: true,
   workflow_path_verified: true, workflow_name_verified: true, event_verified: true,
   branch_verified: true, conclusion_verified: true}}' \
   "$run_json" > "$STAGING/workflow-metadata.json"

# ── 2. Artifact listing: exactly the three producer artifacts of THIS run ──
arts="$STAGING/artifacts.json.http"
http "$API_BASE/repos/$REPO/actions/runs/$RUN_ID/artifacts" "$arts" "application/json"
json_ok "$arts"
total=$(jq '.total_count' "$arts")
[ "$total" = "3" ] || die "run $RUN_ID has $total artifacts, expected exactly 3 — refusing"
for name in claims-artifact.json claims-artifact-provenance sink-ledger.json; do
  row=$(jq -r --arg n "$name" '.artifacts[] | select(.name==$n) | "\(.id) \(.expired) \(.workflow_run.id)"' "$arts" | head -1)
  [ -n "$row" ] || die "artifact '$name' missing on run $RUN_ID"
  id=$(printf '%s' "$row" | awk '{print $1}')
  expired=$(printf '%s' "$row" | awk '{print $2}')
  art_run=$(printf '%s' "$row" | awk '{print $3}')
  [ "$expired" = "false" ] || die "artifact '$name' (id $id) expired"
  [ "$art_run" = "$RUN_ID" ] || die "artifact '$name' is bound to run '$art_run', not the validated run '$RUN_ID'"
done

# ── 3. Download + validate + extract each archive (no overwrite modes) ──
mkdir "$STAGING/artifacts"
for name in claims-artifact.json claims-artifact-provenance sink-ledger.json; do
  id=$(jq -r --arg n "$name" '.artifacts[] | select(.name==$n) | .id' "$arts" | head -1)
  zipf="$STAGING/$name.zip"
  http "$API_BASE/repos/$REPO/actions/artifacts/$id/zip" "$zipf" "application/zip"
  zip_ok "$zipf"
  archive_safe "$zipf" "$(expected_inner "$name")" \
    || die "artifact '$name' archive rejected before extraction (unsafe entry, special file, symlink, control character, duplicate, size cap, or non-canonical contents — see reasons above)"
  mkdir "$STAGING/artifacts/$name"
  # stdin from /dev/null: if unzip ever needs a prompt (e.g. duplicate
  # entries), it aborts instead of overwriting — fail closed by construction.
  unzip -q "$zipf" -d "$STAGING/artifacts/$name" < /dev/null \
    || die "extraction of '$name' failed — staging discarded, no partial evidence is kept"
  rm -f "$zipf"
  # Canonical bundle layout: the extracted files keep their exact bytes and
  # their archive-given canonical names and are placed at the top level of
  # the collection (01-producer-run/ compatible). Nothing is renamed,
  # reformatted or substituted.
  for rel in $(expected_inner "$name" | tr ',' ' '); do
    mv "$STAGING/artifacts/$name/$rel" "$STAGING/$rel"
  done
  rm -rf "$STAGING/artifacts/$name"
done
rmdir "$STAGING/artifacts" 2>/dev/null || true

# ── 4. Digest + byte length for every collected producer file (RC-3.4) ──
# Explicit canonical file list: nothing outside this set can silently enter
# the digest inventory.
: > "$STAGING/artifact-digests.txt"
for rel in "${CANONICAL_FILES[@]}"; do
  f="$STAGING/$rel"
  [ -f "$f" ] || die "expected producer file missing from collection: $rel"
  sha=$(sha256sum "$f" | awk '{print $1}')
  len=$(wc -c < "$f" | tr -d '[:space:]')
  printf '%s  %s  %s\n' "$sha" "$len" "$rel" >> "$STAGING/artifact-digests.txt"
done
# Defense in depth after ALL staging writes in step 4: no non-regular,
# non-directory entry (e.g. a symlink that slipped through) may exist anywhere
# in the collection.
if [ -n "$(find "$STAGING" ! -type f ! -type d -print -quit)" ]; then
  die "non-regular entry detected in staging — refusing to collect"
fi

# ── 5. Workflow log export with redaction (RC-3.3) ──
logs_zip="$STAGING/logs.zip"
http "$API_BASE/repos/$REPO/actions/runs/$RUN_ID/logs" "$logs_zip" "application/zip"
zip_ok "$logs_zip"
archive_safe "$logs_zip" || die "workflow log archive rejected before extraction (unsafe entry, special file, symlink, control character, duplicate, or size cap — see reasons above)"
mkdir "$STAGING/logs-raw"
unzip -q "$logs_zip" -d "$STAGING/logs-raw" < /dev/null \
  || die "workflow log archive for run $RUN_ID could not be extracted"
[ -n "$(find "$STAGING/logs-raw" -type f -print -quit)" ] \
  || die "workflow log archive for run $RUN_ID was empty"
rm -f "$logs_zip"
GH_TOKEN="$GH_TOKEN" python3 - "$STAGING" <<'PYEOF'
import os, re, sys, pathlib
out = pathlib.Path(sys.argv[1])
# Defense in depth. The workflow never logs the RPC URL, the CLI cannot log
# it (D1-01), and the token never appears in logs — still, every exported
# line is filtered, including the literal token value read from the
# environment (never passed via argv).
token = os.environ.get("GH_TOKEN", "")
patterns = [
    re.compile(r"https://[^\s\"'@]*:[^\s\"'@]*@"),            # credential-bearing URLs
    re.compile(r"(?i)(SNAP_RPC_URL|SNAPSHOTTER_RPC_URL|GY_REVALIDATION_RPC_URL|GH_TOKEN|GY_CLAIMS_\w*TOKEN)\s*[=:]\s*\S+"),
    re.compile(r"(?i)\b(api[_-]?key|bearer|authorization)[:= ]+.*"),
]
if token:
    patterns.append(re.compile(re.escape(token)))
def redact(line: str) -> str:
    prev = None
    while prev != line:
        prev = line
        for p in patterns:
            line = p.sub("[REDACTED]", line)
    return line
with open(out / "ci-log.txt", "w") as w:
    for f in sorted((out / "logs-raw").rglob("*")):
        if f.is_file():
            w.write(f"### {f.name} ###\n")
            for raw in f.read_text(errors="replace").splitlines():
                w.write(redact(raw) + "\n")
PYEOF
rm -rf "$STAGING/logs-raw"

# ── 6. Completion marker LAST, then ATOMIC no-replace promotion ──
{
  echo "collection-complete"
  echo "utc: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "run_id: $RUN_ID (attempt $run_attempt)"
  echo "head_sha: $head_sha (equals main tip $main_tip)"
  echo "workflow: $WORKFLOW_PATH ($WORKFLOW_NAME), event $EXPECTED_EVENT"
  echo "digests: see artifact-digests.txt (sha256  bytes  path)"
  echo "A directory without this marker is NOT a completed evidence collection."
} > "$STAGING/COLLECTION-COMPLETE.txt"

# Defense in depth (repeat after ALL extractions incl. the workflow-log
# archive): no non-regular, non-directory entry may exist anywhere in the
# collection before promotion.
if [ -n "$(find "$STAGING" ! -type f ! -type d -print -quit)" ]; then
  die "non-regular entry detected in staging before promotion — refusing"
fi

# Test seam (Finding-B regression tests): runs a shell command at the exact
# pre-promotion boundary, after the startup check has passed, so a test can
# deterministically create a colliding destination. Never set by the run-day
# flow. It cannot weaken production behavior: the no-replace rename below
# runs after it, unchanged, and a hook failure fails closed. Activation is
# announced on stderr so it is visible in run-day transcripts.
if [ -n "${GY_TEST_PRE_PROMOTE_CMD:-}" ]; then
  echo "NOTICE: test seam GY_TEST_PRE_PROMOTE_CMD is active — running the pre-promotion hook" >&2
  GY_TEST_STAGING="$STAGING" GY_TEST_OUT="$OUT" bash -c "$GY_TEST_PRE_PROMOTE_CMD" \
    || die "pre-promotion test hook failed — refusing to promote (fail-closed)"
fi

# Atomic NO-REPLACE promotion (Linux renameat2 RENAME_NOREPLACE). An ordinary
# 'mv -T' can still replace an existing EMPTY directory (TOCTOU race), so it
# is not used: if the destination exists at the moment of promotion — empty,
# nonempty, regular file, directory or symlink — the rename fails and the
# collection is discarded. If the primitive is unavailable (non-Linux,
# unknown architecture, or libc without renameat2 and no known syscall
# number), promotion FAILS CLOSED rather than falling back to a
# replace-capable operation. Staging cleanup runs via the EXIT trap.
python3 - "$STAGING" "$OUT" <<'PYEOF' || die "destination '$OUT' promotion failed (atomic no-replace) — existing destination untouched; staging discarded"
import ctypes, os, platform, sys
src, dst = os.fsencode(sys.argv[1]), os.fsencode(sys.argv[2])
if platform.system() != "Linux":
    print("atomic no-replace promotion requires Linux; refusing (fail-closed)", file=sys.stderr)
    sys.exit(2)
libc = ctypes.CDLL(None, use_errno=True)
AT_FDCWD, RENAME_NOREPLACE = -100, 1
rc = -1
if hasattr(libc, "renameat2"):
    fn = libc.renameat2
    fn.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    fn.restype = ctypes.c_int
    rc = fn(AT_FDCWD, src, AT_FDCWD, dst, RENAME_NOREPLACE)
else:
    # glibc < 2.28: direct syscall. Only well-known renameat2 numbers are
    # used; anything else fails closed.
    nr = {"x86_64": 316, "aarch64": 276}.get(platform.machine())
    if nr is None:
        print("renameat2 unavailable on this architecture; refusing (fail-closed)", file=sys.stderr)
        sys.exit(2)
    libc.syscall.restype = ctypes.c_long
    rc = libc.syscall(ctypes.c_long(nr), ctypes.c_long(AT_FDCWD), ctypes.c_char_p(src),
                      ctypes.c_long(AT_FDCWD), ctypes.c_char_p(dst), ctypes.c_long(RENAME_NOREPLACE))
if rc != 0:
    err = ctypes.get_errno()
    reason = os.strerror(err) if err else "unknown"
    print(f"renameat2 RENAME_NOREPLACE failed: errno {err} ({reason})", file=sys.stderr)
    sys.exit(1)
PYEOF
[ -f "$OUT/COLLECTION-COMPLETE.txt" ] || die "completion marker missing after promotion — treat collection as failed"

echo "Copy-out complete: $OUT"
echo "  canonical 01-producer-run contents: ${CANONICAL_FILES[*]}, workflow-metadata.json, ci-log.txt (redacted), artifact-digests.txt, COLLECTION-COMPLETE.txt"
echo "  tooling records (not template files; see docs/ops/d5-run-preparation/copyout-bundle-mapping.md):"
echo "    run.json.http, main.json.http, artifacts.json.http (raw validated API responses, kept as validation provenance)"
echo "    curl.err (curl stderr of the last HTTP request; may be empty), artifact-digests.txt, COLLECTION-COMPLETE.txt"
echo "NEXT (RC-3.4): verify claims-artifact.json sha256 == provenance artifact_sha256,"
echo "byte lengths, and sink-ledger digest == provenance sink_ledger_input_sha256."
