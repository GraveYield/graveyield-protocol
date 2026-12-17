#!/usr/bin/env bash
# Test harness for scripts/copy_out_run_artifacts.sh (PR #135 remediation).
#
# Every test uses a SYNTHETIC token, a local synthetic API server
# (fake_github_api.py) and temporary directories. No production credential
# and no network egress is involved.
#
# Covers: workflow-identity lock-step, HTTP error handling, archive safety
# (Findings A/D: symlink + special-file + control-character + metadata
# rejection with escaped diagnostics, on BOTH the artifact and log archive
# paths), API-endpoint pinning + test-mode gating with zero-request proofs
# (credential-exposure finding), atomic no-replace promotion via the
# ENUMERATED test-only conflict-action seam (arbitrary-execution finding),
# canonical evidence-bundle layout (Finding C), credential hygiene, and
# completion-marker behavior.
#
# Usage: scripts/tests/copy_out_run_artifacts_test.sh
set -u
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
REPO_ROOT=$(cd "$SCRIPT_DIR/../.." && pwd)
SCRIPT="$REPO_ROOT/scripts/copy_out_run_artifacts.sh"
SERVER="$SCRIPT_DIR/fake_github_api.py"
TOKEN='gh_test_token_SYNTHETIC_NOT_REAL_0123456789abcdef'
WORK=$(mktemp -d /tmp/gy-copyout-test.XXXXXXXX)
PASS=0; FAIL=0
SERVER_PID=""

cleanup_all() {
  [ -n "$SERVER_PID" ] && kill "$SERVER_PID" 2>/dev/null
  rm -rf "$WORK"
}
trap cleanup_all EXIT

cred_leftovers() { find "${TMPDIR:-/tmp}" -maxdepth 1 -name 'gy-copyout-cred.*' 2>/dev/null | wc -l; }

# start_case <name> <scenario> <out> [bind_host] [extra_server_env]
#   -> sets CASE_DIR, CASE_OUT, CASE_PORT, CASE_API_HOSTPORT
# bind_host may be "::1" to exercise the IPv6 loopback-literal path.
start_case() {
  local name="$1" scenario="$2" out="$3" bind="${4:-127.0.0.1}" preenv="${5:-}"
  CASE_DIR="$WORK/$name"; mkdir -p "$CASE_DIR/cwd"
  CASE_OUT="$out"
  env FAKE_SCENARIO="$scenario" $preenv FAKE_BIND_HOST="$bind" python3 "$SERVER" >"$CASE_DIR/server.log" 2>&1 &
  SERVER_PID=$!
  CASE_PORT=""
  for _ in $(seq 1 100); do
    CASE_PORT=$(sed -n 's/.*Serving on port \([0-9]*\).*/\1/p' "$CASE_DIR/server.log" 2>/dev/null | head -1)
    [ -n "$CASE_PORT" ] && break
    sleep 0.05
  done
  [ -n "$CASE_PORT" ] || { echo "FAIL $name (harness: server did not start)"; FAIL=$((FAIL+1)); exit 1; }
  if [ "$bind" = "::1" ]; then CASE_API_HOSTPORT="[::1]:$CASE_PORT"; else CASE_API_HOSTPORT="127.0.0.1:$CASE_PORT"; fi
}

stop_server() { [ -n "$SERVER_PID" ] && { kill "$SERVER_PID" 2>/dev/null; wait "$SERVER_PID" 2>/dev/null; SERVER_PID=""; }; }

# run_script [env KEY=VAL...] -- [script args...] ; sets RC; runs in explicit
# TEST MODE (GY_TEST_MODE=1) against the case's local loopback server.
run_script() {
  local envs=() args=()
  while [ "$1" != "--" ]; do envs+=("$1"); shift; done; shift
  args=("$@")
  (
    cd "$CASE_DIR/cwd" || exit 99
    export GH_TOKEN="$TOKEN" GY_TEST_MODE=1 GY_TEST_API_BASE="http://$CASE_API_HOSTPORT"
    local e
    for e in "${envs[@]}"; do export "${e%%=*}=${e#*=}"; done
    bash -x "$SCRIPT" "${args[@]}" >trace.out 2>trace.err </dev/null
  )
  RC=$?
}

# run_script_prod [env KEY=VAL...] -- [script args...] ; sets RC; runs in
# PRODUCTION mode (no GY_TEST_MODE). The endpoint is hardcoded to
# https://api.github.com, so any case that must actually make requests is
# unreachable here — production runs in this harness must fail at the gate
# BEFORE any network traffic.
run_script_prod() {
  local envs=() args=()
  while [ "$1" != "--" ]; do envs+=("$1"); shift; done; shift
  args=("$@")
  (
    cd "$CASE_DIR/cwd" || exit 99
    export GH_TOKEN="$TOKEN"
    local e
    for e in "${envs[@]}"; do export "${e%%=*}=${e#*=}"; done
    bash -x "$SCRIPT" "${args[@]}" >trace.out 2>trace.err </dev/null
  )
  RC=$?
}

