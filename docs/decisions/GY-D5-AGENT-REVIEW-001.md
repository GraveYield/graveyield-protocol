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
   independent-review-report.md` and `06-review/sign-off.md`): reviewer
   identity, invocation identity, repository HEADs reviewed, per-gate verdicts
   with evidence references, and digests of everything reviewed, such that a
   third party can re-run the same checks from the same evidence.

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
