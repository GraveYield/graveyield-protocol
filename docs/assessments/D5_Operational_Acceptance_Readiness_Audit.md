# GraveYield — D5 Operational Acceptance Readiness Audit

**Date:** 2026-12-03 · **Type:** read-only, source-backed readiness audit · **Governing document:** GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1.4, Section 5.2 acceptance requirements (as enumerated in the audit mandate; the roadmap file itself is owner-provided and is not present in any audited repository — it is cited by D6-ODR-001 v1.4 and D6 spec v1.16-draft as "owner-provided and located, D5 operational acceptance recorded as pending — §2, Clarification D").

**Constraints honored:** no production producer execution, no artifact publication or replacement, no deployment, no configuration change, no on-chain write; `GY_CLAIMS_ACTIONABILITY_GATE` untouched (verified OFF); no secrets requested, exposed, or copied (all credentials identified by configuration name and ownership only); no source files modified; no PRs created or merged. Repository access was read-only (shallow clones + read-only GitHub API).

---

## 1. Current repository HEADs and relevant paths

| Repository | Default-branch HEAD (verified 2026-12-03) | Head commit |
|---|---|---|
| GraveYield/graveyield-protocol | `0de209f576b55b5952232272fc7c337820e2d07a` | Merge PR #130 (d5-sink-ledger-transport), 2026-11-29 |
| GraveYield/grave-indexer | `690c47a5ea2339db5ccfbaad19d0d9e4a76bd805` | Merge PR #12 (d5-independent-snapshot-revalidation), 2026-12-01 |
| GraveYield/salvor-bots | `01a222a064698ecc2bf33c87522aff1fa5e20cb9` | Merge PR #14 (docs/d6-odr-v1.4-attribution-od-37), 2026-12-02 |
| GraveYield/graveyield-console | `17b40451e99d9f2bc8f7e8fb0b4f9a39a1ebe7ad` | Merge PR #23 (feat/d6-5-suppression-watchlist), 2026-12-03 |

Relevant implementation paths (all verified in the clones):

- **Rust producer (approved, sole production producer):** `graveyield-protocol/snapshotter/` — crate `grave-snapshotter`, workspace member (`Cargo.toml:12-13`). Modules: `rpc.rs` (source fetch), `builder.rs` (9-step deterministic build), `tree.rs` (Merkle), `artifact.rs` (sealed artifact v2 + `verify_integrity`), `sink_ledger.rs`, `locked.rs` (UNCX lock parsing), `source.rs`, `model.rs`, `error.rs`. CLI: `snapshotter/src/bin/grave-snapshotter-cli.rs` (single run mode; flags `--url --pool --amm --lp-mint --out --commitment --lock-evidence rpc [--sink-ledger]`).
- **Producer workflow:** `graveyield-protocol/.github/workflows/claims-snapshot.yml` — `workflow_dispatch` only, gate refuses any `github.ref` other than protected `refs/heads/main` (yml:89-106), aborts fail-closed if `SNAPSHOTTER_RPC_URL` secret is absent (yml:134). Spec: `graveyield-protocol/docs/claims-snapshot-workflow.md`.
- **Independent revalidation:** `grave-indexer/src/claimsRevalidation.ts` (1,282 lines) + `src/claimsRevalidationCli.ts` (`claims:revalidate`; env `GY_REVALIDATION_RPC_URL`, fail-closed).
- **Publication:** `grave-indexer/.github/workflows/publish-claims-artifact.yml` (dispatch-only, serialized via concurrency group `claims-artifact-publication`, `--handoff-only` pre-flight then full publish) + `src/claimsPublication.ts` (`runClaimsPublicationSequence`), `src/claimsProducerHandoff.ts`, `src/claimsStablePointer.ts` (moves the production stable pointer `claims-artifact-prod`).
- **Consumer/readback:** `graveyield-console/src/lib/gy/claimsStablePointer.ts` / `claimsStablePointerResolver.ts` / `claimsSource.ts` (digest + byte-length verified stable-pointer resolution; `verifyDistributionIntegrity` on every request), `src/app/api/gy/claims/route.ts`.
- **Governance records:** `salvor-bots/docs/specs/D6_Owner_Decision_Record.md` (GY-D6-ODR-001 v1.4 — §6 "D5 operational acceptance — still pending", the seven acceptance checks), `salvor-bots/docs/specs/D6_Implementation_Specification_v1_16_draft.md` (§11.5 D5 gate, §20.1 outstanding supply), `salvor-bots/docs/D6-0_CONFIGURATION_AND_INVENTORY.md`, `salvor-bots/docs/ops/CLAIMS-SNAPSHOT-PRODUCTION.md` (Rust producer declared sole production producer; TS `snapshotLpHolders()` structurally unauthorized), `graveyield-protocol/docs/ops/GY-OPS-RB-05.md` (manual locker-screening runbook, owner-ratified, dual operator/reviewer signature).