# assert_ok <name>
assert_ok() {
  local name="$1" out="$CASE_DIR/cwd/$CASE_OUT" problems=""
  [ "$RC" = "0" ] || problems="$problems exit=$RC(want 0)"
  [ -f "$out/COLLECTION-COMPLETE.txt" ] || problems="$problems no-marker"
  # Canonical 01-producer-run layout (Finding C): the five producer files
  # land at the top level of the collection with their exact bytes.
  local f
  for f in claims-artifact.json claims-artifact.sha256 claims-artifact.bytes \
           claims-artifact-provenance.json sink-ledger.json workflow-metadata.json \
           ci-log.txt artifact-digests.txt COLLECTION-COMPLETE.txt; do
    [ -f "$out/$f" ] || problems="$problems missing:$f"
  done
  [ ! -e "$out/artifacts" ] || problems="$problems nested-artifacts-dir"
  [ "$(wc -l < "$out/artifact-digests.txt")" = "5" ] || problems="$problems digest-count"
  # Tooling records promoted with the collection (documented in
  # copyout-bundle-mapping.md §2): raw validated API responses + curl stderr.
  for f in run.json.http main.json.http artifacts.json.http curl.err; do
    [ -f "$out/$f" ] || problems="$problems missing-tooling:$f"
  done
  jq -e '.copyout_verification.source_sha_equals_main_tip == true' "$out/workflow-metadata.json" >/dev/null 2>&1 || problems="$problems metadata-unverified"
  grep -rqF "$TOKEN" "$out" 2>/dev/null && problems="$problems TOKEN-IN-OUTPUT"
  grep -qF "$TOKEN" "$CASE_DIR/cwd/trace.out" "$CASE_DIR/cwd/trace.err" 2>/dev/null && problems="$problems TOKEN-IN-TRACE"
  [ "$(find "$out" -name '*.staging.*' | wc -l)" = "0" ] || problems="$problems staging-left"
  [ "$(cred_leftovers)" = "0" ] || problems="$problems credtemp-left($(cred_leftovers))"
  report "$name" "$problems"
}

# assert_fail <name>
assert_fail() {
  local name="$1" out="$CASE_DIR/cwd/$CASE_OUT" problems=""
  [ "$RC" != "0" ] || problems="$problems exit=0(want nonzero)"
  [ ! -e "$out" ] || problems="$problems destination-created-despite-failure"
  # A rejected collection must leave no promoted destination or partial
  # evidence: no staging directory may survive the EXIT trap.
  [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ] || problems="$problems staging-left"
  grep -qF "$TOKEN" "$CASE_DIR/cwd/trace.out" "$CASE_DIR/cwd/trace.err" 2>/dev/null && problems="$problems TOKEN-IN-TRACE"
  grep -qF "$TOKEN" "$CASE_DIR/cwd/trace.err" 2>/dev/null && problems="$problems TOKEN-IN-STDERR"
  [ "$(cred_leftovers)" = "0" ] || problems="$problems credtemp-left($(cred_leftovers))"
  report "$name" "$problems"
}

# assert_fail_nodelete <name> <must-exist-path> — failure case that must leave an existing destination untouched
assert_fail_keep() {
  local name="$1" keep="$2" problems=""
  [ "$RC" != "0" ] || problems="$problems exit=0(want nonzero)"
  [ -e "$keep" ] || problems="$problems preexisting-evidence-destroyed"
  [ "$(cred_leftovers)" = "0" ] || problems="$problems credtemp-left($(cred_leftovers))"
  report "$name" "$problems"
}

report() {
  if [ -z "$2" ]; then echo "PASS $1"; PASS=$((PASS+1)); else echo "FAIL $1:$2"; FAIL=$((FAIL+1)); fi
}

# ── Happy path ──
start_case good good "01-producer-run-run-1000"; run_script -- 1000; assert_ok good

# ── Archive entry-type + control-character validation (Findings A/D) ──
for sc in symlink_zip symlink_desc_zip fifo_zip chardev_zip no_mode_zip dos_mode_zip missing_inner_zip extra_inner_zip; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done

# Ordinary regular files + directory entries must still be accepted (artifact path).
start_case art_dirs_ok art_dirs_ok "01-producer-run-run-1000"; run_script -- 1000; assert_ok art_dirs_ok

# The same unsafe archive classes on the WORKFLOW-LOG archive path.
for sc in log_symlink_zip log_fifo_zip log_ctl_char_zip log_no_mode_zip; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done
start_case log_dirs_ok log_dirs_ok "01-producer-run-run-1000"; run_script -- 1000; assert_ok log_dirs_ok

