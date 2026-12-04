# GY-D5-AGENT-REVIEW-001 — Independent Agent-Review Amendment (D5 Gate 9)

- **Decision ID:** `GY-D5-AGENT-REVIEW-001`
- **Amends:** the reviewer-appointment step of the D5 run-preparation flow
  (`docs/ops/d5-run-preparation/run-day-checklist.md` RC-0.1, OD-1/B-1) and the
  review-related evidence fields of `evidence-bundle-template.md`
- **Date:** 2026-12-04 (UTC+8)
- **Status:** OWNER-DIRECTED — documentation formalization authorized; implementation-level changes where applicable
- **Supersedes:** the mandatory **human** reviewer-appointment requirement ONLY. It does not rewrite any historical owner decision or audit record, and it does not weaken D5 gate 9.
- **Revision 2 (2026-12-04):** (a) the `gy.locker-screening.v2` reviewer contract is tightened — `reviewer_kind` is fixed to the single value `independent-agent`; a human reviewer identity or countersignature is no longer representable in a v2 attestation and cannot satisfy the v2 reviewer requirement (the human countersignature remains only the historical `gy.locker-screening.v1` contract for runbook v1.0.0 artifacts, whose meaning is not redefined). (b) §6 added: normative, non-circular digest calculation boundaries for `evidence_bundle_digest_sha256` and `attestation_record_digest_sha256`, with committed test vectors and CI enforcement.

## 1. What the owner directed

The owner has directed that the previous requirement to appoint a mandatory
**human** independent reviewer for D5 operational acceptance be replaced by an
**independent agent-review process**. The substance of Roadmap v1.4 D5 gate 9
— *independent review of the run evidence* — is UNCHANGED: review still happens,
by a reviewer that is genuinely independent of the producer/operator.

## 2. Requirements of the independent agent-review process

The reviewer must satisfy ALL of the following, which are restated here as the
controlling policy:

1. **Separate reviewer identity.** The reviewer is an agent instance distinct
   from the producer/operator agent: different execution context, not
   resumable into, and not sharing session state or memory with, the agent
   that produced, dispatched, or published anything under review.
2. **Separate invocation and fresh context.** The review runs in its own
   invocation with fresh (empty) context. The reviewer receives the evidence
   bundle and pointers, not the producer's working transcript, assumptions, or
   conclusions.
3. **Read-only evidence.** The reviewer verifies from read-only evidence:
   repository HEADs, workflow run records, artifact digests, revalidation
   records, publication identity, CI/test logs. The reviewer never performs
   operational actions and holds no credentials beyond read access.
4. **Independent verification.** The reviewer re-derives what is re-derivable
   (digests, canonicalizations, anchor comparisons, gate-by-gate verdicts)
   rather than trusting the operator's summary; every gate verdict records
   what was independently re-checked and what was accepted on records alone,
   including the explicit "what was NOT witnessed" statement.
5. **Reproducible attestation record.** The review produces a durable,
   reproducible attestation (existing bundle slots: `06-review/
   independent-review-report.md` and `06-review/sign-off.md`, and the
   structured `reviewer_attestation` object of schema
   `gy.locker-screening.v2` for screening artifacts): reviewer identity,
   invocation identity, repository HEADs reviewed, per-gate verdicts with
   evidence references, and digests of everything reviewed, such that a
   third party can re-run the same checks from the same evidence. The
   required fields are specified in §5.

## 3. Explicit boundaries

- **Not a human signature.** Agent review must never be represented as a human
  signature, human sign-off, or personal certification. Attestation records
  name the reviewing AGENT and its invocation identity; they must not borrow
  human-authorization language or formats that imply a natural person signed.
- **No producer self-review.** The agent that executed the producer run, the
  revalidation, or the publication can never fill the reviewer role, even in a
  later session of the same agent.
