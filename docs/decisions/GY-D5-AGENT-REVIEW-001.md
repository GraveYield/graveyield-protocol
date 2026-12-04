# GY-D5-AGENT-REVIEW-001 — Independent Agent-Review Amendment (D5 Gate 9)

- **Decision ID:** `GY-D5-AGENT-REVIEW-001`
- **Amends:** the reviewer-appointment step of the D5 run-preparation flow
  (`docs/ops/d5-run-preparation/run-day-checklist.md` RC-0.1, OD-1/B-1) and the
  review-related evidence fields of `evidence-bundle-template.md`
- **Date:** 2026-12-04 (UTC+8)
- **Status:** OWNER-DIRECTED — documentation formalization authorized; implementation-level changes where applicable
- **Supersedes:** the mandatory **human** reviewer-appointment requirement ONLY. It does not rewrite any historical owner decision or audit record, and it does not weaken D5 gate 9.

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
`reviewer_attestation.independent-agent` variant of schema
`gy.locker-screening.v2` (enforced by `scripts/validate-locker-docs-schemas.py`,
negative matrix T8/T9) and are the required content of the bundle's
`06-review/` records and the MANIFEST `review` object:

| # | Field | Purpose |
|----|----|----|
| 1 | `reviewer_kind` = `independent-agent` | Distinguishes the agent attestation from a human countersignature. |
| 2 | `reviewed_at` | UTC completion timestamp of the review. |
| 3 | `agent_identity` | Which agent performed the review (agent product/instance identity). |
| 4 | `agent_model_version` | Model/version string, sufficient to re-run the same agent configuration. |
| 5 | `reviewer_invocation_identity` | The specific fresh-context invocation that performed the review — distinguishes it from the producer/operator invocation and from other invocations of the same agent. |
| 6 | `review_scope` | What was reviewed: artifact(s), procedures re-executed or sampled, evidence accepted on records alone, and the explicit "what was NOT witnessed" statement. |
| 7 | `review_procedure` (name, version, `digest_sha256`) | The review procedure/rubric applied and the exact text version used. |
| 8 | `evidence_bundle_digest_sha256` | SHA-256 of the exact evidence bundle (or bundle manifest) reviewed. |
| 9 | `evidence_artifact_digests[]` (name, `sha256`) | SHA-256 of each individual evidence artifact reviewed. |
| 10 | `findings` | The findings recorded by the review. |
| 11 | `verdict` | The verdict reached. A verdict never constitutes owner approval. |
| 12 | `attestation_record_digest_sha256` | SHA-256 of the durable attestation record the object summarizes — recomputable later to establish whether the record has changed since the attestation was produced. |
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