# ── Safe diagnostics for control-character entry names (Finding D) ──
# The diagnostic must contain an ESCAPED rendering of the name and must NOT
# contain the raw control bytes (which could inject terminal sequences or
# forge log lines).
start_case ctl_diag ctl_char_zip "01-producer-run-run-1000"; run_script -- 1000; assert_fail ctl_diag
python3 - "$CASE_DIR/cwd/trace.err" <<'PYEOF' && { echo "PASS ctl_diag_escaped"; PASS=$((PASS+1)); } || { echo "FAIL ctl_diag_escaped"; FAIL=$((FAIL+1)); }
import sys
data = open(sys.argv[1], "rb").read()
sys.exit(0 if (b"bad\nname.txt" not in data) and (b"bad\\nname.txt" in data) else 1)
PYEOF
start_case tab_diag tab_char_zip "01-producer-run-run-1000"; run_script -- 1000; assert_fail tab_diag
python3 - "$CASE_DIR/cwd/trace.err" <<'PYEOF' && { echo "PASS tab_diag_escaped"; PASS=$((PASS+1)); } || { echo "FAIL tab_diag_escaped"; FAIL=$((FAIL+1)); }
import sys
data = open(sys.argv[1], "rb").read()
sys.exit(0 if (b"bad\tname.txt" not in data) and (b"bad\\tname.txt" in data) else 1)
PYEOF

# ── Workflow identity / metadata (Finding 3) ──
for sc in wrong_branch wrong_event wrong_path wrong_name wrong_repo failed_run missing_metadata bad_head_sha wrong_tip; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done
start_case pinned_sha_ok good "01-producer-run-run-1000"
run_script "GY_EXPECTED_COMMIT=e5e50aa0bb11cc22dd33ee44ff5566778899aabb" -- 1000
assert_ok pinned_sha_ok
start_case pinned_sha_wrong good "01-producer-run-run-1000"
run_script "GY_EXPECTED_COMMIT=1111111111111111111111111111111111111111" -- 1000
assert_fail pinned_sha_wrong

# ── Artifact-set validation ──
for sc in two_artifacts expired_artifact foreign_run_artifact traversal_zip dup_entry_zip corrupt_zip; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done

# ── 302 redirect Authorization-stripping (Track 1B) ──
# Artifacts + logs return HTTP 302 to pre-signed loopback URLs; the target
# rejects any request carrying an Authorization header with HTTP 400.
start_case zip_redirect_ok zip_redirect_ok "01-producer-run-run-1000"
run_script -- 1000
assert_ok zip_redirect_ok
# Verify production-mode redirect host allowlist directly (tight Azure Blob
# regex + GitHub download suffixes; rejects arbitrary *.blob.core.windows.net,
# http downgrade, quotes/backslashes, IP literals, and non-443 ports).
python3 - "$SCRIPT" <<'PYEOF' && { echo "PASS zip_redirect_prod_allowlist"; PASS=$((PASS+1)); } || { echo "FAIL zip_redirect_prod_allowlist"; FAIL=$((FAIL+1)); }
import os, re, subprocess, sys, tempfile

src = open(sys.argv[1]).read()
m = re.search(r"extract_and_validate_redirect_url\(\) \{.*?^PYEOF\n\}", src, re.S | re.M)
assert m, "extract_and_validate_redirect_url not found"
fn_body = m.group(0)

def check(hdr_text, expect_ok):
    with tempfile.NamedTemporaryFile("wb", delete=False) as tf:
        tf.write(hdr_text.encode("latin-1"))
        path = tf.name
    try:
        env = {"PATH": os.environ.get("PATH", ""), "GY_TEST_MODE": ""}
        r = subprocess.run(
            ["bash", "-c", fn_body + '\nextract_and_validate_redirect_url "$1"', "_", path],
            env=env, capture_output=True, text=True,
        )
        ok = (r.returncode == 0)
        if ok != expect_ok:
            print(f"MISMATCH for {hdr_text!r}: got ok={ok}, want {expect_ok}, stderr={r.stderr!r}", file=sys.stderr)
            sys.exit(1)
    finally:
        os.unlink(path)

# Allowed production targets (including RFC 9110 no-space after colon)
check("HTTP/2 302\r\nlocation:https://pipelinesghubeus1.actions.githubusercontent.com/art.zip?sig=abc\r\n\r\n", True)
check("HTTP/2 302\r\nLocation: https://productionresultssa12.blob.core.windows.net/actions-results/a.zip?sv=1\r\n\r\n", True)
check("HTTP/2 302\r\nLocation: https://release.objects.githubusercontent.com/f.zip\r\n\r\n", True)

