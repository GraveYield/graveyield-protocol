# D5 fail-closed demonstration matrix (blocker-closure plan Track A-3)

- **Version:** 1.0.0 (demonstration PLAN; no demonstration is executed by this document).
- **Source of the ten classes:** Roadmap v1.4 §5.2 gate 8, verbatim:
  "demonstrate fail-closed behavior for missing artifacts, wrong producer,
  invalid workflow identity, digest mismatch, stale or older anchor,
  incomplete enumeration, supply drift, sink-ledger mismatch, RPC failure,
  and publication/readback failure."
- **Evidence vocabulary:** TEST = unit/integration battery (deterministic
  mocks where applicable) — supplementary only; OPERATIONAL = genuine
  run/refusal evidence captured in the authorized run window. Per ODR §6
  (salvor-bots `docs/specs/D6_Owner_Decision_Record.md`): "Merged PRs, green
  CI, mocked workflows, and synthetic runs are explicitly not acceptance
  evidence." Every §5.2 gate-8 class therefore still needs an operational
  demonstration; the test batteries below establish that the fail-closed
  logic exists and is exercised, never that operations were demonstrated.

## Constraints on every demonstration (inherited, not weakened)

1. Demonstrations must not weaken fail-closed behavior anywhere — a demo
   that requires relaxing a gate is invalid and must be redesigned.
2. Negative producer dispatches are permitted only as controlled,
   owner-authorized negative-path dispatches inside the authorized run
   window (e.g., the historical secret-gate abort; R-6 re-bank).
3. Read-only demonstrations (fixtures against the revalidator CLI, handoff
   pre-flight refusals) touch no chain state, create no releases, move no
   pointers, and perform zero publication writes (the handoff performs zero
   writes by design).
4. Publication-path demonstrations require the separately-authorized
   publication dispatch (OD-6/B-7) or its `--handoff-only` pre-flight mode.
5. No demonstration uses, prints, or records any secret value or
   credential-bearing URL.

## Matrix

Legend: Coverage — TESTED (battery exists, adversarial) / STRUCTURAL
(workflow-shape pins) / NONE-noted. "Operational demo required?" is YES for
every class (ODR §6), with the method and the run-window step where it rides
along (run-day checklist IDs).

