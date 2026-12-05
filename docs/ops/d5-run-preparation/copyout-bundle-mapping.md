# Copy-out output → canonical D5 evidence-bundle mapping

- **Version:** 1.0.0 (documentation only; nothing operational is executed by this document).
- **Applies to:** `scripts/copy_out_run_artifacts.sh` as of PR #135 (post Finding-A–D remediation).
- **Canonical layout source of truth:** `docs/ops/d5-run-preparation/evidence-bundle-template.md` §1 (`d5-acceptance-evidence-<run-date>/01-producer-run/`).

## 1. What changed (Finding C disposition)

Before this remediation, the copy-out script extracted the three producer
archives into `artifacts/<artifact-name>/…` subdirectories, so every file
needed manual renaming/placement into `01-producer-run/`.

The copy-out output is now **directly compatible** with the canonical bundle
layout. The producer archives carry the canonical file names themselves (the
workflow `claims-snapshot.yml` uploads `claims-artifact.json`,
`claims-artifact.sha256`, `claims-artifact.bytes`,
`claims-artifact-provenance.json` and `sink-ledger.json` under exactly those
names), and the script enforces an exact per-artifact file-set match BEFORE
extraction. Collected files are placed at the top level of the collection
with their exact bytes — no renaming, reformatting, regeneration or
substitution happens. If an archive does not contain exactly the canonical
file set for its artifact name, copy-out fails closed.

## 2. Deterministic path mapping

Copy-out is invoked as `scripts/copy_out_run_artifacts.sh <run_id>
[output_dir]` with default output directory `01-producer-run-run-<run_id>`.
That directory is placed into the bundle as `01-producer-run/` — a single
directory rename; no individual file moves are required.

| Copy-out output path (inside the output directory) | Canonical bundle destination | Notes |
| --- | --- | --- |
| `claims-artifact.json` | `01-producer-run/claims-artifact.json` | exact sealed artifact v2 bytes, unmodified |
| `claims-artifact.sha256` | `01-producer-run/claims-artifact.sha256` | producer digest sidecar, from artifact `claims-artifact-provenance` |
| `claims-artifact.bytes` | `01-producer-run/claims-artifact.bytes` | byte-length sidecar, from artifact `claims-artifact-provenance` |
| `claims-artifact-provenance.json` | `01-producer-run/claims-artifact-provenance.json` | workflow-written provenance sidecar |
| `sink-ledger.json` | `01-producer-run/sink-ledger.json` | exact governed ledger bytes of the SAME run |
| `workflow-metadata.json` | `01-producer-run/workflow-metadata.json` | run identity lock-step record |
| `ci-log.txt` | `01-producer-run/ci-log.txt` | full producer workflow log, secret-redacted |
| `artifact-digests.txt` | tooling record — NOT a canonical template file | sha256 + byte length + path for the five producer files; keep it (it is the RC-3.4 verification input) but do not present it as a template-defined evidence file |
| `COLLECTION-COMPLETE.txt` | tooling record — NOT a canonical template file | copy-out completion marker; required by the copy-out completion rule. It is not part of the template §1 layout; retain it as collection provenance or remove it only after the bundle MANIFEST has been frozen — never treat its absence as tooling failure |
| `run.json.http` | tooling record — NOT a canonical template file | raw HTTP response body of the validated run-record API call; retained as provenance of the workflow-identity lock-step validation |
| `main.json.http` | tooling record — NOT a canonical template file | raw HTTP response body of the `main` tip resolution API call; retained as provenance of the source-SHA check |
| `artifacts.json.http` | tooling record — NOT a canonical template file | raw HTTP response body of the artifact-listing API call; retained as provenance of the artifact count/expiry/run-binding validation |
| `curl.err` | tooling record — NOT a canonical template file | curl stderr of the last HTTP request (may be empty) |

## 3. Files the copy-out script does NOT collect

Copy-out collects ONLY the `01-producer-run/` inputs listed above. It does
NOT collect, generate or substitute any of the following; their absence from
the output directory is expected and must not be interpreted as supplied
evidence:

- `MANIFEST.json` (bundle root)
- `02-revalidation/` — `claims-artifact-revalidation.json`,
  `revalidation-cli-log.txt`, `provider-independence-attestation.md`
- `03-reconciliation/` — `reconciliation-report.md`,
  `custody-locker-report.md`, `gy-locker-screening-<run_id>.json`
- `04-fail-closed-demonstrations/` — `operational-cases.md`,
  `test-coverage-index.md`
- `05-publication-readback/` — `release-evidence.json`,
  `claims-artifact-manifest.json`, `stable-pointer.json`,
  `readback-report.md`
- `06-review/` — `independent-review-report.md`, `sign-off.md`
- `07-owner-acceptance/` — `D5-ACCEPTANCE-RECORD.md`

## 4. Verification steps before bundle placement

1. Confirm `COLLECTION-COMPLETE.txt` exists in the output directory (a
   directory without the marker is not a completed collection).
2. Run the RC-3.4 cross-checks: `claims-artifact.json` sha256 == the value
   in `claims-artifact.sha256`, byte length == `claims-artifact.bytes`, and
   the `sink-ledger.json` digest == the provenance
   `sink_ledger_input_sha256`.
3. Then place the directory as `<bundle>/01-producer-run/` (rename only).