# Rejected production targets
check("HTTP/2 302\r\nLocation: https://attacker.blob.core.windows.net/evil.zip\r\n\r\n", False)
check("HTTP/2 302\r\nLocation: http://pipelinesghubeus1.actions.githubusercontent.com/art.zip\r\n\r\n", False)
check("HTTP/2 302\r\nLocation: https://pipelinesghubeus1.actions.githubusercontent.com:8443/art.zip\r\n\r\n", False)
check("HTTP/2 302\r\nLocation: https://127.0.0.1/art.zip\r\n\r\n", False)
check('HTTP/2 302\r\nLocation: https://pipelinesghubeus1.actions.githubusercontent.com/a"b.zip\r\n\r\n', False)
check("HTTP/2 302\r\nLocation: https://pipelinesghubeus1.actions.githubusercontent.com/a.zip\r\nLocation: https://pipelinesghubeus1.actions.githubusercontent.com/b.zip\r\n\r\n", False)
PYEOF

for sc in zip_redirect_double_hop zip_redirect_bad_host zip_redirect_missing_location zip_redirect_control_char; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done

# ── HTTP failure handling (Finding 4) ──
for sc in http_401 http_403 http_404 http_429 http_500 redirect empty_body bad_json wrong_content_type; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done

# ══ API endpoint pinning + test-mode gate (credential-exposure finding) ══
# The production endpoint is hardcoded to https://api.github.com. Test-only
# overrides exist ONLY under explicit GY_TEST_MODE=1, are validated to a
# loopback IP literal BEFORE any credential is written or any request is
# made, and every rejection below is proven with a local request-logging
# server: the log stays EMPTY, proving zero requests and zero token
# transmission (not just a nonzero exit code).

# ep_gate <name> <production-mode env assignment> [injected marker path]
# Production mode must REJECT any test-only control, fail closed, and make
# ZERO requests (the blackhole+logger server sees nothing) and write no
# credential config.
ep_gate() {
  local name="$1" control="$2" marker="${3:-}" problems="" logf
  logf="$WORK/$name.req.log"
  start_case "$name" blackhole "01-producer-run-run-1000" 127.0.0.1 "FAKE_LOG_FILE=$logf"
  control="${control//@PORT@/$CASE_PORT}"
  run_script_prod "$control" -- 1000
  [ "$RC" != "0" ] || problems="$problems exit=0(want nonzero)"
  [ ! -e "$CASE_DIR/cwd/01-producer-run-run-1000" ] || problems="$problems destination-created"
  [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ] || problems="$problems staging-left"
  [ "$(cred_leftovers)" = "0" ] || problems="$problems credtemp-left"
  grep -q "FAIL-CLOSED" "$CASE_DIR/cwd/trace.err" 2>/dev/null || problems="$problems no-diagnostic"
  grep -qF "$TOKEN" "$CASE_DIR/cwd/trace.err" 2>/dev/null && problems="$problems TOKEN-IN-STDERR"
  [ -s "$logf" ] && problems="$problems REQUEST-WAS-MADE(log nonempty)"
  if [ -n "$marker" ] && [ -e "$CASE_DIR/cwd/$marker" ]; then problems="$problems marker-executed($marker)"; fi
  stop_server
  report "$name" "$problems"
}

ep_gate ep_prod_rejects_test_api_base "GY_TEST_API_BASE=http://127.0.0.1:@PORT@"
ep_gate ep_prod_rejects_test_mode_on "GY_TEST_MODE=1"
ep_gate ep_prod_rejects_test_mode_badval "GY_TEST_MODE=yes"
ep_gate ep_prod_rejects_conflict_act "GY_TEST_CONFLICT_ACT=mkdir_dest"
ep_gate ep_prod_rejects_conflict_inject "GY_TEST_CONFLICT_ACT=mkdir_dest && touch ./injected-marker" "injected-marker"
ep_gate ep_prod_rejects_legacy_cmd "GY_TEST_PRE_PROMOTE_CMD=touch ./legacy-marker" "legacy-marker"
ep_gate ep_prod_rejects_legacy_api_base "GY_API_BASE=http://127.0.0.1:@PORT@"

# Test mode still refuses the removed legacy endpoint override (every mode).
start_case ep_test_legacy_api_base good "01-producer-run-run-1000"
run_script "GY_API_BASE=http://127.0.0.1:$CASE_PORT" -- 1000
assert_fail ep_test_legacy_api_base

# Test mode requires an explicit GY_TEST_API_BASE.
start_case ep_test_requires_base good "01-producer-run-run-1000"
run_script "GY_TEST_API_BASE=" -- 1000
assert_fail ep_test_requires_base