**Terminology note:** inside the repositories, "D5" as the acceptance gate appears only in governance records (salvor-bots). The producer-to-publication workflow itself is named "workstream D, I-06 — the D3→D4 claims-artifact producer workflow," with the sink-ledger transport step labeled "D5 sink-ledger transport" (`claims-snapshot.yml:264`). No repository document cites "Roadmap Section 5.2" by number; the gates below are graded against the nine-gate enumeration in the audit mandate, cross-checked against ODR §6's seven checks (they correspond 1:1 plus the fail-closed-evidence and production-execution requirements).

---

## 2. Nine-gate D5 acceptance matrix

Classification legend: **Verified** = inspected operational evidence exists · **Partially verified** = implementation and/or test evidence exists, operational evidence missing · **Not verified** = no sufficient evidence of any kind · **Blocked** = a concrete dependency prevents execution today.

| # | Gate | Classification | Evidence inspected | Precise gap |
|---|---|---|---|---|
| 1 | Genuine production producer execution | **Not verified** (blocked pending owner authorization + inputs) | Producer CLI + workflow implemented and heavily fail-closed; the ONE real controlled dispatch demonstrated to date ran **without** the RPC secret and aborted at the secret gate (negative path only) — `claims-snapshot-workflow.md:3-10` ("prepared, not operational… the positive path has NOT been demonstrated yet"); ODR §6 and D6-0:127 record D5 pending | No genuine governed-input run has ever been dispatched: `SNAPSHOTTER_RPC_URL` secret not confirmed present; governed sink-ledger input and pool/AMM/LP-mint production parameters not supplied; owner dispatch authorization explicitly outstanding (ODR §7: "No actionability-gate activation, Mainnet deployment, or live-chain action is authorized") |
| 2 | Same-run artifact binding and exact-byte/digest verification | **Partially verified** | Provenance sidecar binds `artifact_sha256` + `artifact_byte_length` to `producer_commit_sha`/`run_id`/`run_attempt`/toolchain (`claims-snapshot.yml:248-270`); sink-ledger bytes authenticated by SHA-256 match against provenance `sink_ledger.input_sha256` (yml:264-273); indexer "retrieves the EXACT artifact by producer-run identity and fully re-verifies (digest, byte length, CRC32, claims-grade schema, provenance, Merkle integrity, pool identity)" (`claims-snapshot-workflow.md:17-23`) | Binding logic is exercised by structural/workflow tests only (`sdk/test/claimsSnapshotWorkflow.test.ts`); never executed on a genuine run. No run manifest exists outside the workflow-generated sidecar |
| 3 | Independent RPC revalidation | **Partially verified** | `claimsRevalidation.ts` re-derives the ENTIRE snapshot (holders via `getProgramAccounts`, supply ×2 with `minContextSlot`, UNCX locks with PDA re-derivation, custody resolution, exclusions, sink-ledger digest, independent TS Merkle implementation "written from the published convention, NOT imported from the SDK or the Rust tree" — `:27-30,130-272`) against the exact artifact bytes; standalone CLI; `GY_REVALIDATION_RPC_URL` fail-closed, never logged | Never executed against the real chain; all execution evidence is a deterministic **mock** second RPC, explicitly "deterministic-test evidence ONLY" (`test/claimsRevalidation.test.ts:7-13`). Endpoint independence "is an operational control of whoever configures the secret" (`claimsRevalidation.ts:43-49`) — no independent provider has been selected or attested (owner decision; cf. D6-OD-5/OD-21 pattern) |
| 4 | Snapshot anchor at or after the artifact snapshot slot | **Partially verified** (with an interpretation gap — see below) | Producer pins every read to the anchor slot via `minContextSlot` (`rpc.rs:118-134`; slot 0 aborts, `builder.rs:143-147`); `lock_evidence.anchor_slot == snapshot_slot` enforced (`artifact.rs:491-496`; console `claimsContract.ts:475-478`); revalidation fails closed on `anchor-behind-snapshot` (`claimsRevalidation.ts:916-922`) | No operational execution. **Interpretation gap:** NO on-chain anchor transaction exists anywhere in the four repos — anchoring is implemented purely as an RPC read-consistency construct, and the docs explicitly disclaim on-chain guarantees (`CLAIMS_PUBLICATION.md:669-680`). If Roadmap §5.2 intends an on-chain anchor, that is an **implementation gap**; owner must confirm the intended reading |
| 5 | Complete holder, balance, LP supply, Merkle root, leaf, proof reconciliation | **Partially verified** | Producer: completeness gate Σ balances == supply (`builder.rs:154-165`), supply-drift fail-closed gate (`:167-190`), closing identity `entries + sink_exclusions == enumerated == supply` (`:31-33`), claims-grade `verify_integrity` self-check before write (`cli.rs:348`). Revalidator: independent full re-derivation + per-leaf/proof re-fold and count/depth checks (`claimsRevalidation.ts:1144-1210`) | Zero operational executions. **Operational completeness risk to be evidenced:** producer holder enumeration is a single unpaginated `getProgramAccounts` (`rpc.rs:303-328`); the owner-ratified runbook requires pagination limitations to be recorded and makes an incomplete query ineligible for PASS (`GY-OPS-RB-05.md:67`). Per the audit constraint, no claim is made that supply pinning proves complete enumeration — completeness must be evidenced at run time (response context, account counts, dual-provider agreement) |
| 6 | Sink, custody, locker, exclusion reconciliation | **Partially verified** | Producer: sink-ledger identity + balance reconciliation (`builder.rs:202-265`), governed-exclusion gate (`:134-138`), locked-LP custody resolution by exact-balance match with `custody_owner_overrides` (`:303-386`); revalidator independently re-derives UNCX locks, PDA bindings, custody methods (`exact_balance_match`/`explicit_override`), exclusions, and the sink-ledger digest binding (`claimsRevalidation.ts:541-555, 993-1142`) | Zero operational executions. **Owner inputs missing:** the governed `sink-ledger.json` content (D-04-A..D governed input — not creatable by the implementers); UNCX is the only `query_authoritative` locker entry in `docs/ops/locker-inventory.json` (others pending manual screening); the manual GY-OPS-RB-05 screening (operator + independent reviewer, dual signature) has not been executed. Minor: `custody_owner_overrides` is hardcoded empty in the CLI (`cli.rs:279`) — overrides are not reachable from the production CLI if ever needed |
| 7 | Exact-byte immutable publication and readback | **Not verified** | Publication machinery complete: `publish-claims-artifact.yml` (dispatch-only, serialized, pre-flight mode), `runClaimsPublicationSequence` (revalidation is a REQUIRED gate before any publication side effect, `claimsPublication.ts:1015-1021`), stable pointer `claims-artifact-prod` moved only by the indexer workflow; console readback is digest+byte-length verified per asset and re-validates `verifyDistributionIntegrity` on every request | **Live check performed 2026-12-03 via the GitHub API: `grave-indexer` has 0 releases and no `claims-artifact-prod` tag.** No publication has ever occurred; no readback has ever been demonstrated. Publication dispatch is separately authorized by design ("as a separately-authorized dispatch") |
| 8 | Demonstrated fail-closed behavior for every specified failure case | **Partially verified** | One REAL negative demonstration: producer dispatch without the RPC secret aborts at the secret gate before any network call (`claims-snapshot-workflow.md:5-9`). Extensive test-level adversarial coverage: indexer 1,485-line battery (wire contract R1/R2, anchor freshness R3, sink-ledger-required R4, adversarial fail-closed cases, publication integration — `test/claimsRevalidation.test.ts`); protocol workflow structural tests; producer in-crate fail-closed gates (commitment rejection, supply drift, slot-0, malformed ledger abort) | Only the secret-gate case is demonstrated **operationally**. Anchor-behind-snapshot, supply drift, holder mismatch, sink-ledger digest mismatch, truncated/incomplete enumeration, source unavailability, and publication-path failures are demonstrated in tests only — which the ODR explicitly excludes as acceptance evidence ("Merged PRs, green CI, mocked workflows, and synthetic runs are explicitly not acceptance evidence", ODR §6) |
| 9 | Independent review and retained evidence | **Not verified** | Mechanism fully specified: acceptance recorded via `GY_D6_D5_ACCEPTANCE_REF` against the owner-maintained decision record (D6-OD-15, "Owner Approved — Default Accepted"); ODR §6 item 7 requires independent reviewer verification and sign-off; RB-05 establishes the dual-signature precedent with retention "certification lifetime plus at least two years" | No reviewer is appointed; no D5 acceptance record, evidence bundle, or `GY_D6_D5_ACCEPTANCE_REF` value exists anywhere (verified by repo-wide search — no report/drill/evidence/acceptance files in salvor-bots; 0 releases in grave-indexer) |