| # | Failure class | Test condition (how induced) | Expected fail-closed behavior | Implementation boundary (verified at baseline HEADs) | Existing automated coverage | Operational demo required? / method | Evidence to capture |
|---|---|---|---|---|---|---|---|
| 1 | Missing artifacts | Producer produces nothing / upload incomplete; handoff queries a run with no matching artifact, an expired artifact, ambiguous (multi-match) name, or oversized payload | Producer-side post-run gate aborts before upload; every upload uses `if-no-files-found: error` (run fails, never "succeeds empty"); handoff refuses missing/expired/ambiguous/oversized before ANY download, with zero writes | `claims-snapshot.yml` post-run presence gate + upload steps (`:253,263,280`); `grave-indexer` `src/claimsProducerHandoff.ts` (run-scoped listing, exactly-one-match, expiry, size cap, artifact-run-binding) | TESTED: `sdk/test/claimsSnapshotWorkflow.test.ts` (structural pins), `test/claimsProducerHandoff.test.ts` | YES — pre-flight refusal of a nonexistent/expired run id via `--handoff-only` (read-only, zero writes) inside the authorized publication window (RC-5.1 pre-flight) | Pre-flight refusal log with the machine reason; no partial state |
| 2 | Wrong producer | Artifact offered from a non-trusted repository, fork, or non-pinned producer identity; publication input names a different `producer_identity` | Refusal BEFORE any network write: `TRUSTED_CLAIMS_PRODUCER_REPO`/`TRUSTED_CLAIMS_PRODUCER_BRANCH` pins (`GraveYield/graveyield-protocol`, `main`); `repository.full_name` AND `head_repository.full_name` must both match; `PINNED_CLAIMS_PRODUCER_IDENTITY` = `grave-snapshotter-cli` enforced inside the publication sequence with ZERO store interactions | `src/claimsProducerHandoff.ts` (pinned constants); `src/claimsPublication.ts` R1-04 gate (caller/env cannot repoint the check); verifier-issued authenticity registry (R1-02/R1-03: no test harness can mint a production-accepted handoff) | TESTED: `test/claimsProducerHandoff.test.ts`, `test/claimsPublication.test.ts` (R1-04/R1-05 batteries), `test/claimsHandoffTrustedBoundary.test.ts` | YES — attempt the handoff with a run from another workflow/repo context (read-only pre-flight) in the authorized window (RC-5.1) | Refusal log + the identity fields that mismatched |
| 3 | Invalid workflow identity | Run of a different workflow file, a fork-context ref, a non-`main` ref, or an inactive workflow record | Refusal before any download: immutable numeric `workflow_id` resolved against the registry record (must be `active`, path exactly `.github/workflows/claims-snapshot.yml`, name match); run `path` strictly parsed as `<file>@<ref>` with ref exactly `refs/heads/main` — no substring/prefix matching | `src/claimsProducerHandoff.ts` (numeric id + registry + strict path/ref parse) | TESTED: `test/claimsProducerHandoff.test.ts`, `test/claimsReview.test.ts` (identity lock-step pins) | YES — pre-flight against a non-producer workflow run (read-only) in the authorized window | Refusal log with the parsed-vs-pinned path/ref |
| 4 | Digest mismatch | Artifact bytes altered after verification; zip length/CRC mismatch; revalidation evidence bound to different bytes; ledger bytes ≠ provenance digest | ZIP central-directory + CRC32 failure; byte-length mismatch; `validateRevalidationEvidenceBinding` rejects field-for-field (digest, length, `artifact_snapshot_slot` equality) with ZERO publication side effects; ledger authentication by SHA-256 vs provenance `sink_ledger_input_sha256` fails at the handoff | `src/claimsProducerHandoff.ts` (CRC/length), `src/claimsPublication.ts` (`validateRevalidationEvidenceBinding`, `:1269-1270` in `src/claimsRevalidation.ts`), provenance sidecar binding (`claims-snapshot.yml` provenance step) | TESTED: `test/claimsRevalidation.test.ts` (evidence-binding substitution), `test/claimsProducerHandoff.test.ts`, `test/claimsPublication.test.ts` | YES — tampered-bytes fixture offered to the handoff/readback path (read-only) during the authorized window (RC-5.2/RC-5.4) | Refusal code + the two digests that disagreed |
| 5 | Stale or older anchor | Second RPC serves an anchor slot OLDER than the artifact `snapshot_slot` (fixture artifact whose snapshot_slot is ahead of the served chain state) | Machine-readable `anchor-behind-snapshot` failure BEFORE any subsequent read; equal slot accepted, older rejected even if balances and supply match; both values recorded (`artifact_snapshot_slot`, `anchor_slot`) | `src/claimsRevalidation.ts:910-924` | TESTED: `test/claimsRevalidation.test.ts` R3 battery (equal/greater accepted; older rejected with faithful balances) | YES — stale-anchor fixture against `claimsRevalidationCli` (read-only RPC reads; no producer dispatch) in the authorized window (RC-4.x negative leg) | Evidence record with `decision: "fail"` + `failures[]` carrying `anchor-behind-snapshot`; both slot values |
| 6 | Incomplete enumeration | Enumeration misses accounts (truncated/unpaginated result, filter error, served slot below anchor) | Producer: closing identity `entries_total + sink_exclusions_total == enumerated_total == supply` cannot close; revalidator: per-owner holder/balance comparison mismatches; plain-array GPA response (no `withContext` context slot) refused | Producer `snapshotter/src/builder.rs:31-33` (closing identity) + `:154-165` (Σ balances == supply); revalidator `src/claimsRevalidation.ts` enumeration + `stale-state` on served slot below anchor; wire-contract context enforcement (`:470-516`) | TESTED: `snapshotter/tests/`, `test/claimsRevalidation.test.ts` (incomplete enumeration battery) | YES — completeness evidenced AT RUN TIME during the genuine run (account counts, GPA response context slots, pagination limitations recorded per `GY-OPS-RB-05.md:67`); supply pinning is NOT completeness (preserved trust boundary) | Enumeration totals + context slots + recorded limitations in `03-reconciliation/reconciliation-report.md` |
| 7 | Supply drift | Total supply changes between anchor read and post-enumeration re-read (enumeration spans >1 chain state) | Producer refuses to seal ("nothing may be sealed"); revalidator fails closed on supply disagreement | Producer `snapshotter/src/builder.rs` post-enumeration supply re-read (pinned to anchor, ~`:167-190`); revalidator `initial_supply`/`final_supply` both pinned by `minContextSlot` | TESTED: `snapshotter/tests/`, `test/claimsRevalidation.test.ts` (supply mismatch battery) | YES — observed only in a genuine run (drift is a chain-behavior condition; the operational demonstration is the ×2-read agreement record of the genuine run, plus the mock-battery refusal as supplementary) | Both supply reads with slots in the revalidation record |
| 8 | Sink-ledger mismatch | Empty/whitespace ledger input; malformed/unsupported/duplicate/ambiguous/pool-mismatched ledger; handoff ledger bytes ≠ provenance digest; artifact has governed exclusions but no exact ledger bytes supplied | Input-gate abort before checkout; CLI abort (never degrades); handoff digest authentication fails closed; revalidator `sink-ledger-required` failure — provenance metadata alone is NEVER sufficient; no CLI flag/env var exists to supply a substitute ledger (production path cannot omit it) | `claims-snapshot.yml` input gate (`:116`) + CLI validation; handoff ledger transport (`src/claimsProducerHandoff.ts`); revalidator sink gate (`src/claimsRevalidation.ts:541-555, 993-1142`) | TESTED: `sdk/test/claimsSnapshotWorkflow.test.ts`, `test/claimsRevalidation.test.ts` (sink-ledger-required + binding mismatches), handoff transport tests | YES — negative fixture (mismatched ledger bytes) at the handoff boundary (read-only) in the authorized window | Refusal code + digest comparison recorded |
| 9 | RPC failure | Secret absent; RPC unreachable/timeout/429; malformed wire contract (nested/omitted commitment config; plain-array GPA without `withContext`; missing/non-integer context slot; `processed` commitment) | Producer aborts at the secret gate BEFORE checkout/build/network; revalidator has NO skip path (`GY_REVALIDATION_RPC_URL` absent ⇒ fail-closed, URL never logged); every request shape-validated; commitment validated against `{confirmed, finalized}` before any call | `claims-snapshot.yml:97-137` gates; `snapshotter/src/rpc.rs:80-107` (commitment), `:118-134` (`minContextSlot`); `src/claimsRevalidation.ts:43-49` (independence/URL discipline), wire-contract enforcement (R1/R2) | TESTED: `test/claimsRevalidation.test.ts` (adversarial wire-contract battery); STRUCTURAL: `sdk/test/claimsSnapshotWorkflow.test.ts` | PARTIALLY BANKED — the one existing operational negative (secret-gate abort) is recorded in merged PR documentation but has no live run record (R-6): RE-BANK it in the authorized window (RC-3.5); plus demonstrate revalidator-side fail-closed on missing endpoint (no value read) | Abort log lines (no secrets), failure codes, attempt counts |
| 10 | Publication/readback failure | Draft readback mismatch; duplicate versioned tag; content failure before pointer move; ref race/foreign writer; post-activation failure; consumer digest mismatch | Draft cleanup (loudly surfaced), previous pointer untouched; duplicate tag aborts (immutable identity never overwritten); ALL content failures land BEFORE the stable-ref write (I-05); ref moves verify-then-write with post-write read-back; foreign reference never overwritten (`TERMINAL UNVERIFIED` reported); rollback outcomes machine-readable (`restored` \| `first-publication-removed` \| `foreign-reference-untouched` \| `unverified`); consumer `verifyDistributionIntegrity` refuses digest/length mismatch on every request | `src/claimsPublication.ts` sequence (10 steps), `src/claimsStablePointer.ts` + `rollbackClaimsStableReference`, `test/claimsRollbackGitHubAdapter.test.ts` documents the probe→PATCH residual window; console `src/lib/gy/claimsSource.ts` | TESTED: `test/claimsPublication.test.ts`, `test/claimsRollbackGitHubAdapter.test.ts` (deterministic interleavings; the test that PROVES the probe→PATCH clobber cannot be prevented), console readback tests | YES — zero releases/tags exist today (verified live 2026-12-03); the demonstration rides on the separately-authorized publication dispatch (OD-6/B-7; RC-5.x) and the clean-client readback | Release id/tag, asset digests/CRC32, pointer object, rollback outcome (if any), readback report |