# ep_reject <name> <url> <log|stderr> — in TEST mode, GY_TEST_API_BASE must be
# REJECTED before any request. prove=log: the URL points exactly at a local
# blackhole request-logging server; the log must be EMPTY (zero requests,
# zero token transmission). prove=stderr: the host/scheme is not locally
# interceptable, so the endpoint-rejection diagnostic on stderr is the
# evidence (the gate still runs before any credential write or request).
ep_reject() {
  local name="$1" url="$2" prove="$3" problems="" logf
  logf="$WORK/$name.req.log"
  start_case "$name" blackhole "01-producer-run-run-1000" 127.0.0.1 "FAKE_LOG_FILE=$logf"
  url="${url//@PORT@/$CASE_PORT}"
  run_script "GY_TEST_API_BASE=$url" -- 1000
  [ "$RC" != "0" ] || problems="$problems exit=0(want nonzero)"
  [ ! -e "$CASE_DIR/cwd/01-producer-run-run-1000" ] || problems="$problems destination-created"
  [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ] || problems="$problems staging-left"
  [ "$(cred_leftovers)" = "0" ] || problems="$problems credtemp-left"
  grep -qF "$TOKEN" "$CASE_DIR/cwd/trace.err" 2>/dev/null && problems="$problems TOKEN-IN-STDERR"
  grep -q "GY_TEST_API_BASE rejected" "$CASE_DIR/cwd/trace.err" 2>/dev/null || problems="$problems no-endpoint-diagnostic"
  if [ "$prove" = "log" ] && [ -s "$logf" ]; then problems="$problems REQUEST-WAS-MADE(log nonempty)"; fi
  stop_server
  report "$name" "$problems"
}

# non-loopback IP literals (IPv4 + IPv6)
ep_reject ep_host_nonloopback_v4  "http://10.9.8.7/"                                   stderr
ep_reject ep_host_nonloopback_v6  "http://[fd00::1]/"                                  stderr
# hostnames are never accepted (DNS is never consulted)
ep_reject ep_host_localhost       "http://localhost:@PORT@/"                           stderr
ep_reject ep_host_suffix_trick    "http://127.0.0.1.evil.example:@PORT@/"              stderr
# unexpected schemes
ep_reject ep_scheme_https         "https://127.0.0.1:@PORT@/"                          stderr
ep_reject ep_scheme_ftp           "ftp://127.0.0.1:@PORT@/"                            stderr
# userinfo / path / query / fragment / port — each points exactly at the
# local logger, so an EMPTY log proves no request was ever made
ep_reject ep_url_userinfo         "http://user:pass@127.0.0.1:@PORT@/"                 log
ep_reject ep_url_path             "http://127.0.0.1:@PORT@/api"                        log
ep_reject ep_url_query            "http://127.0.0.1:@PORT@/?x=1"                       log
ep_reject ep_url_fragment         "http://127.0.0.1:@PORT@/#frag"                      log
ep_reject ep_port_443             "http://127.0.0.1:443/"                              stderr
ep_reject ep_port_0               "http://127.0.0.1:0/"                                stderr
ep_reject ep_port_nonnumeric      "http://127.0.0.1:notaport/"                         stderr
# IPv4-mapped IPv6 and non-dotted IPv4 spellings fail closed
ep_reject ep_v4_mapped_v6         "http://[::ffff:127.0.0.1]:@PORT@/"                  stderr
ep_reject ep_v4_decimal_host      "http://2130706433/"                                 stderr
ep_reject ep_v4_leading_zeros     "http://0177.0.0.1:@PORT@/"                          stderr
# IPv6 zone IDs and raw control/whitespace/non-ASCII characters (parser and
# curl must never disagree about the URL)
ep_reject ep_v6_zone_id           "http://[::1%25eth0]:@PORT@/"                        stderr
ep_reject ep_url_trailing_space   "http://127.0.0.1:@PORT@/ "                          log
ep_reject ep_url_ctl_char         "$(printf 'http://127.0.0.1:@PORT@/\x01x')"          log

# Valid loopback IPv6 literal IS accepted end-to-end (fake server on ::1).
start_case ep_v6_ok good "01-producer-run-run-1000" "::1"
run_script -- 1000
assert_ok ep_v6_ok

# ══ Destination collision at startup (existing protections) ══
start_case dest_exists_empty good "01-producer-run-run-1000"; stop_server
mkdir "$CASE_DIR/cwd/01-producer-run-run-1000"
run_script -- 1000; assert_fail_keep dest_exists_empty "$CASE_DIR/cwd/01-producer-run-run-1000"

start_case dest_has_files good "01-producer-run-run-1000"; stop_server
mkdir -p "$CASE_DIR/cwd/01-producer-run-run-1000"; echo prior > "$CASE_DIR/cwd/01-producer-run-run-1000/old.txt"
run_script -- 1000; assert_fail_keep dest_has_files "$CASE_DIR/cwd/01-producer-run-run-1000/old.txt"

# A destination that is a (broken) symlink is refused at startup and never
# followed or replaced.
start_case dest_broken_symlink good "01-producer-run-run-1000"; stop_server
ln -s /nonexistent-target "$CASE_DIR/cwd/01-producer-run-run-1000"
run_script -- 1000
if [ "$RC" != "0" ] && [ -L "$CASE_DIR/cwd/01-producer-run-run-1000" ] \
   && [ "$(readlink "$CASE_DIR/cwd/01-producer-run-run-1000")" = "/nonexistent-target" ] \
   && [ "$(cred_leftovers)" = "0" ]; then
  echo "PASS dest_broken_symlink"; PASS=$((PASS+1))