**Matrix summary:** 0 Verified · 6 Partially verified (all six share the same root gap: the positive path has never been executed operationally) · 2 Not verified · 1 Not verified/Blocked on owner inputs. The uniform pattern is: **implementation is complete and unusually rigorous; operational evidence is entirely absent** — consistent with the repos' own status statements (`claims-snapshot-workflow.md:3-10`; spec v1.16 §20.1).

---

## 3. Required prerequisites (by category)

**Infrastructure / secrets (owner-provisioned; identified by name only — no values requested or included):**

| # | Item | Where | Owner of the value |
|---|---|---|---|
| I-1 | `SNAPSHOTTER_RPC_URL` — mainnet-beta RPC endpoint for the producer (may be credential-bearing; workflow never logs it) | graveyield-protocol repo/actions secret | Owner / ops |
| I-2 | `GY_REVALIDATION_RPC_URL` — a **genuinely independent** second RPC provider (same provider as I-1 is explicitly NOT independent, `claimsRevalidation.ts:43-49`) | grave-indexer secret | Owner / ops |
| I-3 | `GY_CLAIMS_PRODUCER_TOKEN` — cross-repo token scoped to `actions:read` only (producer-run retrieval) | grave-indexer secret | Owner / ops |
| I-4 | `GY_CLAIMS_GITHUB_TOKEN` — publication rights in grave-indexer (release + `claims-artifact-prod` tag move) | grave-indexer secret | Owner / ops |
| I-5 | Protected `refs/heads/main` on graveyield-protocol (workflow dispatch gate requires it — yml:89-106) | Repo settings | Owner |
| I-6 | Console production configuration for readback: `GY_CLAIMS_GITHUB_REPO` (stable-pointer topology) on the production deployment — **with `GY_CLAIMS_ACTIONABILITY_GATE` left OFF** | Console deployment env | Owner / ops |

