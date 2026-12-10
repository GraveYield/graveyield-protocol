# OD-1 Non-Production Fresh-Context Independence Demonstration Report

**NON-PRODUCTION QUALIFICATION EXERCISE ONLY — NOT A D5 OPERATIONAL RUN, NOT D5 OPERATIONAL ACCEPTANCE, NOT A CONFORMING `GY-D5-AGENT-REVIEW-001` §5 PRODUCTION ATTESTATION, AND NOT OWNER APPROVAL.**

> **Record Provenance & Amendment Note:** All measurements, SHA-256 digests, byte lengths, timestamps, and discrepancy findings below are preserved verbatim from fresh-context invocation `od1-fresh-context-exercise-2026-12-10-0742Z` (`2026-12-10T07:42:52Z`–`2026-12-10T07:43:14Z`; original pre-amendment SHA-256: `2f7aee86779489feb9690d80680290a5cd3b32a35b00dd2a9d91d96ffa1fd276`). In PR #149 review remediation, metadata labels were corrected to: (1) rename the exercise manifest digest to `exercise_manifest_sha256` and mark normative §6.2 `evidence_bundle_digest_sha256` as `NOT APPLICABLE`, (2) add exact immutable repository paths and commit references for all frozen inputs, (3) correct the detached digest path to `docs/ops/d5-run-preparation/track-b/OD-1/MANIFEST.json`, and (4) clarify that this is a limited non-production exercise report rather than a conforming §5 production attestation. The detached SHA-256 of this committed file is recomputed over its exact UTF-8 bytes in `docs/ops/d5-run-preparation/track-b/OD-1/MANIFEST.json`.

## 1. Limited Non-Production Exercise Summary (Mapped to `GY-D5-AGENT-REVIEW-001` rev 2 §5 Concepts)

*Status disclosure: This is a **limited non-production exercise report**, not a schema-conforming `GY-D5-AGENT-REVIEW-001` rev 2 §5 production attestation. Specifically, `agent_model_version` is unobservable inside the runtime and normative §6.2 `evidence_bundle_digest_sha256` is `NOT APPLICABLE` because no D5 operational sections exist.*

- **`reviewer_kind`:** `independent-agent`
- **`reviewed_at`:** `2026-12-10T07:43:14Z`
- **`agent_identity`:** Gemini (Google assistant, fresh-context sandbox instance)
- **`agent_model_version`:** `UNOBSERVABLE_IN_RUNTIME` — exact model build/version string is not exposed inside the sandbox runtime; observable runtime environment is `Python 3.11.2`, `Linux ace 6.12.117+ #1 SMP Wed Nov 18 14:59:03 UTC 2026 x86_64 GNU/Linux` (must be externally recorded by operator/owner at real Gate 9 invocation)
- **`reviewer_invocation_identity`:** `od1-fresh-context-exercise-2026-12-10-0742Z` (separate fresh-context subagent invocation, UTC window `2026-12-10T07:42:52Z`–`2026-12-10T07:43:14Z`, isolated conversation context distinct from the authoring session)
- **`review_scope`:** Non-production OD-1 qualification exercise only — read-only verification of `frozen-input-manifest.json`, the 4 frozen input files listed in §3, local repo reference `GraveYield/graveyield-protocol @ a20cbf34a7032622bfbe02f0ee5c51d019ce091a`, execution of `scripts/validate-locker-docs-schemas.py`, and discrepancy check against `NON-PRODUCTION-PRODUCER-CLAIM.json`. Explicitly excludes any live D5 operational run, Solana RPC query, or owner approval (full scope and "What was NOT witnessed" detailed in §2).
- **`review_procedure`:**
  - `name`: `GY-D5-AGENT-REVIEW-001` (Independent Agent-Review Amendment — D5 Gate 9, applied in limited non-production OD-1 qualification exercise)
  - `version`: `Revision 2 (2026-12-04)`
  - `digest_sha256`: `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`
- **`evidence_bundle_digest_sha256` (normative §6.2 field):** `NOT APPLICABLE (non-production exercise)` — no D5 operational sections (`01-producer-run/` through `05-publication-readback/`) exist in this exercise, so the normative `graveyield.d5-evidence-bundle-digest.v1` canonicalized file-list preimage digest is intentionally not computed or populated.
- **`exercise_manifest_sha256` (exercise-specific field):** `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a` (raw-byte SHA-256 of `docs/ops/d5-run-preparation/track-b/OD-1/frozen-input-manifest.json`, schema `graveyield.od1-qualification-exercise-frozen-input.v1`, `1,072` bytes)
- **`evidence_artifact_digests[]`:** 5 verified exercise artifacts (exact paths, commits, byte lengths, and SHA-256 digests tabulated in §3):
  1. `frozen-input-manifest.json` (`1,072` bytes, `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a`)
  2. `GY-D5-AGENT-REVIEW-001.md` (`21,325` bytes, `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`)
  3. `NON-PRODUCTION-PRODUCER-CLAIM.json` (`983` bytes, `105789e0d27f162b16cf5f2cd26d58a6aa33a37388e6931484cbfa4beed26843`)
  4. `manifest-test-vectors.json` (`19,527` bytes, `3c827d615c58ed5147e6f1ee2408c529752f122dc036b85483e335c874e701dd`)
  5. `validate-locker-docs-schemas.py` (`88,673` bytes, `fc65d96e27595b707dd903edb8ae6ea3fa57f795fa83c3cfb91d21a62251d92d`)