else
  echo "FAIL dest_broken_symlink"; FAIL=$((FAIL+1))
fi

start_case prior_digest good "01-producer-run-run-1000"; stop_server
: > "$CASE_DIR/cwd/01-producer-run-run-1000.sha256"
run_script -- 1000; assert_fail prior_digest

# ══ Atomic no-replace promotion (arbitrary-execution finding): ══
# deterministic collisions via the ENUMERATED test-only conflict-action seam.
# GY_TEST_CONFLICT_ACT accepts only the four enumerated actions; the helper
# runs under `env -i` with a PATH-only allowlist environment — it does NOT
# inherit GH_TOKEN (the parent exports GH_TOKEN in every case below, so each
# collision reaching the destination is simultaneously PROOF that the helper
# never saw the token: the helper self-check aborts if credential-like
# material appears in its environment).

# collision: an empty directory appears right before promotion
start_case collide_empty_dir good "01-producer-run-run-1000"
run_script 'GY_TEST_CONFLICT_ACT=mkdir_dest' -- 1000
COL="$CASE_DIR/cwd/01-producer-run-run-1000"
if [ "$RC" != "0" ] && [ -d "$COL" ] && [ -z "$(ls -A "$COL")" ] \
   && [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ] \
   && [ "$(cred_leftovers)" = "0" ]; then
  echo "PASS collide_empty_dir"; PASS=$((PASS+1))
else
  echo "FAIL collide_empty_dir"; FAIL=$((FAIL+1))
fi

# collision: a nonempty directory with a sentinel file appears; sentinel
# bytes must survive exactly; no marker may be placed inside it.
start_case collide_nonempty good "01-producer-run-run-1000"
run_script 'GY_TEST_CONFLICT_ACT=mkdir_dest_sentinel' -- 1000
COL="$CASE_DIR/cwd/01-producer-run-run-1000"
if [ "$RC" != "0" ] && [ -d "$COL" ] \
   && [ "$(ls -A "$COL")" = "sentinel.txt" ] \
   && [ "$(cat "$COL/sentinel.txt")" = "SENTINEL-XYZ" ] \
   && [ ! -e "$COL/COLLECTION-COMPLETE.txt" ] \
   && [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ]; then
  echo "PASS collide_nonempty"; PASS=$((PASS+1))
else
  echo "FAIL collide_nonempty"; FAIL=$((FAIL+1))
fi

# collision: an existing REGULAR FILE at the destination path
start_case collide_regular_file good "01-producer-run-run-1000"
run_script 'GY_TEST_CONFLICT_ACT=file_dest' -- 1000
COL="$CASE_DIR/cwd/01-producer-run-run-1000"
if [ "$RC" != "0" ] && [ -f "$COL" ] && [ "$(cat "$COL")" = "filebytes" ] \
   && [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ]; then
  echo "PASS collide_regular_file"; PASS=$((PASS+1))
else
  echo "FAIL collide_regular_file"; FAIL=$((FAIL+1))
fi

# collision: an existing SYMLINK at the destination path
start_case collide_symlink good "01-producer-run-run-1000"
run_script 'GY_TEST_CONFLICT_ACT=symlink_dest' -- 1000
COL="$CASE_DIR/cwd/01-producer-run-run-1000"
if [ "$RC" != "0" ] && [ -L "$COL" ] && [ "$(readlink "$COL")" = "/nonexistent-target" ] \
   && [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ]; then
  echo "PASS collide_symlink"; PASS=$((PASS+1))
else
  echo "FAIL collide_symlink"; FAIL=$((FAIL+1))
fi

# unknown/invalid action fails closed: no destination is created at all and
# the staging directory is discarded (helper failure aborts promotion)
start_case conflict_unknown_fails_closed good "01-producer-run-run-1000"
run_script 'GY_TEST_CONFLICT_ACT=not_a_real_action' -- 1000
COL="$CASE_DIR/cwd/01-producer-run-run-1000"
if [ "$RC" != "0" ] && [ ! -e "$COL" ] \
   && [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ] \
   && grep -q "unknown test-only conflict action" "$CASE_DIR/cwd/trace.err"; then
  echo "PASS conflict_unknown_fails_closed"; PASS=$((PASS+1))
else
  echo "FAIL conflict_unknown_fails_closed"; FAIL=$((FAIL+1))
fi