**Configuration / governed inputs:**

- C-1: production parameters `--pool`, `--amm`, `--lp-mint` and the `--commitment` choice (`confirmed` or `finalized`; `processed` is rejected, `rpc.rs:80-107`) — owner decision.
- C-2: the governed `sink-ledger.json` content (schema `gy.sink-ledger.v1`, D-04-A..D fields) — an owner-governed input, not derivable by implementers.
- C-3: completed manual locker screening per GY-OPS-RB-05 (operator + independent reviewer double execution; produces the authoritative custody determinations) — requires the operator/reviewer pair and UNCX endpoint availability.
- C-4: provider-independence attestation for I-1 vs I-2 (record which provider, ownership, and why they are independent — the revalidator records only the endpoint KIND, `public-rpc|private-rpc`).

**Owner decisions (explicitly outstanding; nothing invented here):**

- O-1: authorize the genuine producer dispatch (an operational action; ODR §7 authorizes none).
- O-2: select and attest the two RPC providers (primary + independent secondary).
- O-3: confirm the intended reading of gate 4 — RPC read-consistency anchor (as implemented) vs an on-chain anchor transaction (not implemented anywhere). This is the only potential **implementation** gap found.
- O-4: choose `confirmed` vs `finalized` commitment for the production run.
- O-5: authorize the publication dispatch separately (by design a distinct authorization).
- O-6: appoint the independent reviewer and define the evidence-retention location/duration.
- O-7: after acceptance, record `GY_D6_D5_ACCEPTANCE_REF` in the owner-maintained decision record (D6-OD-15 mechanism). **Not before** — the D6 console gate fails closed while it is unset.