- **`findings`:** 2 controlled discrepancies detected in `NON-PRODUCTION-PRODUCER-CLAIM.json` (detailed in §4):
  1. `GY-D5-AGENT-REVIEW-001.md` byte length mismatch: claimed `21315`, independently measured `21325` (`+10` bytes).
  2. `validate-locker-docs-schemas.py` check count mismatch: claimed `118` passed, independently executed `119` passed (`+1` check, exit code `0`).
- **`attestation_record_digest_sha256`:** Omitted from this record by normative requirement (`GY-D5-AGENT-REVIEW-001.md` §6.1 step 4, §6.3 rule 3, test `D-7`: a record cannot contain its own digest). Computed externally over this file's exact committed UTF-8 bytes and stored detached in `docs/ops/d5-run-preparation/track-b/OD-1/MANIFEST.json` (`detached_exercise_attestation_record_digest_sha256`).
- **`verdict`:** **DISCREPANCIES DETECTED — PRODUCER CLAIM REJECTED (2 discrepancies found).** Frozen manifest integrity, read-only permissions, repo-to-frozen validator identity, and schema validator execution (`119/119` checks passing) all verified cleanly; `NON-PRODUCTION-PRODUCER-CLAIM.json` contains two factual mismatches caught by independent re-derivation. This verdict is for a non-production qualification exercise only and does not constitute D5 operational acceptance or owner approval.
- **`integrity_limits_note` (verbatim §5.1):**

> Digests in this attestation are integrity references only: they detect record tampering but do not authenticate the reviewer's identity or independence and are not cryptographic signatures. This attestation is not a human signature. Owner approval is a separate, owner-only act and is not granted by this verdict.

## 2. Review Scope & What Was NOT Witnessed

**Directly inspected and independently re-derived (read-only, zero file modifications, zero `chmod`, zero network/RPC calls):**
- Permissions (`ls -la`, `os.stat`) on `frozen-input-manifest.json`, the transient sandbox `frozen-input/` directory, and all 4 files inside `frozen-input/`.
- SHA-256 digests and exact byte lengths of `frozen-input-manifest.json` and all 4 files inside `frozen-input/`.
- Exact SHA-256 and byte-length equivalence between `frozen-input/validate-locker-docs-schemas.py` and the read-only reference repo copy `scripts/validate-locker-docs-schemas.py`.
- Git HEAD commit (`git rev-parse HEAD`) and working-tree cleanliness (`git status --short`) of the local read-only clone of `GraveYield/graveyield-protocol`.
- Full execution of `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate-locker-docs-schemas.py` (`119/119` checks passed, exit code `0`).
- Field-by-field comparison of `NON-PRODUCTION-PRODUCER-CLAIM.json` against the independently re-derived measurements.

**Accepted on records alone:**
- The `frozen_at_utc` timestamp (`2026-12-10T07:41:30Z`) and `source_repo` label (`GraveYield/graveyield-protocol`) recorded inside `frozen-input-manifest.json`.

**What was NOT witnessed:**
- Creation, freezing, or permission-hardening (`chmod`) of `frozen-input/` or `frozen-input-manifest.json`.
- The producer's original execution, session transcript, or authorship of `NON-PRODUCTION-PRODUCER-CLAIM.json`.
- Remote GitHub repository state, CI workflow runs, or commit signature verification (no network calls were permitted or made).
- Any live D5 operational run, Solana RPC query, on-chain account state, or publication readback.
- Cryptographic authentication of reviewer agent identity, model version, or session isolation.
- Any owner approval or D5 operational acceptance.

## 3. Frozen Input Verification & Immutable Source Provenance Mapping

During the exercise, the transient sandbox directory `frozen-input/` was confirmed read-only (`dr-xr-xr-x`, mode `0555`) and contained exactly 4 byte-identical read-only copies (`-r--r--r--`, mode `0444`, matching `file_count: 4` in `frozen-input-manifest.json`, no extra or hidden files). To avoid committing duplicate copies of existing repository files into PR #149, the 3 canonical repository files are referenced by exact immutable path and commit SHA below, while `frozen-input-manifest.json` and `NON-PRODUCTION-PRODUCER-CLAIM.json` are committed directly in `docs/ops/d5-run-preparation/track-b/OD-1/`.

