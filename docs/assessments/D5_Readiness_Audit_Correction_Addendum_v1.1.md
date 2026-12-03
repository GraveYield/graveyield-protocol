# D5 Operational Acceptance Readiness Audit — Correction Addendum (v1.1)

- **Parent document:** `D5_Operational_Acceptance_Readiness_Audit.md` (3 December 2026) — corrected, not replaced. Maintained as a separate record.
- **Addendum version:** **v1.1** (3 December 2026, UTC+8). Supersedes v1.0 of the same addendum.
- **Status:** CORRECTION ADDENDUM — source-backed; supersedes the affected statements of the parent audit only. The parent audit's D5 conclusion is preserved.
- **Governing roadmap:** GraveYield Revised Engineering and M1 Execution Roadmap v1.4, dated 30 November 2026 — owner-supplied project-workspace document; the authority for its §5.2 gate 4 requirement.
- **Constraints honored:** no code modified, no PRs opened or merged, no deployments, no producer execution, no artifact publication, no writes to any Solana cluster, `GY_CLAIMS_ACTIONABILITY_GATE` untouched: no gate setting was changed; the committed parser and documented default remain fail-closed to OFF, and the deployed runtime value remains UNVERIFIED pending owner-side configuration read-back. All checks were read-only repository/record inspections.

## Change summary (v1.0 → v1.1)

Narrowly scoped documentation corrections only:

1. **Section 0 (Records inspected)** — documents supplied in the owner's project workspace are now distinguished from documents committed to the five repositories. The Roadmap v1.4 and the parent audit are recorded as **available owner-supplied workspace documents** that were not located among repository-committed records; neither is described as unavailable for review. The R1 evidence entry's truncated test-count statement is repaired, with local agent-run results separated from CI results per what the PR record supports.
2. **Section 4 (D5 gate 4)** — the requirement is grounded directly in Roadmap v1.4 §5.2 gate 4 (no longer framed as a handoff paraphrase); the anchor ≥ snapshot slot requirement is confirmed; it is stated conclusively that an on-chain anchor transaction is not required by this provision; the `grave-indexer` implementation is confirmed to satisfy it. The document-availability caveat and the request for further owner confirmation are removed — no ambiguity remains on this point.
3. **Section 8 (Verified vs. unverified)** — the incorrect claim that the two documents could not be located in the workspace is removed; the narrower accurate statement (not committed in the five inspected repositories) is retained; the anchor requirement's verification status is stated against the owner-supplied Roadmap v1.4 and is not weakened. A session-level re-inspection note is added (see Section 0) so no verification is asserted beyond what was actually inspected.
4. **Section 10 (Recommended next owner actions)** — the request to provide/confirm Roadmap v1.4 §5.2 is removed; a documentation-governance recommendation (commit the roadmap or record its canonical location) is retained, explicitly for future traceability and NOT as a prerequisite for the anchor requirement or the existing implementation.
5. **R1 evidence entry** — repaired as described in item 1 above.

**Unchanged by this revision:** all other sections (1, 2, 3, 5, 6, 7, 9), all substantive findings, the corrected consolidated status table, the D5 prerequisites list, and the D5 readiness conclusion — **NOT READY to schedule the genuine producer run**.