**External dependencies:** UNCX locker program reachability from both RPC endpoints; `getProgramAccounts` response completeness at mainnet scale on both providers (pagination limitations must be recorded per RB-05:67); upstream derivation of the sink ledger; GY-OPS-RB-05 screening completion (C-3).

**Evidence/sign-off gaps:** the entire bundle (§5) plus reviewer sign-off and the owner acceptance record.

---

## 4. Dependency-ordered execution plan (what must be supplied/completed before a genuine run)

```
Phase 0 — Owner decisions (O-1..O-6; C-1 commitment choice; O-3 gate-4 interpretation)
   └─ blocks everything below; no operational step may precede explicit authorization
Phase 1 — Infrastructure & secrets (I-1..I-5; C-4 provider-independence attestation)
   └─ verify without exposing values: secret PRESENCE is confirmed by the workflows'
      fail-closed gates themselves (producer aborts if SNAPSHOTTER_RPC_URL is absent;
      revalidator fails closed if GY_REVALIDATION_RPC_URL is absent)
Phase 2 — Governed inputs (C-2 sink ledger; C-3 locker screening per GY-OPS-RB-05,
          producing custody determinations)
Phase 3 — Producer dispatch (O-1 + I-1 + C-1/C-2 present): run claims-snapshot.yml on
          main → claims-artifact.json + claims-artifact-provenance.json + sink-ledger.json
          (Actions run artifacts, retention 30 days — copy into the evidence bundle
          immediately; 30-day retention alone does NOT satisfy §5 evidence retention)
Phase 4 — Independent revalidation (I-2): standalone claimsRevalidationCli against the
          EXACT artifact bytes, or via the publication sequence's required
          `revalidate-independent` gate → claims-artifact-revalidation.json evidence
Phase 5 — Reconciliation review + independent reviewer verification (O-6): holder/
          balance/supply/merkle/leaf/proof + sink/custody/locker/exclusion + all
          fail-closed demonstrations, against §5.2 and ODR §6 checks 1-5
Phase 6 — Publication dispatch (O-5 + I-3/I-4): publish-claims-artifact.yml → exact-byte
          release assets + claims-artifact-prod stable pointer move (serialized)
Phase 7 — Readback: resolve refs/tags/claims-artifact-prod from a clean client, verify
          digest + byte length + sidecar + verifyDistributionIntegrity; console
          stable-pointer mode with GY_CLAIMS_ACTIONABILITY_GATE=OFF (I-6)
Phase 8 — Evidence bundle assembly (§5) → reviewer sign-off → owner acceptance record
          → set GY_D6_D5_ACCEPTANCE_REF (O-7)
Phase 9 — SEPARATE tracks (do not conflate): D6-5 local-fork drill D6-A-6.10 and
          D6-4 operational acceptance proceed under their own spec sections
          (v1.16 §17.6, §20.1); GY_CLAIMS_ACTIONABILITY_GATE activation remains
          blocked behind D6-5 acceptance per D6-OD-13 — untouched here
```

**Objective-6 answer (can the approved producer execute a genuine run today?):** The Rust producer itself contains no mocks, no synthetic artifacts, and no TypeScript fallback — grep of `snapshotter/src` for `todo|unimplemented|mock|synthetic|devnet` matches zero production lines; the TypeScript `snapshotLpHolders()` path is structurally barred from production (`CLAIMS-SNAPSHOT-PRODUCTION.md`, enforced `ExecutionPipeline` boundary). A genuine run is therefore **executable** once Phases 0-2 are supplied — but it cannot be *scheduled* today: the dispatch authorization, the RPC secrets/providers, the governed sink ledger, and the locker screening do not yet exist. CI success and merged PRs prove none of the nine gates and are explicitly excluded as acceptance evidence by ODR §6. Two unverified operational assumptions remain even after Phases 0-2: enumeration completeness at mainnet scale (single unpaginated `getProgramAccounts` — must be evidenced per RB-05, and supply pinning does NOT prove completeness) and genuine endpoint independence (configurable, not technically enforceable).