- **Owner approvals are NOT displaced.** Owner approval remains required for:
  sink exclusions and their independent review (D-04-D), operational execution
  authorization (dispatch of the producer run, publication), acceptance
  (OD-7/B-8), and every other owner-decision item. Agent review is one
  evidence gate; it does not authorize anything by itself.
- **Historical records untouched.** Existing owner decision records (e.g.,
  `GY-M1-OWNER-DECISIONS-001`, D5 assessment and audit records) are not
  rewritten. Where older documents say "independent reviewer appointed", that
  text is interpreted per this amendment from the date the owner directed the
  change; historical statements are not edited retroactively.

## 4. Effect on D5 gate 9

Gate 9 ("Independent review") remains in force with identical evidentiary
scope (run identifiers, repository HEADs, artifact digests, RPC evidence,
reconciliation outputs, publication identity, CI/test evidence, and reviewer
sign-off). The reviewer role may now be filled by a qualified independent
agent per §2. A D5 acceptance without independent review — agent or human —
remains impossible. D5 remains **implementation merged / operational
acceptance pending**.

## 5. Structured reviewer attestation — required fields (normative)

Every independent-agent review attestation must capture the following fields
in a structured, unambiguous form. They are implemented verbatim as the
`reviewer_attestation` object of schema `gy.locker-screening.v2` (revision 2:
the ONLY permitted attestation shape — `reviewer_kind` is const
`independent-agent`, the full field set is required whenever an attestation is
present, and a human identity or countersignature is rejected; enforced by
`scripts/validate-locker-docs-schemas.py`, negative matrix T8/T10) and are the
required content of the bundle's `06-review/` records and the MANIFEST `review`
object:

| # | Field | Purpose |
|----|----|----|
| 1 | `reviewer_kind` = `independent-agent` | The reviewer kind (revision 2: the ONLY value permitted in a v2 attestation; a human countersignature satisfies only the historical v1 contract and is rejected in v2). |
| 2 | `reviewed_at` | UTC completion timestamp of the review. |
| 3 | `agent_identity` | Which agent performed the review (agent product/instance identity). |
| 4 | `agent_model_version` | Model/version string, sufficient to re-run the same agent configuration. |
| 5 | `reviewer_invocation_identity` | The specific fresh-context invocation that performed the review — distinguishes it from the producer/operator invocation and from other invocations of the same agent. |
| 6 | `review_scope` | What was reviewed: artifact(s), procedures re-executed or sampled, evidence accepted on records alone, and the explicit "what was NOT witnessed" statement. |
| 7 | `review_procedure` (name, version, `digest_sha256`) | The review procedure/rubric applied and the exact text version used. |
| 8 | `evidence_bundle_digest_sha256` | SHA-256 binding the exact frozen pre-review evidence bundle reviewed (recipe: §6.2). |
| 9 | `evidence_artifact_digests[]` (name, `sha256`) | SHA-256 of each individual evidence artifact reviewed. |
| 10 | `findings` | The findings recorded by the review. |
| 11 | `verdict` | The verdict reached. A verdict never constitutes owner approval. |
| 12 | `attestation_record_digest_sha256` | SHA-256 of the durable attestation record the object summarizes — recomputable later to establish whether the record has changed since the attestation was produced (recipe: §6.3). |
| 13 | `integrity_limits_note` (const-pinned) | The mandatory limits statement (§5.1). |

Together, fields 3–9 let a later reviewer establish **which agent invocation**
performed the review, **which exact evidence bundle and artifacts** were
reviewed, and **which review procedure/version** was used; fields 10–12 record
**what findings** were recorded and **what verdict** was reached; field 12
lets the later reviewer establish **whether the attestation record has
changed** since it was produced (recompute the digest and compare).

### 5.1 Integrity limits (must be quoted, not paraphrased)

> Digests in this attestation are integrity references only: they detect
> record tampering but do not authenticate the reviewer's identity or
> independence and are not cryptographic signatures. This attestation is not
> a human signature. Owner approval is a separate, owner-only act and is not
> granted by this verdict.