# shell text is NEVER executed: injected command substitution, metacharacters
# and command chains in the action value must be rejected AND the injected
# marker file must provably never be created.
conflict_inject() {  # <case-suffix> <injected action value>
  local name="conflict_inject_$1" val="$2" problems=""
  start_case "$name" good "01-producer-run-run-1000"
  run_script "GY_TEST_CONFLICT_ACT=$val" -- 1000
  [ "$RC" != "0" ] || problems="$problems exit=0(want nonzero)"
  [ ! -e "$CASE_DIR/cwd/01-producer-run-run-1000" ] || problems="$problems destination-created"
  [ ! -e "$CASE_DIR/cwd/injected-marker" ] || problems="$problems INJECTED-COMMAND-EXECUTED"
  [ "$(find "$CASE_DIR/cwd" -maxdepth 1 -name '*.staging.*' | wc -l)" = "0" ] || problems="$problems staging-left"
  grep -q "FAIL-CLOSED" "$CASE_DIR/cwd/trace.err" 2>/dev/null || problems="$problems no-diagnostic"
  grep -qF "$TOKEN" "$CASE_DIR/cwd/trace.err" 2>/dev/null && problems="$problems TOKEN-IN-STDERR"
  stop_server
  report "$name" "$problems"
}
conflict_inject chain_and    'mkdir_dest && touch ./injected-marker'
conflict_inject chain_semi   'mkdir_dest; touch ./injected-marker'
conflict_inject cmdsubst     '$(touch ./injected-marker)'
conflict_inject backtick     '`touch ./injected-marker`'
conflict_inject pipe         'mkdir_dest | touch ./injected-marker'
conflict_inject redirect     'mkdir_dest > ./injected-marker'
conflict_inject unknown_then 'not_an_action && touch ./injected-marker'

# the REMOVED legacy seam (GY_TEST_PRE_PROMOTE_CMD) is inert: setting it has
# no effect anywhere — the run completes normally and the injected command
# was never executed.
start_case old_seam_inert good "01-producer-run-run-1000"
run_script 'GY_TEST_PRE_PROMOTE_CMD=touch ./old-seam-marker' -- 1000
assert_ok old_seam_inert
if [ ! -e "$CASE_DIR/cwd/old-seam-marker" ]; then
  echo "PASS old_seam_inert_no_marker"; PASS=$((PASS+1))
else
  echo "FAIL old_seam_inert_no_marker (legacy seam executed!)"; FAIL=$((FAIL+1))
fi

# ── Second collection cannot overwrite or mix the first ──
start_case no_remix good "01-producer-run-run-1000"
run_script -- 1000
assert_ok no_remix_first_run
before=$(sha256sum "$CASE_DIR/cwd/01-producer-run-run-1000/artifact-digests.txt" | cut -d' ' -f1)
run_script -- 1000
assert_fail_keep no_remix_second_run "$CASE_DIR/cwd/01-producer-run-run-1000"
after=$(sha256sum "$CASE_DIR/cwd/01-producer-run-run-1000/artifact-digests.txt" | cut -d' ' -f1)
[ "$before" = "$after" ] && { echo "PASS no_remix_unchanged"; PASS=$((PASS+1)); } || { echo "FAIL no_remix_unchanged"; FAIL=$((FAIL+1)); }
stop_server

# ── Missing token / non-numeric run id ──
start_case no_token good "01-producer-run-run-1000"; stop_server
(
  cd "$CASE_DIR/cwd" || exit 99
  env -u GH_TOKEN GY_TEST_MODE=1 GY_TEST_API_BASE="http://127.0.0.1:1" bash "$SCRIPT" 1000 >trace.out 2>trace.err </dev/null
)
RC=$?; assert_fail missing_token

start_case bad_run_id good "01-producer-run-run-1000"; stop_server
run_script -- "not-numeric"; assert_fail bad_run_id

# ── Redaction: token value scrubbed from exported log; benign lines kept ──
LOG="$WORK/good/cwd/01-producer-run-run-1000/ci-log.txt"
if [ -f "$LOG" ] && ! grep -qF "$TOKEN" "$LOG" && grep -q "\[REDACTED\]" "$LOG" && grep -q "GET pool ok" "$LOG"; then
  echo "PASS log_redaction"; PASS=$((PASS+1))
else
  echo "FAIL log_redaction"; FAIL=$((FAIL+1))
fi

# ── Trace is suppressed: bash -x output must not contain post-set+x lines ──
TR="$WORK/good/cwd/trace.err"
if [ -f "$TR" ] && ! grep -qF "$TOKEN" "$TR"; then
  echo "PASS trace_suppressed"; PASS=$((PASS+1))
else
  echo "FAIL trace_suppressed"; FAIL=$((FAIL+1))
fi

# ── Static check: no curl -H/-u/--header/--user anywhere in the script ──
if ! grep -nE 'curl [^|]*(-H |--header|-u |--user)' "$SCRIPT" >/dev/null \
   && grep -q -- '--config "\$CURLCFG"' "$SCRIPT"; then
  echo "PASS credential_via_curl_config"; PASS=$((PASS+1))
