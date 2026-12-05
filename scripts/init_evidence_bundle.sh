#!/usr/bin/env bash
# D5 evidence-bundle skeleton initializer (run-day-checklist.md RC-1.1, Track A-1/A-2).
#
# Creates the `d5-acceptance-evidence-<run-date>/` bundle skeleton exactly per
# evidence-bundle-template.md §1, with MANIFEST.json copied from
# MANIFEST.template.json (all placeholders intact).
#
# PREPARATION ONLY: this script creates empty directories and placeholder
# notes. It does NOT create, synthesize, or stand in for any artifact —
# claims-artifact.json, its sidecars, sink-ledger.json, revalidation record,
# publication evidence, and logs must be copied in from real run records by
# the operator (RC-3.x, RC-4.x, RC-5.x). A directory initialized by this
# script contains NO acceptance evidence.
#
# Usage: scripts/init_evidence_bundle.sh [run-date]   (default: today, YYYY-MM-DD)
set -euo pipefail

DATE="${1:-$(date -u +%F)}"
BUNDLE="d5-acceptance-evidence-${DATE}"
HERE=$(cd "$(dirname "$0")" && pwd)
TPL="$HERE/../docs/ops/d5-run-preparation"

[ -f "$TPL/MANIFEST.template.json" ] || { echo "ERROR: MANIFEST.template.json not found at $TPL" >&2; exit 1; }
[ -d "$BUNDLE" ] && { echo "FAIL-CLOSED: $BUNDLE already exists — refusing to overwrite" >&2; exit 1; }

mkdir -p "$BUNDLE"/{01-producer-run,02-revalidation,03-reconciliation,04-fail-closed-demonstrations,05-publication-readback,06-review,07-owner-acceptance}

cp "$TPL/MANIFEST.template.json" "$BUNDLE/MANIFEST.json"

note() { printf '%s\n' "$2" > "$BUNDLE/$1"; }

# Notes only — never artifact stand-ins. Exact-byte artifacts are copied in
# by scripts/copy_out_run_artifacts.sh (RC-1.2/RC-3.2), never generated here.
note "01-producer-run/README.txt" \
  "TO-BE-CAPTURED-AT-RUN-TIME: claims-artifact.json, claims-artifact.sha256, claims-artifact.bytes, claims-artifact-provenance.json, sink-ledger.json (EXACT bytes of the SAME authorized run via scripts/copy_out_run_artifacts.sh, RC-3.2); ci-log.txt (secret-redacted, RC-3.3). No placeholder artifact is created."
note "02-revalidation/README.txt" \
  "TO-BE-CAPTURED-AT-RUN-TIME: claims-artifact-revalidation.json (CLI-emitted, RC-4.1), revalidation-cli-log.txt (secret-redacted, RC-4.3), provider-independence-attestation.md (completed owner record per OD-2/B-2 — see provider-independence-attestation-DRAFT.md; DRAFT is not acceptance evidence)."
note "03-reconciliation/README.txt" \
  "TO-BE-CAPTURED-AT-RUN-TIME: reconciliation-report.md (RC-4.4), custody-locker-report.md, gy-locker-screening-<run_id>.json (gy.locker-screening.v2 with RFC 8785 manifest_sha256 and complete independent-agent reviewer_attestation per GY-D5-AGENT-REVIEW-001 §5)."
note "04-fail-closed-demonstrations/README.txt" \
  "TO-BE-CAPTURED-AT-RUN-TIME: operational-cases.md (per fail-closed-demonstration-matrix.md; R-6 secret-gate re-bank at RC-3.5) and test-coverage-index.md (SUPPLEMENTARY ONLY)."
note "05-publication-readback/README.txt" \
  "OWNER-AUTHORIZATION REQUIRED (OD-6/B-7) before any capture: release-evidence.json, claims-artifact-manifest.json, stable-pointer.json, readback-report.md (RC-5.x)."
note "06-review/README.txt" \
  "POST-REVIEW ONLY: independent-review-report.md and sign-off.md per GY-D5-AGENT-REVIEW-001 §5/§6 digest workflow (never worded as a human signature)."
note "07-owner-acceptance/README.txt" \
  "OWNER-ONLY, LAST: D5-ACCEPTANCE-RECORD.md — its recorded reference becomes GY_D6_D5_ACCEPTANCE_REF only after reviewer sign-off (OD-7/B-8)."

echo "Bundle skeleton created: $BUNDLE/ (placeholders intact; no artifacts synthesized)"
