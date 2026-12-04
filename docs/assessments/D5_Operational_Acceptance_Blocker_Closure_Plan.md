# GraveYield — D5 Operational Acceptance Blocker-Closure Plan

- **Date:** 2026-12-04 (UTC+8); live repository/API retrieval 2026-12-03T23:33Z.
- **Type:** read-only, source-backed blocker-closure assessment and plan. Documentation/planning only.
- **Governing documents:** GraveYield Revised Engineering and M1 Execution Roadmap v1.4 (committed canonical copy: [`../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md), §§2, 3, 5.2 (D5 required operational acceptance gates), 6); [`../ops/GY-OPS-RB-05.md`](../ops/GY-OPS-RB-05.md); the D5 Operational Acceptance Readiness Audit and its Correction Addendum v1.1 (merged via PR #131); [`../decisions/GY-M1-OWNER-DECISIONS-001.md`](../decisions/GY-M1-OWNER-DECISIONS-001.md).
- **Constraints honored:** no producer dispatch (positive or negative), no deployment, no artifact publication, no on-chain transaction, no configuration change. `GY_CLAIMS_ACTIONABILITY_GATE` untouched — committed parser still fails closed to `off` and no runtime value was read or changed. No secrets requested, read, exposed, or copied: secret **names only** were observed via the Actions-secrets list API; no values were retrieved. All work was read-only cloning plus read-only GitHub API calls, except the committed report itself.
- **Clarification (2026-12-04, dated addendum — historical rows NOT rewritten):** per the owner-directed reviewer-independence amendment [`../decisions/GY-D5-AGENT-REVIEW-001.md`](../decisions/GY-D5-AGENT-REVIEW-001.md), every reviewer requirement in this plan (BL-04, OD-1, B-1, D-2, gate 9) may be satisfied by a qualified independent AGENT reviewer — a separate agent invocation from the producer/operator invocation, with fresh context and read-only evidence, producing the reproducible structured attestation of that record's §5. The "reviewer appointment", "countersignature", and "reviewer identity" wording below records the reviewer-identity and independent-review requirements, NOT a human-appointment requirement. Independent review itself remains mandatory for D5 gate 9 and unchanged in evidentiary scope; owner approvals remain owner-only. Agent review is never represented as a human signature.

---

## 0. Executive conclusion

**D5 remains NOT READY to schedule the genuine producer run.** The verdict of the parent audit (PR #131) is preserved and re-confirmed against the live default-branch HEAD of all five repositories at the timestamps in §1.

What changed since the parent audit (all changes are documentation/traceability, not operational evidence):

1. **Gate-4 interpretation is settled.** Roadmap v1.4 §5.2 gate 4 requires `independent validation anchor slot >= artifact snapshot slot`; an on-chain anchor transaction is **not** required (Addendum v1.1 §4; verbatim gate text verified in the committed roadmap, "D5 — required operational acceptance gates", item 4). The merged `grave-indexer` implementation already enforces exactly this (`src/claimsRevalidation.ts:910-924`, failure `anchor-behind-snapshot`). The parent audit's former owner decision O-3 is **closed**.
2. **Roadmap v1.4 is now committed** as the canonical in-repository copy (PR #131, commit `1803682`; indexed at `docs/README.md:33`). The addendum's documentation-governance finding is closed.
3. **New confirmed configuration blockers (verified live, stricter than the parent audit's "unconfirmed"):**
   - `graveyield-protocol` Actions secrets list is **empty** → `SNAPSHOTTER_RPC_URL` (I-1) is absent; a producer dispatch today would fail closed at the input gate.
   - `grave-indexer` Actions secrets are only `DEVNET_RPC_URL`, `GY_RELEASE_PAT`, `MAINNET_RPC_URL` (names observed, values never read) → `GY_REVALIDATION_RPC_URL` (I-2), `GY_CLAIMS_PRODUCER_TOKEN` (I-3), `GY_CLAIMS_GITHUB_TOKEN` (I-4) are all absent.
   - `graveyield-protocol` `main` is **not branch-protected** (`"protected": false` via the branches API). The producer workflow's ref gate (`claims-snapshot.yml:93-105`) still pins dispatch to `refs/heads/main`, but the "protected main" prerequisite (parent-audit I-5) is not satisfied.
4. **Zero operational movement:** 0 runs of `claims-snapshot.yml` ever (workflow-scoped runs API), 0 releases and 0 tags in `grave-indexer` (live API), no governed sink ledger input, no completed locker-screening artifact, no appointed independent reviewer, no `GY_D6_D5_ACCEPTANCE_REF` value anywhere.

Nine-gate summary: **0 PASS · 6 PARTIAL · 0 FAIL · 3 NOT DEMONSTRATED** (§3). The uniform pattern is unchanged: the implementation chain is complete and fail-closed by construction; operational acceptance evidence does not exist. Nothing in this report constitutes operational acceptance, and none of the merged code, tests, CI runs, or this PR moves any gate to PASS.

---

## 1. Repositories in scope — live HEAD baseline

All five default branches (`main`) fetched live via the GitHub API at **2026-12-03T23:33:04Z–08Z**:

| Repository | Branch | HEAD SHA | HEAD commit subject | Committed |
|---|---|---|---|---|
| GraveYield/graveyield-protocol | `main` | `40a7610512b968a2387a4a0566841114aeb521e2` | Merge PR #131 (docs/d5-audit-records) | 2026-12-03T23:16:36Z |
| GraveYield/grave-indexer | `main` | `690c47a5ea2339db5ccfbaad19d0d9e4a76bd805` | Merge PR #12 (d5-independent-snapshot-revalidation) | 2026-11-29T09:08:50Z |
| GraveYield/salvor-bots | `main` | `01a222a064698ecc2bf33c87522aff1fa5e20cb9` | Merge PR #14 (docs/d6-odr-v1.4-attribution-od-37) | 2026-12-02T07:08:24Z |
| GraveYield/graveyield-console | `main` | `17b40451e99d9f2bc8f7e8fb0b4f9a39a1ebe7ad` | Merge PR #23 (feat/d6-5-suppression-watchlist) | 2026-12-03T02:21:47Z |
| GraveYield/graveyield-site | `main` | `fd9eb69a1711bc0764e82c627750964a38d2daf0` | Merge PR #2 (docs/align-site-with-current-protocol) | 2026-11-15T09:58:59Z |

Historical SHAs cited by the parent audit (e.g., protocol `0de209f…`) are superseded by the table above; every current-state claim in this report was re-verified against these HEADs.

---

## 2. Current D5 implementation path (Task 1)

The production path from producer to consumer, traced at HEAD `40a7610` (protocol), `690c47a` (indexer), `17b4045` (console):

| Stage | Authoritative files | Notes |
|---|---|---|
| Producer (Rust, sole production producer) | `graveyield-protocol/snapshotter/` — crate `grave-snapshotter` (`Cargo.toml:12-13`): `rpc.rs`, `builder.rs`, `tree.rs`, `artifact.rs`, `sink_ledger.rs`, `locked.rs`, `source.rs`, `model.rs`, `error.rs`; CLI `snapshotter/src/bin/grave-snapshotter-cli.rs` | A repo-wide grep of `snapshotter/src` for `todo\|unimplemented\|mock\|synthetic\|devnet` returns **zero production-code matches**. The CLI hardcodes `custody_owner_overrides: Vec::new()` (`grave-snapshotter-cli.rs:279`) — overrides are unreachable from production dispatch (recorded non-blocker, parent audit §6). |
| Producer workflow | `graveyield-protocol/.github/workflows/claims-snapshot.yml` — `workflow_dispatch` only; fail-closed branch gate pins `github.ref == refs/heads/main` (yml:93-105, P125-01); fail-closed input gate for pool/amm/lp_mint/commitment/sink-ledger/`SNAPSHOTTER_RPC_URL` (yml:119-137); sink-ledger transport upload `sink-ledger.json` with `if-no-files-found: error` (yml:263-274, R4/D5); provenance sidecar binds `artifact_sha256`, `artifact_byte_length`, `producer_commit_sha`, `run_id`, `run_attempt`, `sink_ledger_input_sha256` (yml:255-261) | Spec: `docs/claims-snapshot-workflow.md`; its status line remains **"prepared, not operational"** (`docs/claims-snapshot-workflow.md:3-10`). |
| Handoff + independent revalidation | `grave-indexer/src/claimsRevalidation.ts` (1,282 lines), `src/claimsRevalidationCli.ts` (`claims:revalidate`, env `GY_REVALIDATION_RPC_URL`, fail-closed) | Independence is a configuration control, not a technical one (`claimsRevalidation.ts:43-49`): the endpoint must be a genuinely independent provider; only the safe endpoint KIND (`public-rpc`/`private-rpc`) is recorded. Anchor freshness: `anchor >= snapshot_slot` fail-closed, machine-readable `anchor-behind-snapshot` (`claimsRevalidation.ts:910-924`). |
| Publication | `grave-indexer/.github/workflows/publish-claims-artifact.yml` (dispatch-only, serialized via concurrency group; `--handoff-only` pre-flight), `src/claimsPublication.ts` (`runClaimsPublicationSequence` — revalidation is a REQUIRED gate before any publication side effect), `src/claimsProducerHandoff.ts` (retrieves the EXACT artifact by producer-run identity; workflow-identity lock-step `GY_CLAIMS_PRODUCER_WORKFLOW: grave-snapshotter-cli`), `src/claimsStablePointer.ts` (moves `claims-artifact-prod`) | Draft-first: create draft → upload → readback (digest/length/CRC32/full claims-grade re-verification) → immutable publish (`--latest=false`) → atomic pointer move (PR #8 record; `docs/CLAIMS_PUBLICATION.md`). |
| Consumer/readback | `graveyield-console/src/lib/gy/claimsStablePointer.ts`, `claimsStablePointerResolver.ts`, `claimsSource.ts` (`verifyDistributionIntegrity` on every request; digest + byte-length verified), `src/app/api/gy/claims/route.ts` | Actionability gate: `parseClaimsActionabilityGate()` returns `"on"` only on the exact literal, default `"off"` (`claimsSource.ts:399-401`); `enforceActionableClaimsSourcePolicy()` strips `preparedClaim` while off. |
| Governance records | `salvor-bots/docs/specs/D6_Owner_Decision_Record.md` §6 ("D5 operational acceptance — still pending", line 151) and §7 (no operational authorization); `salvor-bots/docs/ops/CLAIMS-SNAPSHOT-PRODUCTION.md` (Rust sole producer; TS `snapshotLpHolders()` structurally barred, "no TypeScript producer" source gate at line 175); `docs/ops/GY-OPS-RB-05.md`; `docs/decisions/GY-M1-OWNER-DECISIONS-001.md` §5.4 (sink governance), §6 (D-05), §7 (D-06 P1–P7) | ODR §6 line 163: "Merged PRs, green CI, mocked workflows, and synthetic runs are explicitly not acceptance evidence." |

**Rust producer as sole production producer:** confirmed at current HEAD. No TypeScript production fallback exists or is proposed; the sole-producer rule is owner-ratified (P1, `GY-M1-OWNER-DECISIONS-001.md` §7) and enforced by documentation and a static source gate in `salvor-bots`.

**Implemented vs. operationally demonstrated:** everything in the table above is *implemented* control logic. The only *operationally demonstrated* element in the entire chain is one negative demonstration — a controlled producer dispatch without the RPC secret aborting at the secret gate (committed record: `docs/claims-snapshot-workflow.md:5-9`, evidence recorded in the `grave-indexer` PR #8 report). Live Actions history for `claims-snapshot.yml` in `graveyield-protocol` shows **0 runs** (workflow-scoped runs API, checked 2026-12-03T23:33Z), so that demonstration's run record is not present in the repository's current Actions history; the demonstration is accepted here as recorded in the merged PR #8 documentation, but a fresh dispatch (when authorized) should re-bank this evidence in the acceptance bundle.

**Live operational-state checks (2026-12-03T23:33Z, GitHub API):**

- `grave-indexer` releases: **0**; tags: **0** (no `claims-artifact-prod`). No publication has ever occurred.
- `graveyield-protocol` workflow `claims-snapshot.yml`: **0 runs ever**. The positive path has never executed.
- `grave-indexer` workflow `publish-claims-artifact.yml`: 1 historical run (2026-11-27T22:54Z, `push` event on the pre-merge feature branch `d4-claims-artifact-publication`, conclusion `failure`). This was a CI-era branch run, not a production publication dispatch; it does not constitute publication evidence in either direction.
- `grave-indexer` workflow `scheduled-evidence-smoke.yml` (D6 discovery track, not D5): 4 consecutive failures, latest 2026-12-03T07:02Z — "discovery failed: RPC request failed after 4 attempt(s) (endpoint kind private-rpc, last HTTP status 429) — retry budget exhausted". A provider rate-limit regression on the D6 monitoring track; recorded here as a cross-track risk signal only (BL-14 / R-3).

---

## 3. Nine-gate reassessment (Task 2)

Status vocabulary per the mandate: **PASS** (operationally demonstrated) / **PARTIAL** (implementation or limited evidence exists; acceptance evidence incomplete) / **FAIL** (known requirement not satisfied) / **NOT DEMONSTRATED** (insufficient evidence to determine operational compliance). "Implemented" evidence is source/merged-PR evidence; "test" evidence is automated batteries; "operational" evidence is genuine-run evidence. Per ODR §6 and Roadmap §6.11, only operational evidence can yield PASS.

| # | Gate (Roadmap v1.4 §5.2) | Status | Supporting evidence (exact) | What is missing for PASS |
|---|---|---|---|---|
| 1 | Genuine producer execution | **NOT DEMONSTRATED** (blocked) | Implementation: `claims-snapshot.yml` gates (branch yml:93-105; inputs yml:119-137); Rust CLI `grave-snapshotter-cli.rs`; no mocks/fallbacks in `snapshotter/src`. Status: `docs/claims-snapshot-workflow.md:3-10` ("prepared, not operational"); ODR §6; spec v1.16 §20.1 | A genuine governed-input dispatch of `claims-snapshot.yml` on `main` producing `claims-artifact.json` + `sink-ledger.json` from the same validated run, bound to one producer identity/provenance/run identity/source HEAD/digest set. Blocked by BL-01, BL-02, BL-03, BL-04, BL-05, BL-06 (§4) |
| 2 | Same-run artifact binding | **PARTIAL** | Provenance sidecar binds digests/lengths/run identity (yml:255-261); sink-ledger bytes authenticated by SHA-256 vs provenance `sink_ledger.input_sha256` (yml:263-274); indexer full re-verification of exact bytes by run identity (`docs/claims-snapshot-workflow.md:17-23`; `claimsProducerHandoff.ts`); structural tests `sdk/test/claimsSnapshotWorkflow.test.ts` (12 pins) | Execution of the binding chain on a genuine run; no run manifest exists outside the workflow-generated sidecar |
| 3 | Independent RPC revalidation | **PARTIAL** | Implementation merged (indexer PR #12, merge `690c47a`): full independent re-derivation — holders, supply ×2 with `minContextSlot`, UNCX PDA re-derivation, custody, exclusions, sink digest, independent TS Merkle re-implementation (`claimsRevalidation.ts:27-49,130-272`); fail-closed absent secret. Test: `test/claimsRevalidation.test.ts` (1,485-line battery, deterministic mock second RPC — "deterministic-test evidence ONLY", test file header) | (a) `GY_REVALIDATION_RPC_URL` configured (**absent — verified live**, §0.3); (b) provider-independence attestation (O-2/BL-02); (c) one live revalidation against exact producer bytes |
| 4 | Snapshot anchor ≥ artifact snapshot slot | **PARTIAL** (interpretation settled) | Requirement text verified verbatim in the committed roadmap (§5.2 item 4): anchor slot ≥ snapshot slot; **no on-chain anchor transaction required** (Addendum §4). Implementation: `minContextSlot` pinning (`snapshotter/src/rpc.rs:118-134`; slot-0 abort `builder.rs:143-147`); `lock_evidence.anchor_slot == snapshot_slot` (`artifact.rs:491-496`; console `claimsContract.ts:475-478`); revalidator `anchor-behind-snapshot` fail-closed (`claimsRevalidation.ts:916-922`) | One operational execution demonstrating ≥ semantics (including at least the fresh-anchor path; the stale-anchor failure path may be demonstrated per gate 8). Former owner decision O-3 is closed — no owner confirmation needed |
| 5 | Holder/supply/Merkle reconciliation | **PARTIAL** | Producer: Σ balances == supply gate (`builder.rs:154-165`), supply-drift fail-closed (`:167-190`), closing identity `entries + sink_exclusions == enumerated == supply` (`:31-33`), claims-grade `verify_integrity` self-check (`cli.rs:348`). Revalidator: full independent re-derivation + per-leaf/proof re-fold (`claimsRevalidation.ts:1144-1210`). Roadmap explicitly preserves the limitation: supply pinning is NOT holder-level completeness | Operational reconciliation at a consistent state, with enumeration-completeness evidence (account counts, GPA response context, pagination limitations per `GY-OPS-RB-05.md:67`). Producer enumeration is a single unpaginated `getProgramAccounts` (`rpc.rs:303-328`) — completeness must be evidenced at run time, never inferred from supply pinning |
| 6 | Sink and custody reconciliation | **PARTIAL** | Producer: sink-ledger identity + balance reconciliation (`builder.rs:202-265`), governed-exclusion gate (`:134-138`), custody resolution by exact-balance match (`:303-386`). Revalidator: independent re-derivation of locks/PDA bindings/custody methods/exclusions + sink digest binding (`claimsRevalidation.ts:541-555,993-1142`) | (a) The governed `gy.sink-ledger.v1` ledger does **not exist as a supplied input** (D-04-D owner control — BL-05); (b) locker screening under GY-OPS-RB-05 not executed (BL-06); (c) UNCX is the only `query_authoritative` locker in `docs/ops/locker-inventory.json` v1.0.0 (Streamflow/Team Finance/PinkSale: `candidate_unverified`, program IDs `null`); (d) operational execution of the reconciliation |
| 7 | Exact-byte immutable publication | **NOT DEMONSTRATED** | Implementation complete: `publish-claims-artifact.yml` (dispatch-only, serialized, pre-flight), draft-first lifecycle with readback and immutable release identity, stable pointer `claims-artifact-prod` moved only by the indexer workflow; console readback digest+length-verified | Any publication at all: 0 releases and 0 tags in `grave-indexer` (live API). No draft creation, readback, immutable release identity, or stable-pointer behavior has ever been demonstrated with genuine producer bytes. Blocked behind gates 1-3 and BL-08 (separate publication authorization) |
| 8 | Fail-closed demonstrations | **PARTIAL** | ONE real negative demonstration: producer dispatch without RPC secret aborts at the secret gate before checkout/build/network (record: `docs/claims-snapshot-workflow.md:5-9`; evidence in indexer PR #8 report). Test-level adversarial coverage: indexer 1,485-line battery (wire contract R1/R2, anchor freshness R3, sink-ledger-required R4, adversarial fail-closed cases, publication integration); producer in-crate fail-closed gates; workflow structural tests | Operational demonstration of the remaining §5.2 failure classes: missing artifact, wrong producer, invalid workflow identity, digest mismatch, stale anchor, incomplete enumeration, supply drift, sink mismatch, RPC failure, publication/readback failure. ODR §6 excludes merged PRs, green CI, mocks, and synthetic runs as acceptance evidence |
| 9 | Independent review and evidence bundle | **NOT DEMONSTRATED** | Mechanism specified: `GY_D6_D5_ACCEPTANCE_REF` against the owner-maintained decision record (D6-OD-15, "Owner Approved — Default Accepted", ODR line 51); ODR §6 item 7 requires independent reviewer verification and sign-off; RB-05 establishes the dual-signature precedent and retention rule (certification lifetime + ≥2 years, `GY-OPS-RB-05.md:153`) | No independent reviewer appointed (BL-04); no run IDs, artifact digests, RPC evidence, reconciliation outputs, publication identity, or acceptance bundle exists (nothing to review); `GY_D6_D5_ACCEPTANCE_REF` unset in every committed configuration (console `.env.example:184` is commented out) |

**Matrix summary:** 0 PASS · 6 PARTIAL (gates 2, 3, 4, 5, 6, 8 — all resting on implementation + test evidence only) · 0 FAIL · 3 NOT DEMONSTRATED (gates 1, 7, 9). D5 readiness conclusion: **NOT READY — preserved from the parent audit; unchanged by PR #131.**

Interpretation discipline applied: no gate was graded PASS on source code, unit tests, mocked RPC, synthetic workflows, Devnet smoke, merged PRs, or green CI. Gate 4's settled interpretation (no on-chain anchor) is recorded; the trust-boundary statement (supply pinning ≠ holder-level completeness) is preserved verbatim in gate 5 and in §8 limitations.

---

## 4. Blocker register (Task 3)

Reconciliation against the parent audit + Addendum v1.1: the addendum's prerequisites 1-7 (§7) were each re-verified against live state. Two former audit items are **closed** (O-3 gate-4 interpretation; roadmap repository-commitment gap). The parent audit's "unconfirmed" infrastructure items are now **confirmed absent** (secrets, branch protection). Classification values: `configuration`, `owner decision`, `operational execution`, `independent review`, `implementation`, `documentation`. "Explicit owner authorization required" = an owner approval/decision record must exist before the item can close.

### Confirmed blockers (dependency order)

| ID | Blocker | Gates affected | Current evidence (exact) | Missing/defective | Classification | Responsible | Depends on | Closure evidence | Owner authorization |
|---|---|---|---|---|---|---|---|---|---|
| BL-01 | No dispatch authorization for any operational execution | 1-9 | ODR §7 (salvor-bots `D6_Owner_Decision_Record.md`): "No actionability-gate activation, Mainnet deployment, or live-chain action is authorized"; Roadmap §5 D5 gates require a genuine run | An explicit owner authorization record for the genuine producer run (and separately for publication) | Owner decision | Protocol owner | BL-02..BL-07 resolved first | Owner decision record entry naming the authorized run and its governed inputs | **Yes** |
| BL-02 | Producer + revalidation RPC providers unselected; no independence attestation | 1, 3, 5 | Protocol secrets list **empty** (live API 2026-12-03T23:33Z); indexer secrets only `DEVNET_RPC_URL`, `GY_RELEASE_PAT`, `MAINNET_RPC_URL`; `GY_REVALIDATION_RPC_URL` absent; independence is a configuration control (`claimsRevalidation.ts:43-49`) | Owner selection of two genuinely independent providers; provisioning of `SNAPSHOTTER_RPC_URL` (protocol) and `GY_REVALIDATION_RPC_URL` (indexer); written provider-independence attestation (endpoint identity, ownership, why independent — no credential values) | Configuration + owner decision | Owner / ops | — | Secrets present (presence is self-evidencing via the workflows' fail-closed gates); attestation file in the evidence bundle | **Yes** (provider choice is an owner record per D6-OD-5/OD-21 pattern) |
| BL-03 | Cross-repo/publication tokens and branch protection absent | 2, 7 | Indexer secrets: `GY_CLAIMS_PRODUCER_TOKEN` and `GY_CLAIMS_GITHUB_TOKEN` **not in the list** (live API); protocol `main` `"protected": false` (branches API) | Provision `GY_CLAIMS_PRODUCER_TOKEN` (actions:read on protocol only) and `GY_CLAIMS_GITHUB_TOKEN` (release + `claims-artifact-prod` tag rights in indexer); enable protection on protocol `main` (I-5) | Configuration | Owner / ops | — | Secrets listed; branch-protection API shows `protected: true` | No (configuration hygiene; owner-owned settings) |
| BL-04 | No independent reviewer appointed | 6, 8, 9 | No reviewer identity in any repo or record; RB-05 §2 requires operator + reviewer dual signature; addendum §10 item 2 (earliest-blocking owner decision) | Owner appointment of the independent reviewer (GitHub identity), plus retention location/duration for the D5 evidence bundle | Owner decision | Protocol owner | — | Appointment recorded in an owner decision record; reviewer identity carried into RB-05 screening and the §6 bundle | **Yes** |
| BL-05 | Governed sink ledger does not exist as a supplied input | 1, 6 | `claims-snapshot.yml` requires non-empty governed `gy.sink-ledger.v1` input (yml:130-133, fail-closed); D-04-D sink governance (`GY-M1-OWNER-DECISIONS-001.md` §5.4): owner approval + independent review + published exclusion ledger + reconciliation identity | Owner-produced/approved per-pool ledger (exact addresses, token accounts, raw balances, evidence refs, approval identities, timestamps; explicit-empty ledger valid under the same discipline); independent review of it | Owner decision + independent review | Protocol owner (+ reviewer once appointed) | BL-04 (for the independent-review leg) | The ledger document itself + owner-approval record + reviewer sign-off; its SHA-256 recorded in the producer provenance | **Yes** (D-04-D) |
| BL-06 | Locker screening under GY-OPS-RB-05 not executed | 6 | `docs/ops/` contains the ratified runbook, `locker-inventory.json` v1.0.0 (UNCX `query_authoritative`; Streamflow/Team Finance/PinkSale `candidate_unverified`), schemas, test vectors — but **no screening artifact** (`gy.locker-screening.v1`) exists in any repo | Operator + reviewer execution of R0-R8 with the §3 required inputs (pool/AMM, LP mint/token program, approved RPC endpoint identity + commitment + timestamps, cluster identity = local Mainnet fork for M1, snapshot context, certification phase, schema-validated versioned inventory with exact filters/layouts, operator + reviewer identities); qualified PASS requires the reviewer countersignature (RB-05 §2: a single-signature record cannot be a qualified PASS). Limits stated per R6/R10: best-effort within the ratified inventory — UNCX is the only query-authoritative integration; NOT universal detection | Operational execution + independent review | Operator (+ reviewer) | BL-04 (reviewer must exist first); BL-02 (approved RPC endpoint) | Screening artifact per schema with `manifest_sha256` (RFC 8785 recipe, RB-05 R7), operator signature + reviewer countersignature | No (execution follows the ratified runbook once BL-04/BL-02 close) |
| BL-07 | Production parameters unconfirmed: pool address, AMM program, LP mint, token program, commitment level | 1, 3, 5, 6 | No owner record fixes `--pool`/`--amm`/`--lp-mint`; commitment choice (`confirmed`/`finalized`) is a dispatch input, never defaulted (`claims-snapshot.yml:131`, `rpc.rs:80-107`) | Owner confirmation of the four identifiers and the commitment level | Owner decision | Protocol owner | — | Parameter set in the owner dispatch-authorization record (BL-01) and echoed in the run's provenance | **Yes** |
| BL-08 | Publication dispatch not separately authorized | 7 | `publish-claims-artifact.yml` is dispatch-only; publication is "a separately-authorized dispatch" by design (`docs/CLAIMS_PUBLICATION.md`; parent audit O-5) | Owner authorization distinct from the producer-run authorization | Owner decision | Protocol owner | BL-01..BL-07; gates 1-3 complete | Owner decision record entry for the publication dispatch | **Yes** |
| BL-09 | Genuine positive-path producer run not executed | 1, 2, 5, 6, 8 | 0 runs of `claims-snapshot.yml` ever (live API); `docs/claims-snapshot-workflow.md:3-10` | The run itself, after BL-01..BL-07; immediate copy-out of Actions artifacts (30-day retention does not satisfy §5.2/ODR evidence retention) | Operational execution | Operator (owner-authorized) | BL-01, BL-02, BL-03, BL-05, BL-06, BL-07 | Run artifacts + provenance + full (secret-redacted) workflow log in the §6 evidence bundle; `run_id` recorded | **Yes** (via BL-01) |
| BL-10 | Live independent revalidation not executed | 3, 4, 5 | No `GY_REVALIDATION_RPC_URL`; no `claims-artifact-revalidation.json` exists anywhere | `claimsRevalidationCli` execution against the EXACT producer bytes (standalone or via the publication sequence's required `revalidate-independent` gate) | Operational execution | Operator | BL-02, BL-09 | `graveyield.claims-revalidation.v1` evidence: artifact SHA-256, `anchor_slot >= snapshot_slot`, supply reads ×2, enumeration totals, lock totals, Merkle root/leaves/depth, sink digest, endpoint KIND | No (once authorized inputs exist) |
| BL-11 | Reconciliation review and reviewer verification not performed | 5, 6, 8, 9 | No reconciliation report; no reviewer | Reviewer verification of holder/supply/Merkle/leaf/proof + sink/custody/locker reconciliation + fail-closed demonstrations against §5.2 and ODR §6 checks 1-5 | Independent review | Independent reviewer | BL-04, BL-09, BL-10 | Per-gate reviewer verdicts + explicit "what was NOT witnessed" statement in the §6 bundle | **Yes** (appointment, BL-04) |
| BL-12 | Publication + readback not executed | 7 | 0 releases, 0 tags in `grave-indexer` (live API) | Publication dispatch → draft → readback → immutable release → `claims-artifact-prod` atomic move → clean-client readback with `verifyDistributionIntegrity`; console stable-pointer mode with `GY_CLAIMS_ACTIONABILITY_GATE=OFF` | Operational execution | Operator (owner-authorized) | BL-03, BL-08, BL-09, BL-10 | Release ID/tag, asset digests + byte lengths, pointer object, readback report | **Yes** (via BL-08) |
| BL-13 | D5 acceptance record + `GY_D6_D5_ACCEPTANCE_REF` not recorded | 9 | Console `.env.example:184` commented out; `d6/config.ts:129,297` parse the ref and fail closed while unset; ODR §6 line 163 | Owner records the D5 operational-acceptance decision; the reference value is then set in the console production environment. **Not before** gates 1-9 have evidence and reviewer sign-off | Owner decision | Protocol owner | BL-09..BL-12 + BL-11 sign-off | The owner decision record; the ref value it defines becomes `GY_D6_D5_ACCEPTANCE_REF` (D6-OD-15) | **Yes** |

### Explicitly closed since the parent audit (do not reopen without a regression)

| Former item | Closed by | Evidence |
|---|---|---|
| O-3 — gate-4 interpretation gap (on-chain anchor question) | Addendum v1.1 §4 + committed Roadmap v1.4 §5.2 item 4 | Verbatim gate text requires anchor slot ≥ snapshot slot only; no on-chain anchor transaction anywhere in the roadmap; implementation already satisfies (`claimsRevalidation.ts:910-924`) |
| Roadmap repository-commitment gap (addendum §5.1/§10.1) | PR #131 commit `1803682` + index entry `docs/README.md:33` | Roadmap v1.4 committed as the canonical copy; indexed |
| D6-4 "no implementation record" (parent-audit record error) | Addendum v1.1 §1 (PR #22 merged 2026-12-02) | Record-accuracy only; no D5 effect |
| D6-5 "no tests executed" (parent-audit record error) | Addendum v1.1 §2 (PR #23 merged 2026-12-03; D6-A-6.1-6.9 executed as implementation tests; drill D6-A-6.10 outstanding) | Record-accuracy only; no D5 effect |

### Risks and non-blockers (recorded, not blockers)

| ID | Item | Class | Note |
|---|---|---|---|
| R-1 | `getProgramAccounts` enumeration completeness at mainnet scale (single unpaginated call, `rpc.rs:303-328`) | Operational risk | Completeness must be evidenced at run time per RB-05:67; supply pinning does not prove holder-level completeness (Roadmap preserved trust boundary). Closes only with operational evidence (gate 5) |
| R-2 | Actions artifact 30-day retention vs certification-lifetime+2y retention | Operational risk | Copy artifacts into the §6 bundle immediately after the run (step OP-3) |
| R-3 | `scheduled-evidence-smoke` failing 4× with RPC 429 (private-rpc), latest 2026-12-03 | Cross-track (D6) | D6 monitoring track, not D5; indicates the configured mainnet provider is rate-limited — a relevant data point when the owner selects D5 providers (BL-02) |
| R-4 | `GY_CLAIMS_ACTIONABILITY_GATE` runtime value in deployed console environments | UNVERIFIED | Committed parser fails closed to `off` (`claimsSource.ts:399-401`); runtime read-back is an owner-side action on the D6 track (addendum §10.8). Untouched by this workstream; must remain OFF |
| R-5 | `custody_owner_overrides` unreachable from the production CLI (`grave-snapshotter-cli.rs:279`) | Non-blocker | Matters only if overrides are ever needed; would then require an implementation change + owner review |
| R-6 | Claims-snapshot demonstration dispatch has no live Actions run record (0 runs) | Evidence provenance | The committed record (`docs/claims-snapshot-workflow.md:5-9`) cites the indexer PR #8 report; the run itself is not in current Actions history. Re-bank this negative demonstration during the authorized run window (step OP-3) |
| R-7 | `GY_RELEASE_PAT` exists in grave-indexer (name observed; purpose/purpose-scope not inspected) | Observation | The D5 publication contract names `GY_CLAIMS_GITHUB_TOKEN`; if the owner intends `GY_RELEASE_PAT` to serve that role, the workflow contract and lock-step naming must be reconciled first — an owner decision, not assumed here |

### Items that are simply "not yet demonstrated" (not defects)

Implemented-only status of gates 2-5 and 8 (§3) is not a defect: the controls are merged, fail-closed, and tested. They become acceptance evidence exclusively through genuine-run execution (BL-09..BL-12) and reviewer verification (BL-11).

---

## 5. Owner-decision register (Task 3/4 — owner decisions separated from implementation)

Each decision is stated as the specific question/approval the owner must record. No decision is invented or presumed.

| # | Decision (as a question to the owner) | Unblocks | Minimal? |
|---|---|---|---|
| OD-1 | **Independent reviewer appointment:** who is the independent reviewer (GitHub identity) for the RB-05 screening countersignature and the D5 evidence-bundle review, and where is the D5 evidence bundle retained (location + duration; RB-05 precedent: certification lifetime + ≥2 years)? *(2026-12-04: per `GY-D5-AGENT-REVIEW-001`, the reviewer may be a qualified independent agent — the decision records the reviewer identity and its independence basis, not a human appointment.)* | BL-04 → BL-06 (screening cannot complete without a countersignatory), BL-11 | **Yes — earliest-blocking decision in the chain** |
| OD-2 | **RPC provider selection + independence:** which two genuinely independent Solana mainnet RPC providers are approved for `SNAPSHOTTER_RPC_URL` (producer) and `GY_REVALIDATION_RPC_URL` (revalidation), and what is the written independence attestation (provider identity, ownership, why independent)? | BL-02 → BL-09/BL-10; also informs RB-05 screening endpoints (BL-06) | **Yes** |
| OD-3 | **Governed sink ledger:** what is the approved per-pool `gy.sink-ledger.v1` content (or the explicitly-approved empty ledger) for the candidate pool, with D-04-D owner approval and independent review recorded? | BL-05 → BL-09 | **Yes** |
| OD-4 | **Production parameters + commitment:** which pool address, AMM program, LP mint, and token program identify the candidate pool, and is the producer-run commitment `confirmed` or `finalized`? | BL-07 → BL-09 | **Yes** |
| OD-5 | **Producer-run authorization:** is the genuine producer dispatch authorized now that OD-1..OD-4 are recorded and secrets are provisioned (BL-03)? | BL-01 → BL-09 | **Yes** |
| OD-6 | **Publication authorization:** is the publication dispatch separately authorized (distinct decision from OD-5)? | BL-08 → BL-12 | **Yes — but not needed until gates 1-5 have evidence** |
| OD-7 | **Acceptance record:** after reviewer sign-off, what is the D5 acceptance decision and its `GY_D6_D5_ACCEPTANCE_REF` value? | BL-13 (and, downstream, the D6-2 `confirmed-unclaimed` classification) | No — post-acceptance only |
| OD-8 (config) | **Branch protection:** enable protection on `graveyield-protocol` `main` (the producer workflow's P125-01 gate presupposes a protected `main`; currently `"protected": false`) | BL-03 | Configuration hygiene; owner-owned settings, no decision record required |

**Minimum owner decisions to unblock the next step:** OD-1 (reviewer) + OD-2 (providers) are the earliest-blocking pair — with them, the RB-05 screening (BL-06) and secret provisioning (BL-02/BL-03) can proceed in parallel. OD-3 + OD-4 next; OD-5 last before dispatch. OD-6 is deliberately deferred; OD-7 is post-acceptance only.

---

## 6. Dependency-ordered blocker-closure execution plan (Task 4)

Goal: take D5 from the current state to the point where **all prerequisites for a genuine producer run are sufficient** — i.e., the last acceptance condition of Phase C below is met. Scheduling/dispatching that run is explicitly outside this workstream. Tracks are separated exactly as mandated: (A) Zai/engineering work needing no owner authorization; (B) owner decisions/approvals; (C) operator actions; (D) independent-reviewer actions; (E) external provider/infrastructure dependencies.

### Track A — Zai/engineering, no owner authorization required (can start immediately)

| Step | Objective | Prerequisites | Exact action | Expected evidence | Acceptance condition | Gates advanced |
|---|---|---|---|---|---|---|
| A-1 | Evidence-bundle scaffolding | — | Create the §6-bundle skeleton (MANIFEST template, 01-producer-run … 07-owner-acceptance directories spec, per-file digests recipe) as documentation/tooling; align field names with `graveyield.claims-revalidation.v1` and the provenance sidecar (yml:255-261) | Bundle template committed to this repo (docs/assessments or ops) | Another agent can assemble the bundle from the template without further context | 9 |
| A-2 | Run-day checklist + copy-out tooling | — | Document the exact dispatch-input checklist (pool/amm/lp_mint/commitment/sink-ledger bytes + their SHA-256s) and the artifact copy-out procedure (Actions artifacts expire in 30 days; R-2) | `run-day-checklist.md` + optional copy-out script | Checklist covers every fail-closed gate in `claims-snapshot.yml` so a mis-input cannot waste the authorized attempt (P6 one-attempt discipline, D-06) | 1, 2, 8 |
| A-3 | Fail-closed demonstration plan | — | Enumerate the §5.2 failure classes and, for each, whether it will be demonstrated operationally (safe, read-only negative dispatches: e.g., stale-anchor fixture against the revalidator CLI, digest-mismatch artifact) or cited at test level as supplementary only | Failure-demonstration matrix in the bundle template (04-fail-closed-demonstrations) | Every §5.2 failure class has a named demonstration method that does not weaken fail-closed behavior | 8 |
| A-4 | Documentation sync | A-1..A-3 | Keep `docs/claims-snapshot-workflow.md` status, `docs/README.md` index, and this report's §3 statuses accurate as evidence lands; no code/workflow/spec changes | Updated docs | Any future agent reads a current, honest status page | all |

No step in Track A touches protocol code, production configuration, workflows, governing specs, or owner-approved decisions.

### Track B — Owner decisions and approvals (B-1..B-8 map to OD-1..OD-8)

| Step | Decision/action | Prerequisites | Expected evidence | Acceptance condition | Gates |
|---|---|---|---|---|---|
| B-1 | Appoint the independent reviewer + retention location (OD-1) | — | Owner decision-record entry (reviewer identity — a qualified independent agent per `GY-D5-AGENT-REVIEW-001`, or a human; plus the independence basis; bundle retention ≥ certification lifetime + 2 years) | Reviewer identity exists and is recorded; screening review leg available (countersignature or independent-agent attestation per schema v2) | 6, 8, 9 |
| B-2 | Select + attest the two RPC providers (OD-2) | — | Provider attestation (identity, ownership, independence rationale; **no URLs/credentials recorded**) | Attestation exists; both endpoints provisionable | 1, 3, 5 |
| B-3 | Provision secrets + branch protection (OD-8; BL-02/BL-03) | B-2 | `SNAPSHOTTER_RPC_URL` in protocol; `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN` (actions:read only), `GY_CLAIMS_GITHUB_TOKEN` in indexer; `main` protected | Workflow fail-closed gates pass their presence checks; branches API shows `protected: true`. Values never read/recorded by any agent | 1, 2, 7 |
| B-4 | Approve the governed sink ledger (OD-3) | B-1 (reviewer) | `gy.sink-ledger.v1` document + owner approval + independent review + reconciliation identity per D-04-D §5.4 | Ledger approvable as a `sink_ledger` workflow input; SHA-256 recordable in provenance | 1, 6 |
| B-5 | Confirm production parameters + commitment (OD-4) | — | Owner record: pool, AMM, LP mint, token program, commitment | Parameter set fixed and citable in the dispatch authorization | 1, 3, 5, 6 |
| B-6 | Authorize the genuine producer run (OD-5) | B-1..B-5 + screening complete (D-2) | Owner dispatch-authorization record | The operator can be handed a complete, authorized run package | 1-6, 8 |
| B-7 | Authorize publication separately (OD-6) | Gates 1-5 evidenced | Owner publication-authorization record | Publication dispatch may be scheduled | 7 |
| B-8 | Record D5 acceptance + ref (OD-7) | Reviewer sign-off (D-3) | Owner acceptance record → `GY_D6_D5_ACCEPTANCE_REF` value | Ref settable in console production env (gate stays OFF; activation remains blocked behind D6-OD-13) | 9 |

### Track C — Operator-controlled actions (each gated by the corresponding B step)

| Step | Objective | Prerequisites | Exact action | Expected evidence | Acceptance condition | Gates |
|---|---|---|---|---|---|---|
| C-1 | RB-05 locker screening execution | B-1, B-2 (endpoint), inventory v1.0.0 | Execute R0-R8 exactly per `GY-OPS-RB-05.md` with all §3 required inputs; RFC 8785 manifest per R7 | `gy.locker-screening.v1` artifact; determination limited to `QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY` / fail-closed determinations; **limits stated per R6/R10** (best-effort within ratified inventory; UNCX-only query-authoritative; not universal detection) | Operator signature present; determination reached | 6 |
| C-2 | Producer-run preparation | B-6, C-1 | Assemble the run package (inputs, ledger bytes + digests, checklist A-2); verify secret presence via the workflows' own fail-closed gates (never print values) | Run package + checklist sign-off | Every input gate in `claims-snapshot.yml` will pass | 1, 2 |
| C-3 | Genuine producer run execution | C-2 | Dispatch `claims-snapshot.yml` on `main` with governed inputs (this is the scheduling/dispatch step — outside the current workstream; executed only under B-6 authorization). Immediately copy out `claims-artifact.json`, provenance, `sink-ledger.json`, full secret-redacted log (R-2); re-bank the secret-gate negative demonstration if not already in the bundle (R-6) | Run artifacts + provenance + log in `01-producer-run/`; `run_id` recorded | Run `success`; artifacts bound to one producer identity/HEAD/digest set | 1, 2 |
| C-4 | Independent revalidation | B-3, C-3 | Run `claimsRevalidationCli` against the EXACT bytes (or the publication sequence's required gate) | `claims-artifact-revalidation.json` (`anchor_slot >= snapshot_slot`; supply ×2; enumeration totals; Merkle re-derivation; sink digest) | All revalidation checks PASS at the recorded anchor | 3, 4, 5 |
| C-5 | Publication + readback | B-7, C-4 | Dispatch `publish-claims-artifact.yml`; then clean-client readback of `claims-artifact-prod` with digest/length verification and `verifyDistributionIntegrity` | Release identity, asset digests/lengths, pointer object, readback report in `05-publication-readback/` | Exact-byte equality producer→release→readback; stable pointer resolves | 7 |
| C-6 | Evidence-bundle assembly | C-3..C-5 | Populate the §6 bundle per template A-1; MANIFEST digests | Complete bundle | Independent reviewer can verify every claim from bundle contents alone | 9 |

### Track D — Independent-reviewer actions (gated by B-1)

| Step | Objective | Prerequisites | Exact action | Expected evidence | Acceptance condition | Gates |
|---|---|---|---|---|---|---|
| D-1 | Sink-governance independent review | B-1 | Review the governed sink ledger (BL-05 review leg) | Reviewer sign-off on the ledger | Ledger valid under D-04-D | 6 |
| D-2 | Screening independent review | C-1, B-1 | Re-execute R2; sample R3/R4; verify hashes + RFC 8785 manifest; confirm no unknown custodian passed; attest the determination (R8 — human countersignature, or independent-agent attestation per `GY-D5-AGENT-REVIEW-001` §5 / schema v2) | Reviewer-attested screening artifact | Qualified PASS (or explicit fail-closed determination) exists | 6 |
| D-3 | D5 evidence review + sign-off | C-6 | Verify per-gate evidence against §5.2 and ODR §6 checks 1-5; state what was NOT witnessed; sign | Independent-review report + sign-off in `06-review/` | Reviewer verdict recorded for all nine gates | 8, 9 |

### Track E — External provider / infrastructure dependencies

| Step | Dependency | Owner | Feeds |
|---|---|---|---|
| E-1 | Two independent Solana mainnet RPC providers with adequate `getProgramAccounts` capacity at mainnet scale (pagination behavior must be recorded per RB-05:67; the D6 track's 429 failures, R-3, are a capacity signal) | External providers, selected by owner (B-2) | BL-02, C-3, C-4, C-1 |
| E-2 | UNCX locker program reachability from both endpoints (Raydium AMM V4 locker, program `GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo` per `locker-inventory.json`) | External (program operator), verified by operator | C-1 (R2) |
| E-3 | GitHub infrastructure: secrets, branch protection, cross-repo token scope | Owner/ops (B-3) | BL-03 |

### The scheduling checkpoint

**A genuine producer run can be safely and validly scheduled when, and only when:** B-1..B-6 are all recorded (reviewer, providers+attestation, secrets+branch protection, sink ledger, parameters, run authorization), C-1 (screening, independently reviewed) is complete, and C-2's checklist passes every `claims-snapshot.yml` gate. At that point every fail-closed prerequisite in the producer workflow, the handoff, the revalidator, and the publication sequence has a satisfied, evidenced antecedent — dispatching becomes an operator action under standing authorization (C-3), and is **not** part of this workstream. OD-6/OD-7 (publication, acceptance) remain deliberately later: publication requires gates 1-5 evidenced, and acceptance requires everything.

---

## 7. Evidence references

Primary evidence cited in this report (all read at the §1 HEADs unless noted):

- Roadmap v1.4 (committed canonical copy): `docs/GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md` — §5 Workstream D, "D5 — required operational acceptance gates" (items 1-9), "Preserved trust boundary", §6 (cross-cutting requirements, esp. item 11).
- Parent audit: `docs/assessments/D5_Operational_Acceptance_Readiness_Audit.md` (NOT READY verdict, nine-gate matrix, prerequisites I-1..I-6 / C-1..C-4 / O-1..O-7, evidence-bundle structure §5).
- Correction addendum: `docs/assessments/D5_Readiness_Audit_Correction_Addendum_v1.1.md` (§4 gate-4 settlement; §7 prerequisites; §8 verified/unverified).
- Runbook: `docs/ops/GY-OPS-RB-05.md` (§3 required inputs; R1 inventory status; R2-R4 procedure; R7 manifest recipe; R8 review; R10 limitations; retention line 153).
- Inventory: `docs/ops/locker-inventory.json` (v1.0.0; UNCX `query_authoritative: true`; Streamflow/Team Finance/PinkSale `candidate_unverified`), `locker-inventory.schema.json`, `locker-screening.schema.json`, `manifest-test-vectors.json`.
- Owner decisions: `docs/decisions/GY-M1-OWNER-DECISIONS-001.md` (§5.4 sink governance; §6 D-05; §7 D-06 P1-P7 incl. the accepted trust boundary).
- Producer: `snapshotter/src/` (module map §2), `snapshotter/src/bin/grave-snapshotter-cli.rs` (flags; `custody_owner_overrides` line 279; `verify_integrity` self-check cli.rs:348), `.github/workflows/claims-snapshot.yml` (branch gate 93-105; input gate 119-137; provenance 255-261; sink-ledger transport 263-274), `docs/claims-snapshot-workflow.md` (status 3-10; identity lock-step; safety envelope).
- Revalidation: `grave-indexer/src/claimsRevalidation.ts` (independence 43-49; anchor 910-924; reconciliation 1144-1210), `src/claimsRevalidationCli.ts`, `test/claimsRevalidation.test.ts` (mock-only header), `docs/CLAIMS_PUBLICATION.md` (anchor `>= snapshot_slot`; draft-first lifecycle).
- Publication/handoff: `grave-indexer/.github/workflows/publish-claims-artifact.yml`, `src/claimsPublication.ts`, `src/claimsProducerHandoff.ts`, `src/claimsStablePointer.ts`; PR #8 record (publication lifecycle + tests).
- Console: `graveyield-console/src/lib/gy/claimsSource.ts:399-401` (gate parser), `claimsStablePointerResolver.ts`, `src/lib/gy/d6/config.ts:129,297` + `.env.example:184` (`GY_D6_D5_ACCEPTANCE_REF` unset/fail-closed).
- Governance: `salvor-bots/docs/specs/D6_Owner_Decision_Record.md` (§6 line 151 "D5 operational acceptance — still pending"; line 163 evidence-exclusion rule; D6-OD-15 line 51), `salvor-bots/docs/ops/CLAIMS-SNAPSHOT-PRODUCTION.md` (sole producer; TS structurally barred, line 175).
- Live API checks (2026-12-03T23:33Z): five HEADs (branches API); `grave-indexer` releases/tags (0/0); workflow-scoped run counts (`claims-snapshot.yml` 0; `publish-claims-artifact.yml` 1 failed branch-era run 2026-11-27; `scheduled-evidence-smoke.yml` 4 consecutive failures, latest 429); Actions-secrets name lists (protocol: none; indexer: `DEVNET_RPC_URL`, `GY_RELEASE_PAT`, `MAINNET_RPC_URL`); `graveyield-protocol` `main` branch protection (`protected: false`). No secret values were retrieved, recorded, or transmitted.

---

## 8. Explicit limitations and unresolved uncertainties

1. **No operational D5 evidence exists.** Every gate status rests on implementation and test evidence except the single recorded negative dispatch demonstration. Nothing here demonstrates operational compliance.
2. **Supply pinning ≠ completeness.** On-chain total-supply pinning does not prove complete LP-holder enumeration or cryptographic holder-level completeness; Roadmap v1.4 preserves this limitation and this report preserves it verbatim (gate 5, R-1).
3. **Locker screening is best-effort within the ratified inventory.** UNCX is the only query-authoritative locker integration in the governing records; Streamflow/Team Finance/PinkSale are unverified candidates. A qualified PASS is not universal detection (RB-05 R6/R10; D-05).
4. **Independence is a configuration control.** Genuine RPC independence is established by owner attestation and operator configuration, not enforced technically (`claimsRevalidation.ts:43-49`).
5. **Runtime gate value UNVERIFIED.** `GY_CLAIMS_ACTIONABILITY_GATE`'s deployed-console value was not inspected (no runtime access); the committed parser fails closed to `off`. Owner-side read-back (addendum §10.8) is the closing action; the gate must remain OFF and is not touched by this workstream.
6. **This report is point-in-time.** All findings are anchored to the §1 HEADs and the 2026-12-03T23:33Z API checks; later commits supersede specific file/line citations (the nine-gate semantics do not change without a governing-document change, which would be a regression requiring re-audit).
7. **Demonstration-dispatch provenance (R-6).** The one recorded negative demonstration is documented in merged PR records rather than live Actions history; it is accepted as a committed record, not re-evidenced here.

---

## 9. Prerequisites for scheduling the genuine producer run (checklist)

- [ ] OD-1/B-1 — independent reviewer recorded (independent agent per `GY-D5-AGENT-REVIEW-001`, or human); retention location recorded
- [ ] OD-2/B-2 — two RPC providers selected; written independence attestation exists
- [ ] B-3 — `SNAPSHOTTER_RPC_URL`, `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN`, `GY_CLAIMS_GITHUB_TOKEN` provisioned; protocol `main` branch-protected; presence verified via fail-closed gates only
- [ ] OD-3/B-4 — governed `gy.sink-ledger.v1` approved (D-04-D) and independently reviewed
- [ ] OD-4/B-5 — pool/AMM/LP-mint/token-program + commitment confirmed by the owner
- [ ] C-1/D-2 — GY-OPS-RB-05 screening executed and independently reviewed (qualified determination, limits stated)
- [ ] OD-5/B-6 — explicit owner authorization for the genuine producer run
- [ ] C-2/A-2 — run package assembled; run-day checklist passes every workflow gate
- [ ] Copy-out tooling ready (30-day Actions retention; R-2)

Dispatching the run remains an owner-authorized operator action outside this workstream. Until every box above is checked, D5 remains **NOT READY**, sink-bearing artifacts fail closed, and `GY_CLAIMS_ACTIONABILITY_GATE` stays OFF.
