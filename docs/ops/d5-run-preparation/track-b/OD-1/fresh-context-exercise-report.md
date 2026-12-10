# OD-1 Non-Production Fresh-Context Independence Demonstration Report

**NON-PRODUCTION QUALIFICATION EXERCISE ONLY — NOT A D5 OPERATIONAL RUN, NOT D5 OPERATIONAL ACCEPTANCE, AND NOT OWNER APPROVAL.**

*(Note: Internal platform session IDs are redacted to logical invocation labels in this retained copy; all cryptographic digests, byte lengths, timestamps, and findings are preserved verbatim from the fresh-context reviewer invocation.)*

## 1. Structured Reviewer Attestation (`GY-D5-AGENT-REVIEW-001` rev 2 §5)

- **`reviewer_kind`:** `independent-agent`
- **`reviewed_at`:** `2026-12-10T07:43:14Z`
- **`agent_identity`:** Gemini (Google assistant, fresh-context sandbox instance)
- **`agent_model_version`:** Exact model build/version string is not exposed inside the sandbox runtime; observable runtime environment is `Python 3.11.2`, `Linux ace 6.12.117+ #1 SMP Wed Nov 18 14:59:03 UTC 2026 x86_64 GNU/Linux`
- **`reviewer_invocation_identity`:** `od1-fresh-context-exercise-2026-12-10-0742Z` (separate fresh-context subagent invocation, UTC window `2026-12-10T07:42:52Z`–`2026-12-10T07:43:14Z`, isolated conversation context distinct from the authoring session)
- **`review_procedure`:**
  - `name`: `GY-D5-AGENT-REVIEW-001` (Independent Agent-Review Amendment — D5 Gate 9, applied to non-production OD-1 qualification exercise)
  - `version`: `Revision 2 (2026-12-04)`
  - `digest_sha256`: `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`
- **`evidence_bundle_digest_sha256`:** `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a` (raw-byte SHA-256 of `frozen-input-manifest.json`, schema `graveyield.od1-qualification-exercise-frozen-input.v1`; not a production `graveyield.d5-evidence-bundle-digest.v1` preimage digest because no D5 operational sections `01-producer-run/` through `05-publication-readback/` exist in this exercise)
- **`attestation_record_digest_sha256`:** Omitted from this record by normative requirement (`GY-D5-AGENT-REVIEW-001.md` §6.1 step 4, §6.3 rule 3, test `D-7`: a record cannot contain its own digest). Computed externally over this file's exact UTF-8 bytes and stored detached in `OD-1/hashes-and-manifest/MANIFEST.json`.
- **`verdict`:** **DISCREPANCIES DETECTED — PRODUCER CLAIM REJECTED (2 discrepancies found).** Frozen manifest integrity, read-only permissions, repo-to-frozen validator identity, and schema validator execution (`119/119` checks passing) all verified cleanly; `NON-PRODUCTION-PRODUCER-CLAIM.json` contains two factual mismatches caught by independent re-derivation. This verdict is for a non-production qualification exercise only and does not constitute D5 operational acceptance or owner approval.
- **`integrity_limits_note` (verbatim §5.1):**

> Digests in this attestation are integrity references only: they detect record tampering but do not authenticate the reviewer's identity or independence and are not cryptographic signatures. This attestation is not a human signature. Owner approval is a separate, owner-only act and is not granted by this verdict.

## 2. Review Scope & What Was NOT Witnessed

**Directly inspected and independently re-derived (read-only, zero file modifications, zero `chmod`, zero network/RPC calls):**
- Permissions (`ls -la`, `os.stat`) on `frozen-input-manifest.json`, `frozen-input/`, and all files inside `frozen-input/`.
- SHA-256 digests and exact byte lengths of `frozen-input-manifest.json` and all 4 files inside `frozen-input/`.
- Exact SHA-256 and byte-length equivalence between `frozen-input/validate-locker-docs-schemas.py` and the read-only reference repo copy `scripts/validate-locker-docs-schemas.py`.
- Git HEAD commit (`git rev-parse HEAD`) and working-tree cleanliness (`git status --short`) of the local read-only clone of `GraveYield/graveyield-protocol`.
- Full execution of `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate-locker-docs-schemas.py` (119/119 checks passed, exit code `0`).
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

## 3. Frozen Input Verification (`evidence_artifact_digests[]` & Permissions)

Directory permissions confirmed read-only: `frozen-input/` is `dr-xr-xr-x` (`0555`), containing exactly 4 files (matching `file_count: 4` in `frozen-input-manifest.json`, no extra or hidden files).

| Artifact | Permissions | Actual Bytes | Actual SHA-256 | Manifest Match |
|---|---|---|---|---|
| `frozen-input-manifest.json` | `-r--r--r--` (`0444`) | `1072` | `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a` | Matches expected SHA-256 |
| `GY-D5-AGENT-REVIEW-001.md` | `-r--r--r--` (`0444`) | `21325` | `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4` | Exact match (SHA-256 & bytes) |
| `NON-PRODUCTION-PRODUCER-CLAIM.json` | `-r--r--r--` (`0444`) | `983` | `105789e0d27f162b16cf5f2cd26d58a6aa33a37388e6931484cbfa4beed26843` | Exact match (SHA-256 & bytes) |
| `manifest-test-vectors.json` | `-r--r--r--` (`0444`) | `19527` | `3c827d615c58ed5147e6f1ee2408c529752f122dc036b85483e335c874e701dd` | Exact match (SHA-256 & bytes) |
| `validate-locker-docs-schemas.py` | `-r--r--r--` (`0444`) | `88673` | `fc65d96e27595b707dd903edb8ae6ea3fa57f795fa83c3cfb91d21a62251d92d` | Exact match (SHA-256 & bytes) |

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
- This exercise demonstrates technical capability for fresh-context independent re-derivation and discrepancy detection; it is **not** a live D5 operational run and **not** an external third-party audit.
