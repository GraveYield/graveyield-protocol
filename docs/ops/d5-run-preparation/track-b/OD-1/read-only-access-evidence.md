# OD-1 Read-Only Evidence Access Assessment

- **Artifact ID:** `GY-D5-TRACK-B-OD1-ART-04`
- **Decision ID:** `OD-1 / B-1` (`BL-04`)
- **Governing Specification:** [`GY-D5-AGENT-REVIEW-001`](../../../../decisions/GY-D5-AGENT-REVIEW-001.md) revision 2 (§2.3, §6)
- **Prepared Date:** 2026-12-10 (UTC+8)
- **Evidence Classification:** `derived` (compiled from observed sandbox posture, canonical repository rules, and archive gap review)
- **Disposition for Criterion:** **PARTIALLY VERIFIED**
- **Independent External Assessment:** **NOT COMPLETED** (prepared by the Gemini Agent dossier-authoring session; requires evaluation by a distinct assessor or the project owner)

---

## 1. What Is Verified

1. **Repository & Operational Read-Only Posture (Observed during Qualification Exercise):**
   - `GraveYield/graveyield-protocol` (`a20cbf34a7032622bfbe02f0ee5c51d019ce091a`) and `GraveYield/grave-indexer` (`3274b2f360a69b2d28a8f403a4c4725be5251ddc`) were inspected via anonymous HTTPS `git clone` (read-only).
   - No `GITHUB_TOKEN`, `GH_TOKEN`, SSH key, or `gh` CLI credential existed in the exercise review sandbox; repository write/push/merge operations were technically absent in that session.
   - No Solana RPC credentials, signing keys, or GitHub Actions dispatch permissions exist in the sandbox.
2. **Cryptographic Tamper-Detection on Frozen Inputs:**
   - [`GY-D5-AGENT-REVIEW-001.md`](../../../../decisions/GY-D5-AGENT-REVIEW-001.md) §6.2 and `scripts/validate-locker-docs-schemas.py` (`119/119` checks passed locally on 2026-12-10) enforce non-circular SHA-256 / RFC 8785 digests over the frozen pre-review bundle (`evidence_bundle_digest_sha256` and `evidence_artifact_digests[]`).
   - Any post-freeze modification to an included artifact invalidates both the per-artifact SHA-256 and `evidence_bundle_digest_sha256`.
3. **Exercise-Level Discretionary Read-Only Permissions:**
   - In the OD-1 §2.4 non-production exercise ([`fresh-context-exercise-report.md`](fresh-context-exercise-report.md)), `frozen-input/` and [`frozen-input-manifest.json`](frozen-input-manifest.json) were set to mode `0555` / `0444` (`chmod -R a-w`) prior to invoking the fresh-context exercise reviewer, and `PYTHONDONTWRITEBYTECODE=1` was used during validation.

---

## 2. What Is UNVERIFIED / Known Limitations

1. **Sandbox UID Limitation (Discretionary vs. Kernel-Enforced Read-Only):**
   - Within the current Gemini sandbox VM, both the parent orchestrator and spawned subagents execute under the same non-root Linux UID (`spark`) with shell access. While `chmod a-w` prevents accidental modification, it is discretionary (the same UID could technically run `chmod +w`). It is **not** equivalent to an OS-enforced read-only bind mount or separate read-only IAM principal.
2. **Production Evidence Archive Access Control (`GraveYield / D5 / Evidence Archive`):**
   - Per [`GY-D5-OWNER-DECISIONS-001.md`](../../../../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.2 (`DR-006`), the Google Drive archive `GraveYield / D5 / Evidence Archive` has **not been accessed or verified** (`AUTHORIZED IMMUTABLE ARCHIVE — NOT ACCESSED / UNVERIFIED`).
   - Read-only sharing permissions (e.g., Google Drive `Viewer`-only permission for the reviewer account, or a dedicated read-only staging mirror) have not yet been demonstrated against the actual D5 archive.
3. **Separate Encrypted Backup Controls:**
   - Configuration, key management, and restoration/integrity verification of the separate encrypted backup required by `DR-006` §5.2 remain **`UNVERIFIED`**.

---

## 3. Required Controls for D5 Gate 9

To satisfy `GY-D5-AGENT-REVIEW-001` §2.3 at Gate 9 execution time:
1. Deliver the frozen pre-review bundle to the Gemini Agent reviewer via a **read-only channel** (e.g., Viewer-only Drive folder, read-only uploaded archive, or read-only GitHub release/tag with zero write tokens).
2. Pin `evidence_bundle_digest_sha256` (computed per §6.2) in the review-dispatch record **before** reviewer invocation.
3. Verify post-review that the frozen bundle files still match `evidence_bundle_digest_sha256` byte-for-byte.
