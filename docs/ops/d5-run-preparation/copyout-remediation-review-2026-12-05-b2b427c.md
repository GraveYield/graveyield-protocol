# Independent Agent Review Record — PR #135 remediation round 2 (copy-out tooling findings A–D)

- **Record type:** independent-agent review record (structured per `GY-D5-AGENT-REVIEW-001` §5). This is an independent-agent attestation, NOT a human signature and NOT owner approval.
- **Reviewed work:** commit `b2b427c1852f94dd490657befc179dd533e5af25` (branch `docs/d5-provider-independence-evidence`, PR #135, base `main`), i.e. the remediation of the four ChatGPT review findings A–D against the previously reviewed head `a064660b4cfaa664947d4e1727c733e4839fd316`. Remediation commits in range: `11f5392` (findings A–D), `b2b427c` (review-residual fixes N1–N3).
- **Head freeze:** the four changed files at the reviewed head were digest-frozen before the review; the reviewer recomputed and confirmed all four (all MATCH, table below). Diff digest of the full delta `a064660..b2b427c`: `58e227ad78aedfe96817738e324749cf7888b90c79267569ef9cf7bdfb114cce`.
- **Post-review note:** this record documents a review performed against `b2b427c`. This record file itself was added afterwards and is NOT part of the reviewed content; no reviewed file was modified after the review. Verifier check: the four reviewed files are byte-identical between `b2b427c` and this record's commit (the record commit adds only this file).
- **Prior review lineage:** the earlier record `copyout-remediation-review-2026-12-05.md` covered `e7c68b2`/`a064660` (findings 1–5 round; its MINOR findings M1 — bundle-layout manual placement — and M2 — control characters in entry names — are exactly the present findings C and D). That record is NOT represented as approval of this remediation head; this record supersedes it for the copy-out tooling.

## Structured attestation (`GY-D5-AGENT-REVIEW-001` §5)

| # | Field | Value |
|----|----|----|
| 1 | `reviewer_kind` | `independent-agent` (fresh invocation, fresh context, read-only; no write access to the branch or artifacts) |
| 2 | `reviewed_at` | 2026-12-05 (UTC) |
| 3 | `agent_identity` | Independent reviewer subagent (`general-purpose` agent type), invoked separately from the implementation agent that authored the remediation |
| 4 | `agent_model_version` | `x-preview-l` (model identifier as reported by the orchestration layer; the reviewer could not determine its own model from inside the session) |
| 5 | `reviewer_invocation_identity` | `f2cb1a7f-dc0f-4d5b-b663-4e1b2e71c9f1` (orchestrator-generated, fresh context). A prior fresh invocation `d63ced8c-108b-4f53-964a-b5206f5b705e` (agent session `agent-43b7a6d7-83c2-4528-8692-4e14b19e44ce`) reviewed the intermediate head `11f5392f464a5016f31505ba0eff4fc3c2a8a7e3` and returned PASS with one MINOR residual (N1: promoted raw API-response sidecars absent from the mapping doc) plus two Observations (N2: missing post-log-extraction staging sweep; N3: unannounced test-seam activation). Its disposition is commit `b2b427c`, and a NEW fresh invocation reviewed the resulting head; this record covers the new head. |
| 6 | `review_scope` | (a) archive type validation and extraction safety: `archive_safe()` rejects symlink (0o120000), FIFO (0o010000), char device (0o020000), block device (0o060000) and socket (0o140000) entries before extraction, accepts only regular files (0o100000) and directories (0o040000), fails closed on `external_attr==0`, `create_system!=3` and ambiguous mode formats (incl. fmt==0 with nonzero external_attr), on BOTH the producer-artifact and workflow-log paths, with two post-extraction staging sweeps; (b) control-character handling: Unicode Cc rejection (NUL, LF, CR, TAB, DEL, C1) with `repr()`-escaped, 240-char-capped diagnostics, byte-level test assertions that raw control bytes never reach the terminal/logs; (c) atomic no-replace promotion: ctypes `renameat2(AT_FDCWD, src, AT_FDCWD, dst, RENAME_NOREPLACE)` with correct syscall fallbacks (x86_64=316, aarch64=276), fail-closed on non-Linux/unknown arch/unavailable primitive/any nonzero rc, no replace-capable fallback, staging cleanup via EXIT/INT/TERM trap, completion-marker verification after promotion; (d) the `GY_TEST_PRE_PROMOTE_CMD` deterministic test seam: cannot weaken production promotion (rename runs after it, unchanged; hook failure fails closed; stderr notice when active; never set by the run-day flow); (e) Finding C: move-to-root layout logic (`expected_inner`/`CANONICAL_FILES`) vs `evidence-bundle-template.md` §1, and `copyout-bundle-mapping.md` §2/§3 completeness (every promoted path identified, tooling records correctly classified, non-collected bundle sections listed without implying supply); (f) regression tests `copy_out_run_artifacts_test.sh` + fixtures `fake_github_api.py` (64 assertions; no existing test weakened vs `a064660` — the diff replaces weaker checks with strictly stronger ones); (g) preservation of credential/HTTP/workflow-identity/destination protections (token never in argv via 0600 curl `--config`, `set +x` suppression, non-200/redirect/MIME/empty-body fail-closed handling, identity lock-step incl. live main-tip equality, artifact count/expiry/run binding, startup destination refusal incl. symlink, credential-dir cleanup traps); (h) diff scope `a064660..b2b427c` limited to four in-scope files, secret-pattern grep negative; (i) CI records for the exact head (accepted on records alone — see §what-was-NOT-witnessed). |
| 7 | `review_procedure` | Independent fresh-context read-only agent review; this document is the record. Digest of the review procedure inputs: reviewed-head tree + diff digest above; per-file digests below. |
| 8 | `evidence_bundle_digest_sha256` | n/a — no frozen D5 evidence bundle exists; binding inputs are the reviewed commit SHA and the digests below. |
| 9 | `evidence_artifact_digests[]` | See table below (all recomputed by the reviewer at `b2b427c`, all MATCH). |
| 10 | `findings` | 0 BLOCKER/MAJOR/MINOR. 2 INFORMATIONAL: (I1) the test seam's child process inherits `GH_TOKEN` in its environment — no new privilege boundary (anyone able to set the env var already controls the process), documented, stderr-announced, unset in the run-day flow; keep it out of any documented run-day env surface. (I2) dead code: `make_zip()` in `fake_github_api.py` is no longer referenced (cosmetic). 3 known LOW fixture gaps verified rather than rediscovered: no dedicated socket/block-device archive-entry fixtures (shared rejection path with tested FIFO/chardev classes); zip64 archives untested (`zipfile` handles zip64 transparently); no block-device destination-collision fixture (all four demanded collision classes are present). Dispositions of the earlier fresh invocation's residuals N1–N3 are contained in commit `b2b427c` and verified resolved by this review. |
| 11 | `verdict` | **PASS — remediation matches requirements** (all four findings A–D resolved at `b2b427c`). Not owner approval; does not authorize any operational action; does not affect BL-02 (still UNVERIFIED) or D5 acceptance (still pending). |
| 12 | `attestation_record_digest_sha256` | Detached — NOT contained in this record by construction (§6.3). Computed over this file's exact UTF-8 bytes when consumed into a bundle MANIFEST/sign-off; store only in detached locations. |
| 13 | `integrity_limits_note` | Quoted verbatim below. |

> Digests in this attestation are integrity references only: they detect
> record tampering but do not authenticate the reviewer's identity or
> independence and are not cryptographic signatures. This attestation is not
> a human signature. Owner approval is a separate, owner-only act and is not
> granted by this verdict.

## `evidence_artifact_digests[]` (reviewed state, commit `b2b427c1852f94dd490657befc179dd533e5af25`)

| sha256 | bytes | path |
|----|----|----|
| `76157debccd4567a9d663e5d071665e2b7d364fd373affde86e851510cce91a4` | 25016 | `scripts/copy_out_run_artifacts.sh` |
| `7d31007036ec047fa5d5f6a4b34d861df2939da63f4859a4462bcbdadaea9e96` | 16389 | `scripts/tests/copy_out_run_artifacts_test.sh` |
| `145646290ca1af7f04740afc97fd7e5b03919cc915a2e5bb317c7fc7c33839e4` | 11281 | `scripts/tests/fake_github_api.py` |
| `e7dfafb34235fbde6b7303efff0d1a2243bf9fabdf6706307a12f50796d9302d` | 5320 | `docs/ops/d5-run-preparation/copyout-bundle-mapping.md` |

## CI record for the reviewed head (accepted on records alone)

Commit `b2b427c1852f94dd490657befc179dd533e5af25`: 18 check runs, 17 completed
with conclusion `success`, 1 `skipped` (`build + fetch + run 7 fork suites`,
skipped by the fork-relevance classifier's explicit `skip` decision — a
by-design conditional skip; a skipped suite does NOT count as passing). The
`copy-out tooling tests` job completed `success` with the runner log line
`RESULT: PASS=64 FAIL=0`. The authoritative record is the GitHub check-runs
API for this commit SHA.

## Operator (non-independent) test record

The implementation agent ran the same suite locally before each push:
`RESULT: PASS=64 FAIL=0`, exit 0, at commits `11f5392` and `b2b427c` (plus
`scripts/doc-links-lint.sh` and `scripts/terminology-lint.sh`, exit 0). This
is NOT independent evidence; the reviewer's test-coverage assessment is
inspection-based (see limitations).

## What was NOT witnessed (reviewer statement)

- The test suite and CI were NOT re-run by the reviewer; PASS=64/FAIL=0 and
  the CI check-run conclusions were accepted as reported evidence (plausible
  from code and consistent with the reviewer's manual enumeration of the
  harness assertions).
- Nothing was verified against the real GitHub API (synthetic local server
  fixtures only); the script was not run against any real Actions run.
- Non-x86_64/non-aarch64 renameat2 fallback behavior, musl-libc
  `hasattr(libc, "renameat2")` behavior, and non-Linux runs are
  inspection-only; the code fails closed there by design.
- The reviewer made no network calls; no git write operations; the reviewed
  branch and artifacts were not modified.

## Boundaries (unchanged)

This record does NOT constitute D5 operational acceptance, does not verify
BL-02 provider independence, does not pass any of the nine D5 acceptance
gates, and does not authorize merge of PR #135, a producer dispatch,
publication, or any on-chain operation. PR #135 remains open and unmerged
pending independent ChatGPT review of the final remote head and a separate
owner decision.