---

## 5. Proposed evidence bundle structure (for independent review and owner acceptance)

```
d5-acceptance-evidence-<run-date>/
├── MANIFEST.json                     # bundle digest (SHA-256 per file), roadmap §5.2
│                                     # gate checklist with per-gate PASS/FAIL + refs
├── 01-producer-run/
│   ├── claims-artifact.json          # exact bytes (the sealed artifact v2)
│   ├── claims-artifact.sha256        # + .bytes (byte length) sidecars
│   ├── claims-artifact-provenance.json
│   ├── sink-ledger.json              # exact bytes; digest bound to provenance
│   ├── workflow-metadata.json        # run_id, run_attempt, head_sha (= github.sha),
│   │                                 # toolchain, build flags (--release --locked)
│   └── ci-log.txt                    # full producer workflow log (secret-redacted)
├── 02-revalidation/
│   ├── claims-artifact-revalidation.json   # graveyield.claims-revalidation.v1
│   │                                 # (artifact_sha256, anchor_slot vs
│   │                                 #  snapshot_slot, supply reads, enumeration
│   │                                 #  totals, lock totals, merkle root/leaves/
│   │                                 #  depth, sink digest, endpoint KIND, checks)
│   ├── revalidation-cli-log.txt      # secret-redacted (URL never logged by design)
│   └── provider-independence-attestation.md  # C-4/O-2: providers, ownership,
│                                      # why independent (no URLs with credentials)
├── 03-reconciliation/
│   ├── reconciliation-report.md      # holder/balance/supply/merkle/leaf/proof
│   │                                 # cross-checks + enumeration-completeness
│   │                                 # evidence (account counts, GPA response
│   │                                 # context, pagination limitations per RB-05:67)
│   └── custody-locker-report.md      # UNCX lock records, custody resolution,
│                                     # exclusions; RB-05 screening artifacts
├── 04-fail-closed-demonstrations/
│   ├── operational-cases.md          # each specified failure case with the real
│   │                                 # run/refusal evidence (secret-gate demo is
│   │                                 # already banked; anchor-behind-snapshot,
│   │                                 # drift, digest mismatch, sink-required,
│   │                                 # source-down, incomplete enumeration)
│   └── test-coverage-index.md        # cross-reference to test-level coverage
│                                     # (supplementary only — not acceptance)
├── 05-publication-readback/
│   ├── release-evidence.json         # release id/tag claims-artifact-prod, asset
│   │                                 # digests, byte lengths, CRC32
│   ├── readback-report.md            # clean-client resolution of the stable
│   │                                 # pointer → exact-byte verification →
│   │                                 # verifyDistributionIntegrity result;
│   │                                 # console posture (gate OFF, d5-ref pending
│   │                                 # until §Phase 8)
├── 06-review/
│   ├── independent-review-report.md  # reviewer identity (GitHub identity),
│   │                                 # per-gate verdicts, explicit statement of
│   │                                 # what was NOT witnessed
│   └── sign-off.md                   # dual-signature record (RB-05 precedent)
└── 07-owner-acceptance/
    └── D5-ACCEPTANCE-RECORD.md       # owner decision record; its reference value
                                      # becomes GY_D6_D5_ACCEPTANCE_REF (OD-15)
```

Retention: certification lifetime plus at least two years (matching the ratified RB-05 retention rule); Actions artifacts (30-day retention) must be copied out at Phase 3.

---

## 6. Explicit blockers and owner decisions required

**Hard blockers (no run can be scheduled until resolved):**

1. O-1 — no authorization for any operational execution exists (ODR §7 explicitly reserves this to the owner). *This audit requested none; nothing was executed.*
2. I-1/I-2 — the two RPC endpoints (and the I-2 independence attestation) are unconfirmed; the workflows fail closed without them, which is correct behavior, not a defect.
3. C-2 — the governed sink ledger does not exist as a supplied input.
4. C-3 — the GY-OPS-RB-05 manual screening (operator + independent reviewer) has not been executed; custody determinations are prerequisites for gate 6.
5. O-6/I-5 — no independent reviewer appointed; reviewer also needed for C-3.
6. O-3 — gate-4 interpretation: the implemented anchor is an RPC read-consistency construct; no on-chain anchor transaction exists in any repo. If §5.2 requires an on-chain anchor, that is an implementation gap to be scoped before Phase 3.