## Coverage summary

- Automated batteries exist for all ten classes and are adversarial in
  design (the indexer battery is 1,485 lines; the producer has in-crate
  fail-closed gates; the workflow shape is pinned by structural tests).
  They are deterministic-mock or structural evidence — supplementary only.
- Exactly ONE class has ever been demonstrated operationally: the producer
  secret-gate abort (class 9 partial). Its run record is not in current
  Actions history (0 runs of `claims-snapshot.yml` ever, verified live
  2026-12-03) — it is accepted as a committed record and re-banked at
  RC-3.5.
- The remaining operational demonstrations are planned to ride along with
  the authorized run window (RC-3..RC-5) rather than scheduled as separate
  negative dispatches wherever the same evidence can be captured safely;
  where a dedicated negative fixture is needed (classes 5, 8, and the
  handoff-side refusals of 1-4), the method is read-only against fixtures
  or pre-flight modes that perform zero writes.
- Nothing here weakens a gate, substitutes a mock for an operational
  demonstration, or marks any gate PASS. The matrix is the plan; the
  evidence will exist only after the authorized run and reviewer
  verification (gates 8 and 9).

## Cross-references

- Bundle placement and capture format: [`evidence-bundle-template.md`](evidence-bundle-template.md) §1 (`04-fail-closed-demonstrations/`).
- Run-window sequencing: [`run-day-checklist.md`](run-day-checklist.md) Phases 3-5.
- Governing texts: Roadmap v1.4 §5.2 item 8; blocker-closure plan §3 gate 8
  row, §6 Track A-3; parent audit §2 gate 8 row; ODR §6 evidence-exclusion
  rule; `GY-OPS-RB-05.md` §5 fail-closed conditions.