A content digest provides integrity checking only. It does NOT, by itself:

- authenticate the agent's identity, its model/version claim, or its claim of
  separate invocation;
- prove independence — independence is established by the process facts of
  §2 (separate invocation, fresh context, read-only evidence, no producer
  self-review) plus the owner's acceptance of the review record, not by a
  hash;
- constitute a cryptographic signature under any key.

### 5.2 Owner approvals remain separate

Owner approvals are NOT replaced by, subsumed into, or implied by an agent
verdict. They remain mandatory and owner-only in particular for:

- sink exclusions and their approval identities (D-04-D `approval_identities`);
- operational execution authorization (dispatch of the producer run,
  publication — OD-5/B-6, OD-6/B-7);
- D5 acceptance (OD-7/B-8, `GY_D6_D5_ACCEPTANCE_REF`).

### 5.3 Sink-ledger reviewer field (clarification, no wire-format change)

The governed sink-exclusion ledger (`gy.sink-ledger.v1`,
`snapshotter/src/sink_ledger.rs`) records an `independent_reviewer` identity
string and requires it to be non-empty. The field records the reviewer's
IDENTITY; under this amendment it may record the independent agent reviewer's
invocation identity. The wire format is unchanged — no schema version bump is
required because the field never required a human and the code never verifies
authenticity (module header: those are D-04-D process controls exercised by
the owner and the independent reviewer outside the binary). Owner approval
(`approval_identities`, at least one) is unchanged, separate, and mandatory.

## 6. Digest calculation boundaries (normative, revision 2)

This section defines the exact, non-circular calculation boundaries for the
two review digests. Every rule below is enforced by
`scripts/validate-locker-docs-schemas.py` (matrix D-1..D-9, including the
fail-closed frozen-bundle path-set rejections D-3a..D-3f, T10) against the
committed vectors in `docs/ops/manifest-test-vectors.json` (`bundle_digest_vectors`,
`attestation_record_vectors`). The permitted frozen-bundle path set of §6.2
(the bundle directory specification of `evidence-bundle-template.md` §1) is
enforced FAIL-CLOSED by the digest helper: duplicate paths, `MANIFEST.json`,
anything under `06-review/` or `07-owner-acceptance/`, and any path outside
the directory specification raise a validation error — invalid entries are
never silently filtered out before hashing. A digest provides integrity
checking only: it
does NOT authenticate the reviewer's identity or independence and is NOT a
cryptographic signature (§5.1 limits apply verbatim to every digest in this
section).

### 6.1 Digest computation order (the whole workflow, cycle-free)

The digests are computed in exactly this order. Each step consumes only values
fixed in earlier steps, so no computation depends on a field that contains it:

1. **Freeze.** The operator completes all operational evidence (sections
   `01-producer-run/` … `05-publication-readback/`) and freezes the bundle:
   from this point the frozen files are immutable inputs to the review. The
   freeze point is the emission of the review-dispatch record.
2. **Bundle digest.** `evidence_bundle_digest_sha256` is computed over the
   frozen files only, per §6.2. It exists BEFORE any review record exists.
3. **Review.** The independent agent reviewer (separate invocation, fresh
   context, read-only) reviews the frozen bundle identified by the bundle
   digest, the frozen per-file digest list, and the recipes of this section.
4. **Attestation record.** The reviewer writes
   `06-review/independent-review-report.md` — containing the bundle digest and
   the frozen per-artifact digests (§6.4), findings, verdicts, and the pinned
   integrity-limits note — and MUST NOT contain
   `attestation_record_digest_sha256` (a record cannot contain its own
   digest).
5. **Record digest.** `attestation_record_digest_sha256` is computed over the
   exact final UTF-8 bytes of the report, per §6.3. It is stored ONLY in
   detached locations: the screening artifact's
   `reviewer_attestation.attestation_record_digest_sha256`, the MANIFEST
   `review.attestation_record_digest_sha256`, and `06-review/sign-off.md`.
