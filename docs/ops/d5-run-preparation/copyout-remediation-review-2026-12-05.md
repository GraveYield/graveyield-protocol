# Independent Agent Review Record — PR #135 remediation (copy-out tooling findings 1–4)

- **Record type:** independent-agent review record (structured per `GY-D5-AGENT-REVIEW-001` §5). This is an independent-agent attestation, NOT a human signature and NOT owner approval.
- **Reviewed work:** commit `e7c68b25f6fae0ad0a66c299fc8077c7247eed2b` (branch `docs/d5-provider-independence-evidence`, PR #135, base `main`), i.e. the remediation of the five ChatGPT review findings against the previously reviewed head `a4814fed3821989cc5000edab9f3dee60be43027`. Remediation commits in range: `20093e1`, `e7c68b2`.
- **Head freeze:** the five changed files at the reviewed head were digest-frozen before the review; the reviewer recomputed and confirmed all five (all MATCH, table below).
- **Post-review note:** this record documents a review performed against `e7c68b2`. This record file itself was added afterwards and is NOT part of the reviewed content; no reviewed file was modified after the review. The reviewer's two MINOR findings are recorded here as outstanding, explicitly non-blocking; fixing them requires a new commit and a fresh review.
- **Prior review lineage:** the earlier review `gy-review-f4ff04f4-2026-12-05` covered `56b03c5` (BL-02 attestation draft + initial tooling). It is NOT represented as approval of this remediation head; this record supersedes it for the copy-out tooling.

## Structured attestation (`GY-D5-AGENT-REVIEW-001` §5)

| # | Field | Value |
|----|----|----|
| 1 | `reviewer_kind` | `independent-agent` |
| 2 | `reviewed_at` | 2026-12-05 (UTC) |
| 3 | `agent_identity` | ZCode CLI agent (independent reviewer invocation, distinct from the producer/operator invocation that authored the remediation) |
| 4 | `agent_model_version` | `zgo/glm-5.3-flash` |
| 5 | `reviewer_invocation_identity` | `gy-review-5bf7d2e2-2026-12-05` (self-generated, fresh context, read-only scope) |
| 6 | `review_scope` | (a) credential handling: token never in child-process argv (builtin printf → 0600 curl config → `--config`), `set +x` re-asserted, env-only redactor + literal-token scrub, 0700/0600 permissions live-probed, EXIT/INT/TERM cleanup trap, honest residual-limitation disclosure; (b) evidence safety: destination/prior-digest refusal, unique staging, pre-extraction archive validation (magic, `unzip -t`, absolute/`..`/backslash/duplicate/size-cap), no overwrite modes, marker-last, atomic `mv -T` promotion, trap-discarded failures; (c) workflow identity: enforcement verified against the actual `claims-snapshot.yml` (sole `workflow_dispatch` trigger, name `grave-snapshotter-cli`, three exact artifact names, live main-tip equality, artifact-to-run binding) with no non-production pass path found; (d) HTTP failure handling: explicit non-200 mapping, redirect refusal, content-type/empty-body/JSON validation, archive integrity, no TLS downgrade; (e) tests: reviewer independently ran `scripts/tests/copy_out_run_artifacts_test.sh` — 40/40 PASS; (f) diff scope `a4814fe..e7c68b2` limited to the remediation (+ `.gitignore`); (g) D5 checklist/evidence-template alignment; (h) CI records for the exact head (accepted on records alone — see §what-was-NOT-witnessed). |
| 7 | `review_procedure` | Independent agent-review per `GY-D5-AGENT-REVIEW-001` §2; this document is the record. Procedure digest of `docs/decisions/GY-D5-AGENT-REVIEW-001.md` at HEAD `9ba1a53`: `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`. |
| 8 | `evidence_bundle_digest_sha256` | n/a — no frozen D5 evidence bundle exists; binding inputs are the reviewed commit SHA and the digests below. |
| 9 | `evidence_artifact_digests[]` | See table below (all recomputed by the reviewer at `e7c68b2`, all MATCH). |
| 10 | `findings` | 2 MINOR + 5 NOTE, 0 BLOCKER/MAJOR: (M1) default destination layout nests artifacts as `artifacts/<name>/<file>` while evidence-bundle-template §1 specifies flat `01-producer-run/` file names — a manual placement/rename step is needed at bundle assembly; content-wise RC-3.2/RC-3.3 requirements are met; not evidence-unsafe. (M2) hostile-archive checker does not reject control characters (e.g. `\n`) in entry names, which could garble digest-manifest path attribution; no path escape; downstream RC-3.4 verification would surface a mismatch. NOTEs: "saved for inspection" die-messages inaccurate (staging is trap-deleted); GH_TOKEN charset unvalidated (fail-closed in practice); zip symlink entries not rejected (survive into promoted OUT but are skipped by digesting); `mv -T` is GNU-specific; only HTTP 302 exercised (301/303/307/308 code-equivalent branch). |
| 11 | `verdict` | **APPROVED-WITH-MINOR-FINDINGS.** Not owner approval; does not authorize any operational action; does not affect BL-02 (still UNVERIFIED) or D5 acceptance (still pending). |
| 12 | `attestation_record_digest_sha256` | Detached — NOT contained in this record by construction (§6.3). Computed over this file's exact UTF-8 bytes when consumed into a bundle MANIFEST/sign-off; store only in detached locations. |
| 13 | `integrity_limits_note` | Quoted verbatim below. |

> Digests in this attestation are integrity references only: they detect
> record tampering but do not authenticate the reviewer's identity or
> independence and are not cryptographic signatures. This attestation is not
> a human signature. Owner approval is a separate, owner-only act and is not
> granted by this verdict.

## `evidence_artifact_digests[]` (reviewed state, commit `e7c68b2`)

| sha256 | bytes | path |
|----|----|----|
| `ea4df840fce694a9184d8e826dd8d79245d9636f3a9612001221ab8c49fff08d` | 15830 | `scripts/copy_out_run_artifacts.sh` |
| `e04b095249dbbd685fde55bb0785ba441ed8a5bf4afa7faf90e3a41c8a2d788d` | 9516 | `scripts/tests/copy_out_run_artifacts_test.sh` |
| `e61f6bcfd9a8e3ed5b624d4b1ecf1e16e93462b9949b278a73d96de5efc76cf1` | 7075 | `scripts/tests/fake_github_api.py` |
| `cf22e17783b790e03c4abe9c0c0d8d9b4f39781a339acd4f69047ce92a9b4dbf` | 40615 | `.github/workflows/ci.yml` |
| `14f246606e73f9d855e3ae8daaf72b23b198446975eac9c52ea26a6acec47e40` | 2887 | `scripts/README.md` |

## CI record for the reviewed head (accepted on records alone)

Commit `e7c68b25f6fae0ad0a66c299fc8077c7247eed2b`: 18 check runs, all
completed with conclusion `success` or `skipped`, including
`copy-out tooling tests: success`. Operator-retained list:
`/tmp/ci_results_e7c68b2.txt` (session-scoped; the authoritative record is
the GitHub check-runs API for this commit SHA).

## Operator (non-independent) test record

The implementation agent ran the same suite before pushing: `RESULT:
PASS=40 FAIL=0` at commits `20093e1`/`e7c68b2`. This is NOT independent
evidence; the reviewer's own 40/40 run is the independent execution.

## What was NOT witnessed (reviewer statement)

Nothing was verified against the real GitHub API (synthetic local server
only); the script was not run against any real Actions run; no dispatch,
publication, or on-chain action was performed; CI results were accepted on
records alone (read-only record, not re-runnable by the reviewer). BL-02
provider-infrastructure independence remains UNVERIFIED and is untouched by
this remediation.