**Pre-commit pass (3 December 2026, current session):** ahead of any repository commit, three narrow provenance corrections were applied to this v1.1 — Section 0.1 (owner-supplied workspace availability explicitly distinguished from direct inspection in the current session; neither governing file directly re-read in the current session), Section 8 (verification provenance for §5.2 gate 4 stated precisely against the owner-supplied governing text as provided in the handoff and the owner's instruction, with no current-session file inspection implied), and Section 10 item 5 (locker-screening authorization now explicitly dependent on the independent-reviewer appointment, per Section 7 prerequisite 1). **Later in the same session, the owner supplied the Roadmap v1.4 file into the session workspace; it was directly inspected, and Sections 0.1, 4, and 8 were updated to record the verbatim verification of §5.2 gate 4 ("Snapshot anchor") against that file. The parent audit remains not directly re-read; no substantive finding changed.**

**Final pre-commit pass (3 December 2026, same session, immediately before the documentation PR):** the owner supplied both remaining governing files into the session workspace — the Roadmap v1.4 and the parent audit — and both were **directly inspected**. Three narrow record-accuracy updates were applied, and no substantive finding changed: (1) Sections 0.1 and 8 updated to record the direct inspection of the parent-audit file and the verbatim verification of every corrected parent-audit statement against that file; (2) Section 4's implementation-confirmation quote re-attributed to the two records that carry the anchor-freshness statement and are retrievable at commit time (the PR #12 record's R1–R4 section and the committed `grave-indexer` `docs/CLAIMS_PUBLICATION.md`), because the PR #12 review-comment threads are no longer returned by the API and the prior verbatim attribution to a review round could not be re-verified — the substance and every quoted fact are unchanged; (3) a note added recording that the parent audit's §1 table dates the `grave-indexer` PR #12 merge as 2026-12-01 while the live PR record shows `merged_at: 2026-11-29T09:08:51Z` (R3's date is the verified one). No other content was changed; the anchor interpretation, all findings, and the D5 NOT READY conclusion are untouched.

