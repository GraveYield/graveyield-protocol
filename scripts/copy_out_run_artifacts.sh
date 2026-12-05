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
#
# Requirements: curl, unzip, jq, python3 (for log redaction).
# The GH_TOKEN value is never echoed, logged, or written to the output.
# Redaction is best-effort: manual review of the exported log is still
# mandatory before the bundle leaves owner control (RC-3.3).
set -euo pipefail

REPO="GraveYield/graveyield-protocol"
RUN_ID="${1:?usage: copy_out_run_artifacts.sh <run_id> [output_dir]}"
OUT="${2:-01-producer-run-run-${RUN_ID}}"
API="https://api.github.com"

[ -n "${GH_TOKEN:-}" ] || { echo "ERROR: GH_TOKEN not set (read-only token is sufficient)" >&2; exit 1; }
command -v jq >/dev/null || { echo "ERROR: jq required" >&2; exit 1; }
command -v unzip >/dev/null || { echo "ERROR: unzip required" >&2; exit 1; }

auth=(-H "Authorization: Bearer ${GH_TOKEN}" -H "X-GitHub-Api-Version: 2022-11-28")

mkdir -p "$OUT/artifacts"

# ── Run record: refuse anything that is not a successful run of the producer workflow ──
run_json=$(curl -sS "${auth[@]}" "$API/repos/$REPO/actions/runs/$RUN_ID")
workflow_path=$(printf '%s' "$run_json" | jq -r '.path // empty')
conclusion=$(printf '%s' "$run_json" | jq -r '.conclusion // empty')
head_sha=$(printf '%s' "$run_json" | jq -r '.head_sha // empty')
run_attempt=$(printf '%s' "$run_json" | jq -r '.run_attempt // empty')
event=$(printf '%s' "$run_json" | jq -r '.event // empty')

[ "$workflow_path" = ".github/workflows/claims-snapshot.yml" ] \
  || { echo "FAIL-CLOSED: run $RUN_ID is not claims-snapshot.yml (path=$workflow_path)" >&2; exit 1; }
[ "$conclusion" = "success" ] \
  || { echo "FAIL-CLOSED: run $RUN_ID conclusion is '$conclusion' — refusing to copy out" >&2; exit 1; }

printf '%s\n' "$run_json" | jq '{id, run_attempt, head_sha, head_branch, event, path, conclusion, created_at, updated_at, workflow_id}' \
  > "$OUT/workflow-metadata.json"

# ── Artifact listing: require exactly the three producer artifacts ──
arts=$(curl -sS "${auth[@]}" "$API/repos/$REPO/actions/runs/$RUN_ID/artifacts")
total=$(printf '%s' "$arts" | jq '.total_count')
[ "$total" = "3" ] || { echo "FAIL-CLOSED: run $RUN_ID has $total artifacts, expected 3 — refusing" >&2; exit 1; }

for name in claims-artifact.json claims-artifact-provenance sink-ledger.json; do
  id=$(printf '%s' "$arts" | jq -r --arg n "$name" '.artifacts[] | select(.name==$n) | .id' | head -1)
  [ -n "$id" ] || { echo "FAIL-CLOSED: artifact '$name' missing on run $RUN_ID" >&2; exit 1; }
  expired=$(printf '%s' "$arts" | jq -r --arg n "$name" '.artifacts[] | select(.name==$n) | .expired')
  [ "$expired" = "false" ] || { echo "FAIL-CLOSED: artifact '$name' expired" >&2; exit 1; }
  curl -sSL "${auth[@]}" "$API/repos/$REPO/actions/artifacts/$id/zip" -o "$OUT/$name.zip"
  mkdir -p "$OUT/artifacts/$name"
  unzip -o -q "$OUT/$name.zip" -d "$OUT/artifacts/$name"
  rm -f "$OUT/$name.zip"
done

# ── Digest + byte length for every extracted file (RC-3.4 input) ──
: > "$OUT/artifact-digests.txt"
find "$OUT/artifacts" -type f | while read -r f; do
  rel=${f#"$OUT"/}
  sha=$(sha256sum "$f" | awk '{print $1}')
  len=$(wc -c < "$f" | tr -d '[:space:]')
  printf '%s  %s  %s\n' "$sha" "$len" "$rel" >> "$OUT/artifact-digests.txt"
done

# ── Workflow log export with redaction (RC-3.3) ──
log_url="$API/repos/$REPO/actions/runs/$RUN_ID/logs"
curl -sSL "${auth[@]}" "$log_url" -o "$OUT/logs.zip"
mkdir -p "$OUT/logs-raw"
# Fail loudly if the log zip is unusable — a silently empty ci-log.txt would
# hollow out RC-3.3 (independent-reviewer finding 10, 2026-12-05).
unzip -o -q "$OUT/logs.zip" -d "$OUT/logs-raw" \
  || { echo "FAIL-CLOSED: workflow log archive for run $RUN_ID could not be extracted" >&2; exit 1; }
[ -n "$(find "$OUT/logs-raw" -type f -print -quit)" ] \
  || { echo "FAIL-CLOSED: workflow log archive for run $RUN_ID was empty" >&2; exit 1; }
rm -f "$OUT/logs.zip"
python3 - "$OUT" <<'PYEOF'
import re, sys, pathlib
out = pathlib.Path(sys.argv[1])
# Redaction is defense in depth: the workflow never logs the RPC URL, and the
# token never appears in logs — still, every exported line is filtered.
patterns = [
    re.compile(r"https://[^\s\"'@]*:[^\s\"'@]*@"),            # credential-bearing URLs
    re.compile(r"(?i)(SNAP_RPC_URL|SNAPSHOTTER_RPC_URL|GY_REVALIDATION_RPC_URL|GH_TOKEN|GY_CLAIMS_\w*TOKEN)\s*[=:]\s*\S+"),
    re.compile(r"(?i)\b(api[_-]?key|bearer|authorization)[:= ]+.*"),
]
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
rm -rf "$OUT/logs-raw"

echo "Copy-out complete: $OUT"
echo "  workflow-metadata.json, artifact-digests.txt, ci-log.txt (redacted), artifacts/"
echo "NEXT (RC-3.4): verify claims-artifact.json sha256 == provenance artifact_sha256,"
echo "byte lengths, and sink-ledger digest == provenance sink_ledger_input_sha256."