**Owner decisions (values deliberately not invented):** pool/AMM/LP-mint identifiers, commitment level, provider selection, reviewer identity, retention location, publication-dispatch authorization, and — only after full acceptance — the `GY_D6_D5_ACCEPTANCE_REF` value.

**Non-blockers worth recording:** `custody_owner_overrides` unreachable from the CLI (`cli.rs:279` — matters only if overrides are ever needed); subagent-reported stale submodule pin text in grave-indexer README (`c08ccae…` vs `2a8aac19` description) — documentation hygiene only; Actions artifact 30-day retention vs evidence-retention requirement.

---

## 7. Conclusion

**NOT READY to schedule the genuine D5 producer run.** Reasons, in dependency order:

1. **Authorization is absent by design** — every operational step (dispatch, publication, gate activation) is owner-gated and currently unauthorized (ODR §7; workflow main-ref gate; separately-authorized publication dispatch).
2. **Operational inputs do not exist** — RPC secrets/providers, governed sink ledger, completed locker screening, reviewer appointment: all fail-closed prerequisites, none supplied.
3. **Zero operational evidence for every gate** — 6 of 9 gates are Partially verified solely on implementation + test evidence; gates 1, 7, 9 have no operational evidence at all. Verified live today: 0 releases and no `claims-artifact-prod` tag in grave-indexer; the only real dispatch ever run was the negative secret-gate demonstration. The repositories' own status statements agree ("prepared, not operational"; ODR §6; spec v1.16 §20.1).
4. **One potential interpretation gap** (O-3) should be resolved before scheduling, since it could require implementation work (on-chain anchoring).

The engineering posture is genuinely strong — fail-closed by default throughout, honest status statements, and no mock/fallback paths in the production chain — but per the mandate and ODR §6, none of that constitutes acceptance evidence. The readiness verdict is therefore conditional and positive: **once Phases 0-2 (decisions, secrets/providers, governed inputs, screening) are supplied, the approved Rust producer can execute a genuine run without mocks, synthetic artifacts, or TypeScript fallback**; the end-to-end path to publication and readback is implemented and gated. Nothing blocks beyond the listed owner inputs.

**Separate outstanding work, kept distinct per the mandate:** D6-5 local-fork acceptance drill **D6-A-6.10** (proposed only, spec v1.16 §17.6 — not implemented, not executed), **D6-4 operational acceptance** (planned PR 5, no implementation record), and **D6-5/D6 acceptance itself** (spec §20.1: all acceptance tests proposed, nothing executed). `GY_CLAIMS_ACTIONABILITY_GATE` remains **OFF** everywhere (verified: unset in all committed config; default fails closed to `off`, `claimsSource.ts:399-401`) and stays blocked behind D6-5 acceptance per D6-OD-13.

**Proposed next actions (awaiting explicit owner authorization; no execution performed or scheduled by this audit):**
1. Owner resolves O-1..O-7 and the gate-4 interpretation (O-3) — the single highest-leverage decision.
2. Owner/ops provisions I-1..I-5 and attests provider independence (C-4).
3. Owner/implementers produce the governed sink ledger (C-2) and schedule the GY-OPS-RB-05 screening with the appointed reviewer (C-3).
4. On explicit owner authorization, execute Phases 3-8 in dependency order, assembling the §5 evidence bundle as each phase completes.
5. Schedule D6-A-6.10 and D6-4 acceptance as their own tracks; neither may borrow D5 evidence, and D5 acceptance may not borrow D6 evidence.

---

*Audit method note: all findings above were verified against the default-branch clones listed in §1 (read-only) plus live GitHub API checks (release/tag existence) on 2026-12-03. Credentials were referenced by configuration name only; the access token used for the read-only clones was session-provided and was never written to any file, deliverable, or output. The roadmap v1.4 document itself was not available in any audited repository; the nine gates were graded against the mandate's enumeration, cross-checked against ODR §6's seven acceptance checks (which they subsume).*
