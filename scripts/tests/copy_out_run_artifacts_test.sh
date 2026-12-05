#!/usr/bin/env bash
# Test harness for scripts/copy_out_run_artifacts.sh (PR #135 remediation).
#
# Every test uses a SYNTHETIC token, a local synthetic API server
# (fake_github_api.py) and temporary directories. No production credential
# and no network egress is involved.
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

# start_case <name> <scenario>  -> sets CASE_DIR; echoes "port cwd" once ready
start_case() {
  CASE_DIR="$WORK/$1"; mkdir -p "$CASE_DIR/cwd"
  CASE_OUT="$3"
  FAKE_SCENARIO="$2" python3 "$SERVER" >"$CASE_DIR/server.log" 2>&1 &
  SERVER_PID=$!
  CASE_PORT=""
  for _ in $(seq 1 100); do
    CASE_PORT=$(sed -n 's/.*Serving on port \([0-9]*\).*/\1/p' "$CASE_DIR/server.log" 2>/dev/null | head -1)
    [ -n "$CASE_PORT" ] && return 0
    sleep 0.05
  done
  echo "FAIL $1 (harness: server did not start)"; FAIL=$((FAIL+1)); exit 1
}

stop_server() { [ -n "$SERVER_PID" ] && { kill "$SERVER_PID" 2>/dev/null; wait "$SERVER_PID" 2>/dev/null; SERVER_PID=""; }; }

# run_script [env KEY=VAL...] -- [script args...] ; sets RC, runs with bash -x
run_script() {
  local envs=() args=()
  while [ "$1" != "--" ]; do envs+=("$1"); shift; done; shift
  args=("$@")
  (
    cd "$CASE_DIR/cwd" || exit 99
    export GH_TOKEN="$TOKEN" GY_API_BASE="http://127.0.0.1:$CASE_PORT"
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
  [ -f "$out/artifact-digests.txt" ] || problems="$problems no-digests"
  [ -f "$out/ci-log.txt" ] || problems="$problems no-log"
  [ -f "$out/workflow-metadata.json" ] || problems="$problems no-metadata"
  jq -e '.copyout_verification.source_sha_equals_main_tip == true' "$out/workflow-metadata.json" >/dev/null 2>&1 || problems="$problems metadata-unverified"
  [ "$(find "$out/artifacts" -type f | wc -l)" = "3" ] || problems="$problems bad-artifact-count"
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

# ── HTTP failure handling (Finding 4) ──
for sc in http_401 http_403 http_404 http_429 http_500 redirect empty_body bad_json wrong_content_type; do
  start_case "$sc" "$sc" "01-producer-run-run-1000"; run_script -- 1000; assert_fail "$sc"
done

# ── Destination collision (Finding 2) ──
start_case dest_exists_empty good "01-producer-run-run-1000"; stop_server
mkdir "$CASE_DIR/cwd/01-producer-run-run-1000"
run_script -- 1000; assert_fail_keep dest_exists_empty "$CASE_DIR/cwd/01-producer-run-run-1000"

start_case dest_has_files good "01-producer-run-run-1000"; stop_server
mkdir -p "$CASE_DIR/cwd/01-producer-run-run-1000"; echo prior > "$CASE_DIR/cwd/01-producer-run-run-1000/old.txt"
run_script -- 1000; assert_fail_keep dest_has_files "$CASE_DIR/cwd/01-producer-run-run-1000/old.txt"

start_case prior_digest good "01-producer-run-run-1000"; stop_server
: > "$CASE_DIR/cwd/01-producer-run-run-1000.sha256"
run_script -- 1000; assert_fail prior_digest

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
  env -u GH_TOKEN GY_API_BASE="http://127.0.0.1:1" bash "$SCRIPT" 1000 >trace.out 2>trace.err </dev/null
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

# ── Config-file permissions during a live run ──
start_case perms good "01-producer-run-run-1000"
(
  cd "$CASE_DIR/cwd" || exit 99
  export GH_TOKEN="$TOKEN" GY_API_BASE="http://127.0.0.1:$CASE_PORT"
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