| Frozen Filename | Immutable Source Location (Repo Path & Commit / PR Path) | Exercise Mode | Actual Bytes | Actual SHA-256 | Manifest Match |
|---|---|---|---|---|---|
| `frozen-input-manifest.json` | `docs/ops/d5-run-preparation/track-b/OD-1/frozen-input-manifest.json` @ `54662691d1dd7e9a1c1918b8f7f1bc083ad06f27` | `0444` | `1072` | `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a` | Matches `exercise_manifest_sha256` |
| `GY-D5-AGENT-REVIEW-001.md` | `docs/decisions/GY-D5-AGENT-REVIEW-001.md` @ `a20cbf34a7032622bfbe02f0ee5c51d019ce091a` | `0444` | `21325` | `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4` | Exact match (SHA-256 & bytes) |
| `NON-PRODUCTION-PRODUCER-CLAIM.json` | `docs/ops/d5-run-preparation/track-b/OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json` @ `54662691d1dd7e9a1c1918b8f7f1bc083ad06f27` | `0444` | `983` | `105789e0d27f162b16cf5f2cd26d58a6aa33a37388e6931484cbfa4beed26843` | Exact match (SHA-256 & bytes) |
| `manifest-test-vectors.json` | `docs/ops/manifest-test-vectors.json` @ `a20cbf34a7032622bfbe02f0ee5c51d019ce091a` | `0444` | `19527` | `3c827d615c58ed5147e6f1ee2408c529752f122dc036b85483e335c874e701dd` | Exact match (SHA-256 & bytes) |
| `validate-locker-docs-schemas.py` | `scripts/validate-locker-docs-schemas.py` @ `a20cbf34a7032622bfbe02f0ee5c51d019ce091a` | `0444` | `88673` | `fc65d96e27595b707dd903edb8ae6ea3fa57f795fa83c3cfb91d21a62251d92d` | Exact match (SHA-256 & bytes) |

**Byte-exact reviewer reproduction commands (from `GraveYield/graveyield-protocol`):**
```bash
git show a20cbf34a7032622bfbe02f0ee5c51d019ce091a:docs/decisions/GY-D5-AGENT-REVIEW-001.md | sha256sum
git show a20cbf34a7032622bfbe02f0ee5c51d019ce091a:docs/ops/manifest-test-vectors.json | sha256sum
git show a20cbf34a7032622bfbe02f0ee5c51d019ce091a:scripts/validate-locker-docs-schemas.py | sha256sum
sha256sum docs/ops/d5-run-preparation/track-b/OD-1/frozen-input-manifest.json           docs/ops/d5-run-preparation/track-b/OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json           docs/ops/d5-run-preparation/track-b/OD-1/fresh-context-exercise-report.md
```

**Reference repo verification (`GraveYield/graveyield-protocol`):**
- `git rev-parse HEAD`: `a20cbf34a7032622bfbe02f0ee5c51d019ce091a` (clean working tree).
- `scripts/validate-locker-docs-schemas.py`: `88673` bytes, SHA-256 `fc65d96e27595b707dd903edb8ae6ea3fa57f795fa83c3cfb91d21a62251d92d` — identical to frozen copy.
- Validator execution: exit code `0`, `ok: all 119 checks passed`.

## 4. Discrepancies Recorded Between Producer Claim and Independent Re-Derivation (2 Total)

1. **Discrepancy 1 — Byte length mismatch for `GY-D5-AGENT-REVIEW-001.md`:**
   - **Producer Claim:** `claimed_byte_length = 21315`
   - **Independently Measured:** `21325` bytes (`+10` bytes delta; claimed SHA-256 matched the 21,325-byte file).
2. **Discrepancy 2 — Validation check count mismatch for `validate-locker-docs-schemas.py`:**
   - **Producer Claim:** `claimed_checks_passed = 118`
   - **Independently Executed:** `119` checks passed (`+1` check delta; exit code `0`).

## 5. Exercise Limitations (Disclosed)

- The fresh-context reviewer subagent ran in an isolated conversation context with zero access to the parent session's reasoning, but was orchestrated on the same Gemini platform and accessed the same sandbox filesystem under the same OS UID (`spark`, where `chmod a-w` is discretionary rather than kernel-enforced across separate OS principals).
- This exercise demonstrates technical capability for fresh-context independent re-derivation and discrepancy detection; it is **not** a live D5 operational run, **not** a conforming `GY-D5-AGENT-REVIEW-001` rev 2 §5 production attestation, and **not** an external third-party audit.