else
  echo "FAIL credential_via_curl_config"; FAIL=$((FAIL+1))
fi

# ── Static check: endpoint pinning, TLS on, arbitrary-execution seam gone,
#    helper allowlist environment ──
python3 - "$SCRIPT" <<'PYEOF' && { echo "PASS static_endpoint_and_seam_hardening"; PASS=$((PASS+1)); } || { echo "FAIL static_endpoint_and_seam_hardening"; FAIL=$((FAIL+1)); }
import re, sys
src = open(sys.argv[1]).read()
problems = []
if 'PROD_API_BASE="https://api.github.com"' not in src:
    problems.append("production endpoint is not hardcoded to https://api.github.com")
if re.search(r'API_BASE="\$\{GY_API_BASE', src):
    problems.append("GY_API_BASE default-expansion still present")
if "GY_TEST_API_BASE:-https" in src or "${GY_TEST_API_BASE:-https" in src:
    problems.append("test endpoint must not act as a production default")
for pat in ("--insecure", "curl -k ", "GIT_SSL_NO_VERIFY", "SSL_CERT_FILE", "SSL_CERT_DIR", "CURL_CA_BUNDLE"):
    if pat in src:
        problems.append(f"TLS-weakening pattern present: {pat}")
# validation must precede the credential-config write and any request
gate = src.find("API endpoint pinning + test-mode gate")
cfgw = src.find("printf 'header")
if not (0 < gate < cfgw):
    problems.append("endpoint gate does not precede the credential config write")
# the arbitrary-execution seam is gone (no bash -c anywhere, no hook plumbing)
if "bash -c" in src:
    problems.append("'bash -c' still present (arbitrary execution primitive)")
if "GY_TEST_STAGING" in src:
    problems.append("GY_TEST_STAGING still present")
# conflict helper: allowlist env, enumerated actions, no token via argv/env
if 'env -i PATH="$PATH" python3' not in src:
    problems.append("conflict helper does not use an env -i allowlist environment")
m = re.search(r"# Test-only conflict-action seam.*?^PYEOF$", src, re.S | re.M)
if not m:
    problems.append("conflict helper region not found")
else:
    helper = m.group(0)
    if re.search(r"\$\{?GH_TOKEN", helper):
        problems.append("helper expands GH_TOKEN (token could reach argv)")
    gh_lines = [l for l in helper.splitlines()
                if "GH_TOKEN" in l and not l.strip().startswith("#")]
    if len(gh_lines) != 1 or 'k == "GH_TOKEN"' not in gh_lines[0]:
        problems.append("GH_TOKEN must appear in the helper only inside the env-isolation assertion")
    for act in ("mkdir_dest", "mkdir_dest_sentinel", "file_dest", "symlink_dest"):
        if f'act == "{act}"' not in helper:
            problems.append(f"missing enumerated conflict action: {act}")
if problems:
    print("\n".join(problems), file=sys.stderr)
    sys.exit(1)
PYEOF

# ── Config-file permissions during a live run ──
start_case perms good "01-producer-run-run-1000"
(
  cd "$CASE_DIR/cwd" || exit 99
  export GH_TOKEN="$TOKEN" GY_TEST_MODE=1 GY_TEST_API_BASE="http://$CASE_API_HOSTPORT"
  # while the script sleeps? No sleep hook — instead: run a tiny concurrent probe
  # loop checking perms of any gy-copyout-cred dir while the script runs.
  (
    for _ in $(seq 1 2000); do
      d=$(find "${TMPDIR:-/tmp}" -maxdepth 1 -name 'gy-copyout-cred.*' -print -quit 2>/dev/null)
      if [ -n "$d" ]; then
        st=$(stat -c '%a' "$d"); f=$(stat -c '%a' "$d/curl.cfg" 2>/dev/null)
        echo "$st $f" > "$CASE_DIR/perms.observed"
        exit 0
      fi
      sleep 0.01
    done
  ) &
  probe=$!
  bash "$SCRIPT" 1000 >/dev/null 2>&1
  echo $? > "$CASE_DIR/rc"
  wait $probe 2>/dev/null
)
RC=$(cat "$CASE_DIR/rc")
assert_ok perms
if [ -f "$CASE_DIR/perms.observed" ]; then
  read -r dperm fperm < "$CASE_DIR/perms.observed"
  [ "$dperm" = "700" ] && [ "$fperm" = "600" ] && { echo "PASS cred_file_permissions"; PASS=$((PASS+1)); } \
    || { echo "FAIL cred_file_permissions (dir=$dperm file=$fperm)"; FAIL=$((FAIL+1)); }
else
  echo "FAIL cred_file_permissions (probe never observed the credential dir — script too fast; not a script bug)"; FAIL=$((FAIL+1))
fi

echo
echo "RESULT: PASS=$PASS FAIL=$FAIL"
[ "$FAIL" = "0" ]