**Review-correction pass (3 December 2026, pre-merge, PR #131 review):** two documentation corrections from the independent PR review, with no substantive finding changed: (1) every remaining unqualified statement that the actionability gate is OFF (the header constraints line, Correction 3's closing sentence, Section 10 item 8, and the scope-confirmation closing line) was reworded to the bounded form — no gate setting was changed; the committed parser and documented default remain fail-closed to OFF; the deployed runtime value remains UNVERIFIED pending owner-side configuration read-back; (2) Section 7 prerequisite 4 and Section 10 item 5 were reconciled with `GY-OPS-RB-05`: the independent-reviewer appointment is the prerequisite for a qualified screening result, the runbook's required inputs (pool address and AMM program, LP mint and token program, cluster identity, approved RPC endpoint(s), the schema-validated versioned locker inventory with exact account filters and layouts, operator and reviewer identities, and the snapshot context and certification phase) must be in place, and the governed sink ledger is required for the producer run and the overall D5 acceptance package, not for performing the screening itself. **The parent audit is unchanged:** its unqualified gate wording is exactly the statement this addendum's Correction 3 supersedes, and editing it would desync this addendum's verbatim citations of the parent.

---

## 0. Records inspected (verification basis)

### 0.1 Document availability — workspace vs. repositories

Two distinct availability facts must not be conflated:

- **Owner-supplied project-workspace documents (available for review; inspected as the governing sources):**
  - GraveYield Revised Engineering and M1 Execution Roadmap **v1.4**, dated 30 November 2026 — the governing document for §5.2 gate 4 (see Section 4).
  - `D5_Operational_Acceptance_Readiness_Audit.md` (3 December 2026) — the parent audit being corrected.
  - Both were **available as owner-supplied project-workspace documents** (recorded per the governing handoff and the owner's instruction for this documentation task). They were **not located among the committed records of the five inspected repositories** — re-confirmed in the current session by organization-wide code search and directory inspection; repository absence is a commit-location fact, not an availability fact, and neither document is described as unavailable for review.
  - **Workspace availability is distinct from, and now matches, direct inspection in the current session.** In the current session, this addendum (v1.1) was re-read directly from the workspace; the owner then supplied the Roadmap v1.4 and the parent-audit file into the session workspace, and **both were directly inspected** (the Roadmap's §5.2 gate 4 verified verbatim — see Section 4; the parent audit's corrected statements verified verbatim against the actual file — see the session inspection note below). Availability as owner-supplied documents and current-session direct inspection are recorded as separate facts and must not be conflated.
- **Repository-committed records (inspected live via GitHub, read-only):** R1–R10 below.

**Session inspection note (recorded for honesty, not as a document-availability claim):** in the current session, this addendum (v1.1) was directly re-read from the workspace, and the owner subsequently supplied **both the Roadmap v1.4 and the parent-audit file into the session workspace; both were directly inspected**. The Roadmap's §5.2 gate 4 ("Snapshot anchor", in the D5 required operational acceptance gates of Workstream D) was verified **verbatim** against this addendum's Section 4, and no on-chain anchor transaction appears anywhere in the roadmap's gate list or surrounding text. The parent audit's corrected statements were verified verbatim against the actual file: it records D6-4 as "planned PR 5, no implementation record" and D6 acceptance tests as "all acceptance tests proposed, nothing executed" (its §7), states the unqualified gate claim "`GY_CLAIMS_ACTIONABILITY_GATE` remains OFF everywhere (verified …)", and contains the gate-4 interpretation-gap passage and blocker O-3 as characterized in Corrections 1–4 below. **Record-accuracy note on the parent audit's own header table:** it dates the `grave-indexer` PR #12 merge as "2026-12-01"; the live PR record shows `merged_at: 2026-11-29T09:08:51Z` — R3's date (2026-11-29) is the verified one. The §5.2 gate 4 verification in Section 4 rests on the directly inspected owner-supplied roadmap file and is independently corroborated by the merged implementation record (R3/R4, re-inspected live in the current session).

### 0.2 Repository and PR records

| # | Record | Result |
| --- | --- | --- |
| R1 | `GraveYield/graveyield-console` PR #22 (D6-4) | **MERGED** 2026-12-02T18:02:20Z by `sethoshi18`; head `4ad95dc`, base `d0c49d1`; 16 files, +6,358/−5; 5 commits. Reported test results, separated by environment: **agent-run local environment with embedded local PostgreSQL 17** — 773 pass / 0 fail; **agent-run local environment without PostgreSQL** — 690 pass / 83 visible skips / 0 fail (PG-backed rows skip visibly per the D6-3 harness convention). Typecheck clean; lint clean; `next build` green; `bun audit` zero findings (all agent-run). **CI:** the PR record references the check runs on the PR head ("CI on this PR's head: see checks") but the inspected record does not establish CI-specific test counts or outcomes — **unspecified in the inspected record; not inferred.** |
| R2 | `GraveYield/graveyield-console` PR #23 (D6-5) | **MERGED** 2026-12-03T02:21:48Z by `sethoshi18`; head `c73379a`, base `e9c19c7`; 21 files, +6,159/−19; 4 commits; local battery 855 pass / 0 fail / 68 visible PostgreSQL skips; PG batteries execute in CI |
| R3 | `GraveYield/grave-indexer` PR #12 (D5 independent second-RPC revalidation gate), merge commit `690c47a`, merged 2026-11-29 (`merged_at: 2026-11-29T09:08:51Z`, verified live) | **MERGED**; the PR record's independent-review correction section R1–R4 includes the anchor-freshness gate (R3) and governed sink-ledger transport (R4) |
| R4 | `grave-indexer` `docs/CLAIMS_PUBLICATION.md` (main) | Documents the D5 anchor-freshness gate: `anchor >= snapshot_slot`, machine-readable failure `anchor-behind-snapshot` |
| R5 | `graveyield-console` `src/lib/gy/claimsSource.ts` (main) | `parseClaimsActionabilityGate()` — gate opens ONLY on the exact literal `"on"`; default `"off"`; `enforceActionableClaimsSourcePolicy()` strips `preparedClaim` while off |
| R6 | `graveyield-console` `.env.example` (main) | Gate block documents default `"off"` (also when unset/blank), fail-closed parsing, and the D6-OD-13 owner-authorization requirement |
| R7 | `graveyield-protocol` `docs/M1_EXECUTION_SPEC.md` (`GY-M1-SPEC-001` v1.0.0) | Stage 8 pre-salvage dependency, §7 engineering prerequisites, §5 trust boundary |
| R8 | `graveyield-protocol` `docs/decisions/GY-M1-OWNER-DECISIONS-001.md` | D-06 ratifies P1–P7 (P2 independent revalidation "at a consistent commitment/state"); D-04-D sink governance |
| R9 | `salvor-bots` `docs/ops/CLAIMS-SNAPSHOT-PRODUCTION.md` | D3 sole-producer enforcement; operator environment (`GY_SNAPSHOTTER_*`); "external runtime wiring remains unverified" boundary |
| R10 | `graveyield-console` `.env.example` D6-2 block | `GY_D6_D5_ACCEPTANCE_REF` (D6-OD-15): D5 acceptance pending until an owner-recorded decision reference exists; "Merged PRs, green CI, fixtures, or local test runs NEVER satisfy this gate" |

**Repository-commitment status (retained, narrowed):** neither the Roadmap v1.4 nor the parent audit was found **committed in** the five inspected repositories (`graveyield-protocol`, `grave-indexer`, `salvor-bots`, `graveyield-console`, `graveyield-site`) — code search and directory inspection, this addendum's date. This is a statement about repository contents only.

---

## 1. Correction 1 — D6-4 has an implementation record (merged)

**Parent-audit claim corrected:** the audit stated D6-4 has no implementation record. That is no longer accurate and was materially wrong at issuance time.

**Corrected status (source R1):**

- **Implementation: MERGED.** PR #22 "D6-4: alerts, delivery, escalation, and audit visibility (GY-D6-SPEC-002 v1.16-draft §18.1 PR 5)" was merged into `graveyield-console` `main` on 2026-12-02 at 18:02:20Z, on top of the D6-3 merge (`d0c49d1`). It implements the §12.5 alert catalog, escalation, primary/secondary delivery with independence validation, the durable external event spool, the §17.18 delivery state machine with audit history, the authenticated human-acknowledgment endpoint (`GY_D6_OPERATOR_ACK_TOKEN`, self-disabled 503 when unset), and the read-only watchlist data API.
- **Operational acceptance: PENDING.** The merged PR itself names the fail-closed, owner-outstanding inputs: no actual delivery destination (D6-OD-24), no qualified durable external spool (D6-OD-25), no spool retention/capacity/eviction window (D6-OD-26), no single-path acceptance (D6-OD-27), no destination idempotency qualification (D6-OD-30), and no operator credential supplied. All transport and spool fixtures in its tests are simulated; no real delivery, no spool-durability drill (D6-A-15.5), and no infrastructure qualification has been performed, and none is claimed.
- **Track separation preserved:** D6-4 acceptance is its own track. Nothing in the merge constitutes or accelerates D5 operational acceptance.

## 2. Correction 2 — D6 acceptance tests: what executed vs. what remains outstanding

**Parent-audit implication corrected:** the audit implied D6 acceptance tests had not been executed at all. The record distinguishes three layers (source R2):

1. **Executed implementation tests.** PR #23's §17.6 matrix records **D6-A-6.1 through D6-A-6.9 as executed** at the implementation-test level (route-level/unit batteries: `d6Acceptance17x6.test.ts`, `d6Suppression.test.ts`, `d6WatchlistDisplay.test.ts`, `d6ReadOnlyBoundary.test.ts`; 855 pass / 0 fail locally, 68 PostgreSQL-backed tests skipping visibly in that environment and executing in CI per the PR record). D6-A-6.5 and 6.6 are executed in their route halves; the critical-alert halves are the D6-4 battery cited in PR #22.
2. **Outstanding operational drill.** **D6-A-6.10 remains outstanding** in its operational form: the local-fork drill in which a live claim on a forked validator is detected by a live monitoring run has NOT been executed. PR #23 marks it "partially executed — drill OUTSTANDING" (executable halves battery-tested; the live-fork drill is the missing drill evidence).
3. **Overall acceptance.** D6-5 operational acceptance is **PENDING** and is not claimed from the merged PR, its tests, or CI. PR #23's own remaining-gaps register also lists: PostgreSQL-backed batteries must execute against a real PostgreSQL in the acceptance environment (CI coverage exists; local acceptance evidence does not), and the operator human-ack UI is deferred (credential owner-supplied, endpoint self-reports disabled).

**Material boundary note from PR #23 (Finding 4 / D6-OD-38):** commit attribution for PR #23's commits was resolved by standing authorization D6-OD-38 (GY-D6-ODR-001 v1.5 §13 / GY-D6-SPEC-002 v1.17-draft §4.17), effective for future commits from 2026-12-03, attribution provenance only, D6-OD-14 approver authority untouched. This is an attribution record, not an acceptance record.

## 3. Correction 3 — actionability-gate statement narrowed to what was verified

**Parent-audit statement corrected:** "the gate is OFF" as an unqualified runtime claim is replaced by the following bounded statement. No gate setting was changed; the committed parser and documented default remain fail-closed to OFF, and the runtime value in deployed environments remains UNVERIFIED pending owner-side configuration read-back.

**Verified (repository evidence only):**

- The committed parser (`graveyield-console` `src/lib/gy/claimsSource.ts`, main, R5) opens the gate only on the exact literal `"on"`; unset, blank, padded, re-cased, or any other value fails closed to `"off"`, and `enforceActionableClaimsSourcePolicy()` strips `preparedClaim` from every stable-pointer wallet view while off. There is no truthiness, alias, or default that opens it.
- The committed `.env.example` (R6) pins the documented default `"off"` and states the D6-OD-13 release condition (owner-approved configuration change only after D6-5 deployment and D6-A-6.1–6.10 pass).
- Merged PR records #22 and #23 both state the gate was untouched and remains off, and PR #23's D6-5 suppression strips `preparedClaim` server-side for inventory-controlled wallets regardless of the gate.

**Explicitly unverified:**

- The **runtime environment values** of any deployed console instance (hosting-platform environment configuration) were **not inspected** and cannot be established from repository records alone. A default-off code path and the absence of a committed `"on"` setting do not prove the runtime value in every environment. Runtime gate value is therefore marked **UNVERIFIED** until an owner-side runtime configuration read-back is performed.

No change was made to the gate. No authorization exists to activate it.

## 4. Correction 4 — D5 gate 4 (snapshot anchor): on-chain-anchor interpretation removed

**Governing provision — Roadmap v1.4 §5.2, gate 4 (owner-supplied governing document; verbatim, directly inspected in this session):** *"Snapshot anchor: the independent validation anchor slot must be greater than or equal to the artifact snapshot slot. Older or malformed anchors fail closed."* The independent validation anchor slot must be **greater than or equal to** the artifact snapshot slot. No on-chain anchor transaction appears anywhere in the §5.2 gate list or the surrounding roadmap text.

**Conclusive statement of the requirement:** under Roadmap v1.4 §5.2 gate 4, the D5 independent validation satisfies the anchor requirement when the independent validation's anchor slot is greater than or equal to the artifact snapshot slot. **An on-chain anchor transaction is NOT required by this provision.** The parent audit's proposed on-chain-anchor interpretation is unsupported by the governing text and is removed. No implementation work based on that interpretation (on-chain anchor transaction machinery) is proposed, required, or authorized.

**Implementation confirmation:** the merged `grave-indexer` implementation already satisfies this provision. Two records verified live in this session state it precisely. The PR #12 record (merged 2026-11-29, merge commit `690c47a`; R3) states in its R3 correction item, verbatim: *"the independent anchor slot must be **≥** the artifact's `snapshot_slot`, enforced before any subsequent read (`anchor-behind-snapshot` failure, machine-readable). Both values are recorded in the evidence (`artifact_snapshot_slot`, `anchor_slot`). An older anchor is rejected **even if balances and total supply happen to match**"*. The committed `grave-indexer` `docs/CLAIMS_PUBLICATION.md` (main; R4) states, verbatim: *"the independent anchor slot must be at least as recent as the artifact's `snapshot_slot` (`anchor >= snapshot_slot`) — a second RPC that is behind the snapshot state can never produce a PASS, no matter how the balances and supply compare (machine-readable failure `anchor-behind-snapshot`; both values are recorded in the evidence)"*. The implemented check is exactly the §5.2 gate 4 requirement (≥ semantics). The surrounding P2/D-06 text (R7/R8) requires revalidation "at a consistent commitment/state" through an independent RPC endpoint — an off-chain read anchored by slot and `minContextSlot`, consistent with the provision and with the conclusion that no on-chain transaction is involved.

**No ambiguity remains on this point. No further owner confirmation is requested or needed; the requirement is settled and the existing implementation satisfies it.**

---

## 5. Material new findings (discovered during these checks)

1. **Governing-document repository-commitment gap:** the Roadmap v1.4 is not committed in any inspected repository, while `graveyield-protocol` `docs/README.md` declares the repositories the living source of truth. Committing the roadmap (or recording its canonical location in the documentation index) is a traceability measure; see Section 10. It is NOT a prerequisite for the anchor requirement, which is settled, or for the existing implementation.
2. **The D5 anchor-freshness gate already implements the correct ≥ semantics** (R3/R4). The parent audit's proposed on-chain-anchor work would have duplicated a satisfied requirement; it is dropped.
3. **The producer workflow's honest demonstration status is "prepared, not operational":** `grave-indexer` `docs/CLAIMS_PUBLICATION.md` records that the claims-snapshot producer workflow was validated structurally and its fail-closed secret gate demonstrated against a real controlled dispatch WITHOUT the RPC secret; the positive path (governed sink-ledger input + RPC-backed locker evidence + genuine cross-repository retrieval) has NOT been demonstrated. This reinforces the parent audit's "no genuine positive-path producer run" gap with a specific, committed source.
4. **Cross-track coupling recorded:** per R10, D6-2's authoritative `confirmed-unclaimed` classification for sink-bearing artifacts is gated on `GY_D6_D5_ACCEPTANCE_REF` — an owner-recorded D5 acceptance decision reference. Until D5 acceptance exists, sink-bearing artifacts reconcile as `d5-gated`. D6-4/D6-5 merges do not alter this; the tracks remain separate but D6-2's full authority downstream of D5 acceptance is a dependency worth tracking.

---

## 6. Corrected consolidated status (separate tracks)

| Track | Implementation | Operational acceptance | Basis |
| --- | --- | --- | --- |
| **D5** | Merged (producer unification D2/D3; trusted handoff + publication D4/P125-01; independent second-RPC revalidation gate D5/PR #12) | **PENDING — no genuine producer run, no live revalidation, no publication/readback evidence** | R3, R4, R7–R10; §7 below |
| **D6-4** | **MERGED** (PR #22, 2026-12-02) — corrected from "no implementation record" | **PENDING** — delivery destination, spool, independence, idempotency, operator credential all owner-outstanding; no drill executed | R1 |
| **D6-5** | **MERGED** (PR #23, 2026-12-03) — corrected from "no tests executed" | **PENDING** — D6-A-6.1–6.9 executed as implementation tests only; **D6-A-6.10 local-fork drill OUTSTANDING**; PG-backed batteries not executed in the acceptance environment; acceptance not claimed | R2 |

`GY_CLAIMS_ACTIONABILITY_GATE`: code-verified default OFF (fail-closed); **runtime deployment value UNVERIFIED**; unchanged; no authorization to activate.

---

## 7. D5 prerequisites still outstanding (dependency order)

1. **Appoint the independent reviewer.** Required as countersignatory for the locker-screening artifact (Stage 6 / `GY-OPS-RB-05`) and as the reviewer identity for sink-governance evidence (D-04-D). Owner decision; cannot be self-recorded.
2. **Confirm RPC providers and their independence.** The producer endpoint (`SNAPSHOTTER_RPC_URL` / `GY_SNAPSHOTTER_RPC_URL`) and the revalidation endpoint (`GY_REVALIDATION_RPC_URL`) must be genuinely independent of each other and of the D6 monitoring providers; provider identities and independence evidence are owner records (fail-closed absent). No credentials are requested or handled here.
3. **Complete the governed per-pool sink ledger.** A `gy.sink-ledger.v1` ledger for the candidate pool, owner-approved and independently reviewed per D-04-D, including the reconciliation identity `claimable + excluded == enumerated == supply`. An explicit empty ledger is valid only with the same approval discipline; a missing ledger is a hard producer failure.
4. **Complete locker screening under `GY-OPS-RB-05`.** Operator execution plus independent reviewer countersignature, protocol-wide scope, best-effort limitation stated, completed before Phase 2 certification and within the valid evidence window (Stage 6 gate). Depends on 1. Performing the screening procedure requires the runbook's stated inputs — pool address and AMM program, LP mint and token program, cluster identity (the local Mainnet fork for M1), approved RPC endpoint(s) with recorded endpoint identity, commitment, and request timestamps, the schema-validated versioned locker inventory with exact account filters and layouts, operator and reviewer identities, and the snapshot context and certification phase — and does not depend on 3 (the governed sink ledger): the ledger is required for the producer run (5) and the overall D5 acceptance package, not for conducting the screening. A qualified PASS additionally requires the independent reviewer's countersignature (a single-signature record is incomplete and cannot be used as a qualified PASS) and remains best-effort, bounded by the ratified inventory — it does not prove universal detection.
5. **Execute the genuine positive-path producer run.** Dispatch the claims-snapshot workflow (or the operator-run CLI) with the governed inputs and the configured RPC secret so the real `grave-snapshotter-cli` seals a claims-grade artifact. Depends on 2 and 3. This is the step that converts the producer workflow from "prepared" to "operational".
6. **Live independent revalidation and publication/readback.** Run the indexer publication gate end to end: independent second-RPC revalidation (anchor ≥ snapshot slot, fail-closed), draft-first publication, read-back, versioned-release and stable-pointer verification, revalidation evidence persisted as `claims-artifact-revalidation.json`. Depends on 5.
7. **Record D5 acceptance.** The owner records the D5 operational-acceptance decision (and the `GY_D6_D5_ACCEPTANCE_REF` it must resolve to). Merged PRs, CI, mocks, or test results never satisfy this gate. Depends on 1–6.

The parent audit's other D6-side outstanding items are tracked separately: D6-4 owner inputs (OD-24/25/26/27/30, operator token, drills) and D6-5's D6-A-6.10 drill plus acceptance-environment PostgreSQL battery execution.

---

## 8. Verified vs. unverified (explicit statement)

**Verified:**

- **Roadmap v1.4 §5.2 gate 4 (owner-supplied governing document):** the independent validation anchor slot must be greater than or equal to the artifact snapshot slot, and an on-chain anchor transaction is not required by this provision. **Verification provenance:** verified **verbatim** against the owner-supplied Roadmap v1.4 file directly inspected in the current session (owner-uploaded into this session's workspace — see Section 0.1); independently corroborated by the merged `grave-indexer` implementation record (R3, R4, re-inspected live in the current session). This verification status is not weakened by the repository-commitment status below.
- PR #22 (D6-4) merged 2026-12-02T18:02:20Z with its stated scope, tests, and boundaries; D6-4 acceptance inputs owner-outstanding (R1).
- PR #23 (D6-5) merged 2026-12-03T02:21:48Z; D6-A-6.1–6.9 executed as implementation tests; D6-A-6.10 drill outstanding; D6-5 acceptance not claimed (R2).
- `grave-indexer` PR #12 merged 2026-11-29 (`merged_at: 2026-11-29T09:08:51Z`, verified live in this session; the parent audit's header table date of 2026-12-01 is inaccurate — see the session inspection note); the D5 revalidation gate implements `anchor >= snapshot_slot` fail-closed, with no on-chain anchor transaction anywhere in the record (R3, R4).
- The actionability gate's committed parser and example default it to OFF fail-closed; both merged PRs record the gate untouched (R5, R6).
- The M1 spec, P1–P7 decision text, and the D3 sole-producer runbook match the prerequisites listed in §7 (R7–R9).

**Unverified:**

- The runtime value of `GY_CLAIMS_ACTIONABILITY_GATE` in any deployed environment (deployment configuration not inspected).
- Everything listed in §7: provider identities/independence, sink ledger, reviewer appointment, locker screening, positive-path producer run, live revalidation, publication/readback, acceptance decisions — none of these exists as verifiable evidence yet.

**Location status (fact, not a verification claim):** at the time of the original checks, neither the Roadmap v1.4 nor the parent audit was **committed in** the five inspected repositories — re-confirmed in the current session by organization-wide code search and directory inspection. Both were then supplied as owner-provided project-workspace documents and directly inspected (Section 0.1). The documentation PR that commits this addendum commits the parent audit and the Roadmap v1.4 alongside it as the traceability measure recommended in Section 10 item 1; this supersedes the repository-absence fact for these documents from the PR's merge forward, without altering any verification performed against them.

---

## 9. Does the D5 readiness conclusion change?

**No. The D5 conclusion remains NOT READY to schedule the genuine producer run.** The corrections are record-accuracy fixes (D6-4 and D6-5 implementation status, gate statement scope, gate-4 interpretation); none of them produces new operational evidence. Every gap the parent audit identified stands: unconfirmed RPC providers and independence, missing governed sink ledger, incomplete locker screening, no appointed independent reviewer, no genuine positive-path producer run, no live independent revalidation, and no publication/readback evidence. Two of the parent audit's statements were in fact **too pessimistic** about implementation records (D6-4, D6-5) — but implementation merges do not constitute operational acceptance, so the readiness conclusion is unchanged.

---

## 10. Recommended next owner actions

1. **Documentation governance (traceability only):** commit the Roadmap v1.4 to its canonical repository location, or record that canonical location in the repository documentation index. This is for future traceability and to prevent workspace/repository divergence — it is explicitly **NOT** a prerequisite for the anchor requirement (settled, Section 4), for the existing implementation, or for any item below.
2. **Appoint the independent reviewer** (D5 prerequisite 1) — the earliest-blocking owner decision in the dependency chain.
3. **Record provider identities and independence evidence** for the producer and revalidation endpoints (D5 prerequisite 2), and for the D6 monitoring providers on their own track.
4. **Approve and publish the governed per-pool sink ledger** for the candidate pool (D5 prerequisite 3).
5. **Authorize the locker-screening execution** once the independent reviewer is appointed (item 2 above; §7 prerequisite 1 — the countersignatory cannot exist before the appointment), with the `GY-OPS-RB-05` required inputs in place: pool address and AMM program, LP mint and token program, cluster identity (the local Mainnet fork for M1), approved RPC endpoint(s) with recorded endpoint identity, commitment, and request timestamps, the schema-validated versioned locker inventory with exact account filters and layouts, operator and reviewer identities, and the snapshot context and certification phase. The governed sink ledger (item 4) is not a prerequisite for performing the screening procedure itself — the runbook's required inputs do not include it; it remains a prerequisite for the later producer run (§7 prerequisite 5) and the overall D5 acceptance package. A qualified PASS additionally requires the independent reviewer's countersignature; a single-signature record is incomplete and cannot be used as a qualified PASS. Screening remains best-effort against the ratified inventory (UNCX is the only locker currently query-authoritative in the committed inventory) and does not prove universal detection.
6. **Authorize the genuine producer run** only after 2–5 are complete, then the live revalidation/publication/readback (D5 prerequisites 5–6) — each requiring explicit owner authorization per the standing constraint; no operational execution is authorized by this addendum.
7. **On the D6 tracks (separate):** supply the D6-4 owner inputs (delivery destination, qualified spool, retention window, single-path acceptance, idempotency qualification, operator ack credential) and authorize the D6-A-6.10 local-fork drill plus acceptance-environment PostgreSQL battery execution for D6-5.
8. **Perform a runtime configuration read-back** of `GY_CLAIMS_ACTIONABILITY_GATE` in every deployed console environment to convert the UNVERIFIED runtime value to a verified one. The gate must remain OFF; activation requires a separate, explicit owner decision under D6-OD-13 after D6-A-6.1–6.10 pass.

---

## Confirmation of scope (v1.1)

This revision changed only: the header version/status lines, the change summary, Section 0 (including the corrected R1 evidence entry and the document-availability and session-inspection notes), Section 4, Section 8, and Section 10, plus the traceability phrasing of Section 5 finding 1 to match the corrected availability framing. **No other substantive findings were changed.** Two narrow final-pass adjustments are recorded in the header's final pre-commit pass note: the Section 4 implementation-confirmation quote was re-attributed to the retrievable PR #12 record and the committed `CLAIMS_PUBLICATION.md`, and the R3/PR #12 merge-date note was added. Corrections 1–3 (D6-4, D6-5, actionability gate), the material findings 2–4, the consolidated status table (Section 6), the D5 prerequisites (Section 7, apart from the prerequisite-4 input/dependency clarification recorded in the review-correction pass note above), and Section 9 are unchanged in substance. **The D5 readiness conclusion remains NOT READY to schedule the genuine producer run.** D5, D6-4, and D6-5 implementation and operational-acceptance statuses remain separate tracks. No evidence, owner decisions, approvals, test results, or operational acceptance were invented; no secrets or credentials appear in this document; no gate setting was changed, the committed parser and documented default remain fail-closed to OFF, and the deployed runtime value remains UNVERIFIED pending owner-side configuration read-back.
