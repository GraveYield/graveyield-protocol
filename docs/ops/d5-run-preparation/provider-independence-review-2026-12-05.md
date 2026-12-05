# Independent Agent Review Record — provider-independence attestation DRAFT + D5 preparation tooling

- **Record type:** `06-review`-style independent-agent review record (structured per `GY-D5-AGENT-REVIEW-001` §5), pre-bundle: this reviews the BL-02 attestation DRAFT and the run-preparation tooling, NOT a D5 evidence bundle (none exists; no genuine run has occurred).
- **Reviewed work:** commit `56b03c5b4b65c0532137a1c241304ae8ccf85a81` (branch `docs/d5-provider-independence-evidence`, `GraveYield/graveyield-protocol`), i.e. the four files listed below at exactly those bytes.
- **Scope boundary:** this record does NOT review the post-review fix commit `c481501` (reviewer finding 10 applied by the operator after the review completed; the fixed bytes are recorded here for traceability but were not re-reviewed). It also does NOT move BL-02 to VERIFIED and is NOT owner approval.

## Structured attestation (`GY-D5-AGENT-REVIEW-001` §5)

| # | Field | Value |
|----|----|----|
| 1 | `reviewer_kind` | `independent-agent` |
| 2 | `reviewed_at` | 2026-12-05 (UTC) |
| 3 | `agent_identity` | ZCode CLI (agent product); distinct invocation from the producer/operator agent that authored the reviewed work |
| 4 | `agent_model_version` | `zgo/glm-5.3-flash` |
| 5 | `reviewer_invocation_identity` | `gy-review-f4ff04f4-2026-12-05` (self-generated, fresh context, not resumable into the authoring invocation) |
| 6 | `review_scope` | (a) `provider-independence-attestation-DRAFT.md`: internal consistency vs `rpc-provider-allocation.md` §3/§3.3, blocker-closure plan BL-02/OD-2, `GY-D5-AGENT-REVIEW-001` §5; the four cited public URLs fetched read-only; overclaim check (BL-02 must stay UNVERIFIED); credential audit. (b) run-day-checklist revision-3 amendment: every code claim re-verified against `grave-indexer` `main` `a2cbca8` and `graveyield-protocol` workflow source. (c) both scripts: `bash -n`; `init_evidence_bundle.sh` executed in a /tmp scratch directory only; `copy_out_run_artifacts.sh` inspected (fail-closed gating, secret hygiene), not executed against any API. |
| 7 | `review_procedure` | Independent agent-review per `GY-D5-AGENT-REVIEW-001` §2 (separate invocation, fresh context, read-only evidence, independent re-derivation, reproducible record); this document is the procedure's record. `digest_sha256`: `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4` (operator-computed over `docs/decisions/GY-D5-AGENT-REVIEW-001.md` at HEAD `9ba1a53`, SHA-256 of the file's exact bytes). |
| 8 | `evidence_bundle_digest_sha256` | n/a — no frozen D5 evidence bundle exists; the binding input is the reviewed commit SHA plus the per-artifact digests below. |
| 9 | `evidence_artifact_digests[]` | See table below (reviewed-state digests, all recomputed by the reviewer and re-verified at commit time). |
| 10 | `findings` | 13 findings: 1 MINOR (dangling §4 forward reference — resolved by committing this record), 1 MINOR (Helius citation precision on shared/dedicated node phrasing — landing page supports product existence; subpages carry the plan detail), 1 MINOR→fixed post-review (copy-out script silently-empty log path — fixed in `c481501`), plus 10 NOTEs (all checks passing; Alchemy quickstart page demonstrates devnet example but mainnet support confirmed via alchemy.com/solana; The Block 403 disclosed and corroborated via a second outlet; all four digests MATCH; no credential-bearing material in any reviewed file; checklist amendment claims all verified true; secret gate fail-closed before checkout confirmed; bundle initializer behaves exactly as specified with zero artifact stand-ins). Full findings text is retained in the reviewer invocation `gy-review-f4ff04f4-2026-12-05`; the summary above captures every finding's substance and disposition. |
| 11 | `verdict` | **APPROVED-WITH-MINOR-FINDINGS.** The verdict does not constitute owner approval, does not authorize any operational action, and does not move BL-02 to VERIFIED. |
| 12 | `attestation_record_digest_sha256` | Detached — NOT contained in this record by construction (§6.3: a record cannot contain its own digest). Computed over this file's exact UTF-8 bytes when this record is consumed (e.g. copied into the run bundle's MANIFEST/sign-off); store the value only in detached locations. |
| 13 | `integrity_limits_note` | Quoted verbatim below. |

> Digests in this attestation are integrity references only: they detect
> record tampering but do not authenticate the reviewer's identity or
> independence and are not cryptographic signatures. This attestation is not
> a human signature. Owner approval is a separate, owner-only act and is not
> granted by this verdict.

## `evidence_artifact_digests[]` (reviewed state, commit `56b03c5`)

| sha256 | bytes | path |
|----|----|----|
| `f80ab251b6b3feccfae37d450329da635a46a6bfcb7bdf0c3efd6a915a95904d` | 9702 | `docs/ops/d5-run-preparation/provider-independence-attestation-DRAFT.md` |
| `7e718068d4a88d2dea287278067be32350a9f52ceba23837a7319e461b98c063` | 17430 | `docs/ops/d5-run-preparation/run-day-checklist.md` |
| `fd3dd372f463f8be624573c386bcb0265ed0ead2c95ba15395410a4d4ff52a20` | 5334 | `scripts/copy_out_run_artifacts.sh` (reviewed bytes; superseded by the post-review fix commit `c481501`) |
| `685ced6b07de1001d3763685d0588919deb8168b8232ce63638149bbb3c99796` | 3506 | `scripts/init_evidence_bundle.sh` |

Reviewer procedure-digest note (field 7): the procedure digest was computed
by the operator over the committed record text (the reviewer identified the
procedure by record ID and section during the review).

## What was NOT witnessed (reviewer statement)

The reviewer did not and cannot verify the actual Helius or Alchemy
infrastructure: no RPC call was made to any endpoint, no secret value was
accessed, no provider account records were inspected, and no DNS/network
probing of provider endpoints was performed. No operational action of any
kind was taken (no dispatch, no publication, no on-chain transaction, no
repository writes). `theblock.co` was not directly retrievable (HTTP 403;
disclosed in the draft and corroborated via a second outlet). Whether the
two providers' upstream infrastructures are genuinely independent remains
**UNVERIFIED** and is owner-side evidence (BL-02 / OD-2): provider
account/plan facts and a written independence statement are required before
the attestation can leave DRAFT status.