6. **Attestation completion.** The screening artifact's
   `reviewer_attestation` object is completed (including the record digest)
   and the artifact's RFC 8785 `manifest_sha256` (GY-OPS-RB-05 R7) is
   recomputed. This post-freeze completion is exactly scoped — it changes
   ONLY `reviewer_attestation` and `manifest_sha256` — and is verified by
   rule D-5: the frozen-form digest of the artifact (§6.2 rule 6) is unchanged
   by it, while the artifact's own `manifest_sha256` covers the completed
   state.
7. **MANIFEST finalization.** `MANIFEST.json` is finalized last: its `review`
   object records the bundle digest, the record digest, the frozen per-artifact
   digests, and `signoff_ref` as the PATH `06-review/sign-off.md` only (never
   a hash of sign-off bytes — that would create a sign-off/MANIFEST cycle).
   `MANIFEST.json` contains no field carrying its own digest.
8. **MANIFEST self-digest.** The lowercase-hex SHA-256 of the final
   `MANIFEST.json` bytes is recorded detached, in `06-review/sign-off.md`
   (written last; it is the terminal record of the workflow). `sign-off.md`
   carries no digest of itself; its content is cross-covered by the two
   detached digests it echoes (record digest and MANIFEST self-digest), both
   independently recomputable from retained bytes.

### 6.2 Evidence-bundle digest recipe (`evidence_bundle_digest_sha256`)

**Preimage.** A single JSON object, canonicalized per RFC 8785 (JSON
Canonicalization Scheme — the same canonicalizer, supported subset, and
strict-parsing rules as GY-OPS-RB-05 R7), UTF-8 encoded:

```json
{
  "schema": "graveyield.d5-evidence-bundle-digest.v1",
  "file_count": <integer, exact number of entries>,
  "files": [
    { "path": "<relative POSIX path>", "byte_length": <integer>, "sha256": "<lowercase hex>" }
  ]
}
```

**Boundaries — exact set of files included:**

1. Included: exactly the frozen files under sections `01-producer-run/`,
   `02-revalidation/`, `03-reconciliation/`, `04-fail-closed-demonstrations/`,
   and `05-publication-readback/` that appear in the bundle directory
   specification (`evidence-bundle-template.md` §1). No other file is
   included; hidden files, OS metadata, and editor artifacts are never
   included.
2. **Excluded — `MANIFEST.json` itself.** The MANIFEST's `review` object is
   completed only after the review, so its final bytes do not exist at
   freeze time; including it would be circular. The MANIFEST is instead
   integrity-pinned by its own detached self-digest (§6.1 step 8) and the
   MANIFEST contains no field carrying its own digest.
3. **Excluded — all `06-review/` and `07-owner-acceptance/` records.** These
   post-review records (review report, sign-off, acceptance record) are
   written after the bundle digest exists; excluding them is what makes the
   detached design non-circular: inserting the final attestation into the
   bundle after the digest is computed does NOT change the bytes represented
   by that digest.
4. **Excluded — the reviewer attestation within the screening artifact.**
   The `gy.locker-screening.v2` artifact lives under `03-reconciliation/` and
   is included, but its entry records its **frozen form**: the artifact object
   minus its top-level `manifest_sha256` member and minus its
   `reviewer_attestation` member, RFC 8785 canonicalized. The frozen form is
   exactly the operational content the review covers; the post-review
   completion of `reviewer_attestation` (§6.1 step 6) therefore cannot alter
   the frozen bundle digest, while the completed artifact remains covered by
   its own `manifest_sha256`. For every other included file the entry records
   the digest and length of the exact raw copied bytes.

**Boundaries — what each entry contains.** File names and relative paths
(POSIX form, exactly as in the bundle specification, ASCII), exact byte
lengths, and the lowercase-hex SHA-256 of each file's frozen bytes. File
CONTENTS are included via their content digest, not inlined — this keeps the
preimage canonical and bounded while binding every byte (a content change
changes the content digest and therefore the preimage).

**Canonicalization.** `files[]` entries are sorted by relative path compared
as UTF-8 byte sequences; the whole preimage object is serialized per RFC 8785
(UTF-8, members recursively sorted by UTF-16 code-unit order, ECMAScript
number serialization, JCS string escaping, duplicate member keys rejected at
every nesting level). The digest is the lowercase-hex SHA-256 of those exact
UTF-8 bytes. The `schema` literal self-identifies the preimage format
(domain separation) and `file_count` makes file addition/removal detection
explicit and redundant with the entry list.

**Reviewer identification of the frozen bundle.** The reviewer identifies the
exact frozen bundle it reviewed by (a) `evidence_bundle_digest_sha256`, (b)
the frozen per-artifact digest list (`evidence_artifact_digests[]`, §6.4),
and (c) the MANIFEST self-digest recorded in `06-review/sign-off.md` for the
final MANIFEST state. Any later party can recompute (a) from the retained
frozen files using this recipe alone.

### 6.3 Attestation-record digest recipe (`attestation_record_digest_sha256`)

1. **The record.** The exact bytes of
   `06-review/independent-review-report.md` as retained in the bundle — the
   durable attestation record the structured `reviewer_attestation` object
   summarizes. Markdown is hashed as raw bytes: no canonicalization is
   applied to the record (the record is authored text; canonicalizing it
   would break reproducibility for any renderer). The file is UTF-8; the
   digest is over its exact UTF-8 bytes.
2. **Included bytes.** Every byte of the record file, including all covered
   attestation fields it contains (agent identity, model/version, invocation
   identity, review scope, procedure name/version/digest, bundle digest,
   per-artifact digests, findings, verdicts, per-gate verdicts, the
   "what was NOT witnessed" statement, and the pinned integrity-limits note).
3. **Excluded — the digest itself.** The record MUST NOT contain
   `attestation_record_digest_sha256` or any other field carrying its own
   digest. A record that contained its own digest could never be verified
   (the digest of bytes containing that digest is necessarily different);
   this impossibility is demonstrated by test D-7.
4. **Detached storage.** The digest is stored only OUTSIDE the record: in the
   screening artifact's `reviewer_attestation.attestation_record_digest_sha256`,
   the MANIFEST `review.attestation_record_digest_sha256`, and
   `06-review/sign-off.md`. None of those storage locations is an input to
   the digest computation, so storage cannot change the bytes hashed.
5. **Verification.** A later reviewer recomputes the SHA-256 of the retained
   record bytes and compares with any stored copy; a mismatch proves the
   record changed since the attestation was produced. Modifying ANY covered
   attestation field inside the record invalidates every stored copy of the
   digest.

### 6.4 Per-artifact digests in the attestation (`evidence_artifact_digests[]`)

Each entry's `sha256` is the digest of the frozen form of that artifact as
defined in §6.2 (raw copied bytes for every file except the screening
artifact, whose entry is its frozen-form RFC 8785 digest). The attestation
therefore binds exactly the frozen pre-review bytes the reviewer saw; the
final post-review state of each file is separately covered by the MANIFEST
`artifacts[]` digests and the MANIFEST self-digest.

### 6.5 Non-circularity statement (single coherent design)

The design is a single detached-digest scheme applied consistently: each
digest is computed over bytes that (a) exist before the digest is computed
and (b) do not contain the digest itself. The bundle digest precedes and is
independent of every review record; the record digest is stored only in
detached locations; the MANIFEST contains no self-digest field; sign-off
bytes are never hashed into a record they could influence. No alternative
mechanism (Merkle trees, chained signatures, embedded digests) is introduced.
No digest in this section authenticates a reviewer identity, proves agent
independence, or constitutes a cryptographic signature; the §5.1 integrity
limits apply to all of them.
