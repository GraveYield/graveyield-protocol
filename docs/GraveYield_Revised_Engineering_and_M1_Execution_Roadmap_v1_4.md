# GraveYield — Revised Engineering and M1 Execution Roadmap

**Revision:** 1.4  
**Prepared:** 30 November 2026  
**Supersedes:** Revised Engineering and M1 Execution Roadmap v1.3  
**Status:** Active engineering and execution roadmap aligned with the owner-approved `docs/M1_EXECUTION_SPEC.md` and subsequent owner-approved product decisions.

---

## 1. Purpose and governing objective

This revision records the current reported implementation position through 30 November 2026, separates merged code from operational acceptance, and establishes the next bounded engineering work.

The governing engineering milestone remains **M1 Engineering Readiness followed by the approved 15-stage local Solana Mainnet-fork lifecycle**. M1 uses genuine Mainnet fixtures in an isolated local validator. It is not a Testnet deployment, a public Mainnet operation, or proof of Mainnet production readiness.

The governing execution specification is `docs/M1_EXECUTION_SPEC.md`. That specification and later owner-approved decisions take precedence over older roadmap wording. This roadmap does not silently alter protocol economics, eligibility thresholds, holder entitlements, or production authorization.

Workstream C is recorded complete. Workstream D1–D5 implementation changes have been merged across the relevant repositories, but **D5 operational acceptance remains pending** until the genuine producer-to-publication evidence gates in Section 5.2 are satisfied. The next bounded engineering workstream is D6, a read-only audit and then (only if justified) implementation of Salvor no-claim monitoring/watchlist behavior.

Salvor Bots production deployment and SOL-fee requirements are captured separately in Section 7. They are approved product requirements, not implemented functionality, and are not part of D6 or authorization to deploy to Mainnet.

## 2. Current position

### 2.1 Workstream C

**Recorded status: complete.** The canonical C1 evidence pipeline workstream was completed following the previously recorded SlotHashes correctness and WSOL sourcing work, plus the subsequent integration and validation work. Do not reopen C absent a fresh, source-backed regression or a specific unclosed acceptance requirement. Historical PR identifiers are retained in project records; this status does not imply that every repository has been independently re-audited at its current default-branch HEAD in this revision.

### 2.2 Workstream D — implementation merged; D5 operational acceptance pending

The following implementation work is recorded as merged:

| Workstream / repository | PR | Recorded disposition |
|---|---:|---|
| `graveyield-protocol` — D1 consistent-state snapshot controls | #122 | Merged; known implementation SHA `f1eda61f46dbf531c2d83315fa9dcdf6527b240a` |
| `graveyield-protocol` — D2 versioned sink ledger and evidence | #123 | Merged; known implementation SHA `9bb2208b1e5795d9cb1c2f763c8ade503ccad411` |
| `salvor-bots` — D3 Rust producer integration and artifact validation | #9 | Merged; known PR head `dc0fd5e992acbd6da8a3b1fc99962df88afb0098`; library-level integration limitation remains |
| `grave-indexer` — supporting D3 integration | #8 | Merged; recorded main SHA `6b775d20cc154c0b791cea7d097506bad5387f3d` |
| `graveyield-console` — supporting D3 integration | #18 | Merged |
| `graveyield-protocol` — producer workflow hardening | #125 | Merged; recorded SHA `572740e031a0` |
| `grave-indexer` — trusted producer handoff | #11 | Merged; recorded PR head `f5318eed97fb9b0b2cd30201214c78a6a622aded` |
| `grave-indexer` — D5 independent snapshot revalidation | #12 | Merged after R1–R4 corrections; recorded reviewed head `f69183a9c9cb40bb12f0d511b606be4d4f50c2dd` |
| `graveyield-protocol` — producer `sink-ledger.json` artifact handoff | #130 | Merged; recorded PR head `2abb2db3de313b5712f8219d8ad4e6f84569ba81` |

These are historical identifiers and recorded merge dispositions, not a claim that the listed SHAs are the current default-branch HEADs. Re-fetch live repository state before any new implementation or status assertion.

### 2.3 D5 operational acceptance is not complete

Merged implementation and green CI are necessary but insufficient. The evidence reviewed to date did not establish a genuine end-to-end production-producer run, authorized independent RPC revalidation, or actual immutable publication consuming the exact producer bytes. Therefore D5 remains **implementation merged / operational acceptance pending**.

Until all D5 gates in Section 5.2 are evidenced, sink-bearing artifacts must fail closed. Do not describe D5 as production-ready, end-to-end accepted, or operationally complete solely because PRs merged, tests passed, or a mocked workflow succeeded.

### 2.4 Immediate next workstream — D6

D6 is limited to Salvor LP-holder no-claim monitoring/watchlist behavior. Begin with a read-only audit across `salvor-bots`, `grave-indexer`, and `graveyield-console`. Identify the authoritative claim state and trace its availability, freshness, identity, and presentation. Report source-backed gaps before proposing implementation. D6 must not change entitlements, claim calculations, distribution rules, or the Salvor allocation. The Salvor LP-holder leaf remains unclaimed/stranded and is not redistributed.

### 2.5 Five-repository scope and historical evidence

The broader engineering scope comprises:

1. `GraveYield/graveyield-protocol`
2. `GraveYield/grave-indexer`
3. `GraveYield/salvor-bots`
4. `GraveYield/graveyield-console`
5. `GraveYield/graveyield-site`

The 19 November 2026 Stage 1 technical validation report and earlier roadmap findings are historical risk inputs, not automatic descriptions of current source state. Verify current code and evidence before reporting any historical defect as unresolved. In particular, PR #116 addressed the former C1 SlotHashes mismatch and PR #117 addressed M1 WSOL sourcing. Snapshot completeness, producer provenance, independent revalidation, and publication integrity remain governed by the explicit D5 acceptance gates below.

## 3. Binding protocol and operational constraints

### 3.1 Eligibility criteria

The six criteria remain all-or-nothing:

| Criterion | Requirement |
|---|---|
| C1 | Trading inactivity of at least 7,776,000 seconds (90 days), proven by the required signed last-swap attestation |
| C2 | Price collapse of at least 9,900 basis points (99%) from the attested launch-price baseline |
| C3 | At least 500,000,000 raw WSOL quote-side units |
| C4 | LP supply strictly greater than 1,000 raw units |
| C5 | Zero locked LP, subject to the approved locker-verification boundary |
| C6 | At least two actual epochs between Phase 1 and Phase 2 |

No implementation may lower, bypass, mock, or weaken these requirements.

### 3.2 M1 pool sourcing

For M1 sourcing, require exactly one WSOL mint and WSOL as the Raydium V4 `pc_mint` / quote side. This is an M1 sourcing restriction, not a permanent protocol orientation restriction.

C3 is a raw-unit comparison. Preserve the approved quote-side orientation and do not reinterpret the threshold.

### 3.3 Locker screening

- UNCX verification is mandatory.
- Confirmed non-UNCX locks disqualify a candidate.
- Unknown custodians disqualify a candidate.
- Incomplete inventory, query, or custody enumeration cannot receive PASS.
- The supported in-repository locker adapter is UNCX. Other locker protocols are not query-authoritative unless independently validated.

Permitted limitation statement:

> Best-effort screening against a ratified inventory — not universal detection.

### 3.4 LP-holder entitlements and snapshot integrity

- Preserve original LP-holder entitlements.
- Do not silently exclude, reassign, or redistribute any holder entitlement.
- The Salvor LP-holder leaf remains unclaimed/stranded under the current D-04 treatment; it is not redistributed.
- The on-chain salvage path pins total LP supply. It does not independently prove that a supplied Merkle root derives from a complete and correct enumeration of every LP-holder balance.
- Do not claim cryptographic holder-level completeness or drift protection unless implemented and verified.
- Sink exclusions require owner approval, independent review, publication, and reconciliation.
- Snapshot producer, custody accounting, holder enumeration, Merkle derivation, and claims consumption must be evaluated as one evidence chain.

### 3.5 Settlement and atomicity

- Preserve the exact 40/40/20 allocation.
- Critical settlement operations remain atomic.
- Do not alter settlement arithmetic, claim entitlements, or protocol economics as part of unrelated engineering tasks.

### 3.6 Actual time and epoch progression

M1 evidence must use actual elapsed time and actual epoch transitions. Clock acceleration, timestamp manipulation, epoch skipping, fabricated evidence, and synthetic eligibility represented as genuine evidence are prohibited.

### 3.7 Unresolved decisions

D-16 and G-18b remain unavailable/unresolved in the operative record. Do not invent definitions or assign them operative M1 effects. Raise dependencies for owner clarification.

## 4. M1 — approved 15-stage lifecycle

Execute and retain evidence for all 15 stages defined by `docs/M1_EXECUTION_SPEC.md`:

1. Validate a Mainnet-compatible Jupiter quote/route, required programs and dependencies; simulate and complete a successful fork-only swap.
2. Set up the oracle path with separate C1/C2 identities, custody, funded payer, G-12 → G-16 → G-17 transaction path, actual SlotHashes sysvar-pair validation, signing, freshness, replay protection, and local-fork submission.
3. Produce a genuine launch-price attestation.
4. Produce a genuine C1 Phase 1 attestation and anchor.
5. Observe two actual epoch transitions.
6. Independently verify C1–C6 and complete manual locker screening under `docs/ops/GY-OPS-RB-05.md` R9; obtain operator and independent-reviewer countersignature before Phase 2.
7. Produce a fresh Phase 2 C1 attestation using the same evaluator; verify bitmap equality and Stage 6 PASS/countersignature.
8. Produce the pre-salvage snapshot using Rust `grave-snapshotter` as the sole production producer; independently compare complete holder set, balances, supply, and root at a consistent state; apply only owner-approved sink exclusions; publish and hash the immutable artifact before the one authorized local-fork salvage; verify the root.
9. Reconcile the 40/40/20 allocation. The P2 Salvor leaf remains unclaimed/stranded and is not redistributed.
10. Verify the exact immutable Stage 8 artifact; rederive root, leaves, and proofs; match the on-chain PoolRegistry root, supply, enumeration, sink ledger, custody, and hash manifest; verify the claims console consumes the same Rust artifact. This is final evidence publication, not artifact regeneration or replacement.
11. Complete a legitimate LP-holder claim.
12. Verify duplicate-claim rejection.
13. Verify dust accounting and perform the one-shot `sweep_dust` where applicable; leave the LP-holder bucket untouched.
14. Exercise pause/failure scenarios and verify atomic rollback.
15. Assemble the complete evidence bundle and complete an independent check.

**Time requirement:** the lifecycle must include at least 7,776,000 seconds of actual elapsed time and two actual local-validator epoch transitions where specified. Do not accelerate or synthesize either requirement.

## 5. Workstream execution order

### Workstream C — Canonical C1 evidence pipeline

**Recorded status: complete.** Do not duplicate completed work unless a fresh audit demonstrates a concrete regression, repository parity defect, or unclosed acceptance requirement. Historical merges do not substitute for checking current default-branch state when a new change depends on it.

### Workstream D — Snapshot and claims integrity

**Recorded status: D1–D5 implementation PRs merged; D5 operational acceptance pending.** The purpose is to establish a reproducible, auditable relationship between LP-holder state, the snapshot artifact, the Merkle tree, on-chain state, sink accounting, and claims-console consumption.

#### D1–D4 — implementation status

The merged changes include consistent-state snapshot controls, a versioned sink ledger with digest/evidence handling, Rust producer integration and stricter artifact validation, trusted producer handoff, and producer workflow hardening. The salvor-bots integration was accepted as a library-level integration, with an important limitation: prior CI evidence used mocked subprocess execution and did not prove that a non-test runtime constructs and executes the production Rust snapshot pipeline on production hosts. Deployment of the Rust binary and governed ledgers to production hosts was not evidenced by that CI result.

The trusted producer handoff and workflow artifact work add producer identity, workflow identity, artifact binding, size/digest/length checks, immutable producer records, and draft-first publication/readback behavior. These controls improve provenance and fail-closed handling; they do not themselves prove that a genuine producer run occurred or that publication has consumed the same bytes in a live operational run.

#### D5 — required operational acceptance gates

D5 may be marked operationally accepted only after a single genuine validated producer run demonstrates all of the following, with independently reviewable evidence:

1. **Genuine producer execution:** the approved Rust `grave-snapshotter` production producer actually runs and creates both the claims artifact and `sink-ledger.json` from the same validated run. The artifacts must be bound to one producer identity, provenance record, run/workflow identity, source/head identity, and digest set.
2. **Same-run artifact binding:** the claims artifact and sink ledger are retrieved from the same producer run. Their exact bytes, lengths, and cryptographic digests are checked against the provenance record. Missing, substituted, stale, cross-run, or mismatched artifacts fail closed.
3. **Independent RPC revalidation:** an authorized, genuinely independent RPC source revalidates the relevant state. Evidence must identify the RPC/validation context without disclosing credentials. Mocks or two aliases to the same underlying source do not establish independence.
4. **Snapshot anchor:** the independent validation anchor slot must be greater than or equal to the artifact snapshot slot. Older or malformed anchors fail closed.
5. **Holder and supply reconciliation:** independently reconcile the complete enumerated holder set, individual balances, total LP supply, and derived root at a consistent state. Recompute and compare the Merkle root, leaves, and proofs. Record the known limitations; do not elevate operational reconciliation into an on-chain completeness guarantee.
6. **Sink and custody reconciliation:** reconcile the governed sink ledger, exact sink exclusions, custody evidence, and locker evidence. Sink exclusions require owner approval and independent review. Empty or absent sink/lock evidence is not proof that no such accounts exist.
7. **Exact-byte publication:** prove that the publication workflow consumes the exact immutable bytes produced and validated in that same run. Verify draft creation, readback, digest/length equality, immutable release identity, and stable-pointer behavior. No regeneration, replacement, or silent substitution is permitted between validation and publication.
8. **Failure behavior:** demonstrate fail-closed behavior for missing artifacts, wrong producer, invalid workflow identity, digest mismatch, stale or older anchor, incomplete enumeration, supply drift, sink-ledger mismatch, RPC failure, and publication/readback failure.
9. **Independent review:** retain the run identifiers, repository HEADs, artifact digests, RPC evidence, reconciliation outputs, publication identity, CI/test evidence, and independent reviewer sign-off.

Until this evidence is available, sink-bearing artifacts fail closed and D5 remains pending. A successful test suite, Devnet smoke, synthetic workflow, mocked subprocess, merged PR, or CI result is not a substitute for this operational acceptance evidence.

#### Preserved trust boundary

The protocol pins total LP supply on-chain, but the on-chain path does not independently prove that a supplied Merkle root derives from a complete enumeration of every LP-holder balance. Holder-level re-enumeration/drift invalidation is not an on-chain guarantee. Independent RPC checks, artifact provenance, immutable publication, and reconciliation are operational controls. Do not describe them as cryptographic holder-level completeness or drift protection enforced by the program unless that enforcement is separately implemented and verified.

The Rust producer is intended to be the sole production producer. The historical TypeScript/Rust asymmetry and divergence in sink/locked-LP treatment motivated D1–D5. Do not reintroduce a TypeScript production fallback or represent a development-only Rust rehearsal as production execution. Claims consumption must use the same validated immutable producer artifact.

### Workstream D6 — Salvor LP-holder no-claim monitoring/watchlist

**Priority: next bounded workstream. Start read-only.**

Objective: provide accurate monitoring of the Salvor LP-holder allocation when its claim remains unclaimed, without changing entitlement or distribution behavior.

Initial audit scope is restricted to:

- `salvor-bots`
- `grave-indexer`
- `graveyield-console`

Read-only audit sequence:

1. Re-fetch the current default-branch HEAD SHA for each in-scope repository.
2. Locate the authoritative on-chain claim state and determine whether the source of truth is the relevant claim/account state, a derived indexer record, or another explicitly specified protocol state. Do not assume an off-chain status field is authoritative.
3. Trace the state from its authoritative source through indexer ingestion/API and into Console presentation.
4. Determine how the system distinguishes unclaimed, claimed, unavailable, stale, and not-yet-indexed states. Verify refresh behavior, confirmation/finality assumptions, and error handling.
5. Verify the watchlist identifies the correct Salvor allocation/claim leaf and cannot confuse it with another holder or pool.
6. Check that monitoring is read-only and does not construct, authorize, submit, or trigger a claim or redistribution transaction.
7. Produce a source-backed gap report with exact paths, behavior, evidence, severity, and acceptance tests. Separate confirmed defects from missing tests or unavailable operational evidence.

Only after the audit report identifies a concrete gap should a narrow implementation proposal be prepared. Any implementation must preserve the original allocation and entitlements, must not auto-claim, must not reassign or redistribute the Salvor leaf, and must not change the 40/40/20 economics. D6 does not include the Salvor Bots production deployment/fee work described in Section 7.

Acceptance: an independent reviewer can trace the Salvor LP-holder claim state to its authoritative source, verify the displayed watchlist state is accurate and freshness-aware, and establish that the monitoring path cannot alter entitlements or initiate a claim.

### Workstream E — Local Mainnet-fork readiness

**Priority: after the applicable C, D, and E readiness gates.**

Objective: prepare and execute the 15-stage M1 lifecycle in an isolated local validator using genuine Mainnet fixtures.

Required work:
- Verify required program IDs, binaries, versions, dependencies, and fork compatibility.
- Verify Jupiter route/quote and complete a successful fork-only swap.
- Verify oracle identities, transaction path, SlotHashes pair, freshness, replay protection, and submission.
- Verify all six eligibility criteria and the manual locker process.
- Complete snapshot/claims integrity gates before salvage, including D5 operational acceptance where the lifecycle depends on sink-bearing artifacts.
- Execute the full 15-stage lifecycle without skipping or fabricating time/epoch requirements.
- Preserve logs, transaction signatures, artifacts, manifests, checksums, and independent review records.

Acceptance: all 15 stages pass with reproducible evidence and no public-cluster or Mainnet write.

## 6. Cross-cutting engineering requirements

All implementation work must:

1. Fail closed on missing, stale, malformed, ambiguous, substituted, or unverifiable evidence.
2. Preserve owner-approved protocol economics, eligibility thresholds, and holder entitlements.
3. Include regression tests for each confirmed defect.
4. Include cross-repository tests or integration evidence when a change crosses repository boundaries.
5. Record exact repository HEADs, dependency pins, producer identity, and relevant run IDs.
6. Keep credentials out of source, logs, artifacts, agent context, and evidence bundles.
7. Keep production publication and chain operations separate from local engineering validation.
8. State limitations precisely; distinguish operational controls from cryptographic guarantees.
9. Avoid broad refactors when a narrow, testable change closes the requirement.
10. Report test results only when the corresponding commands or CI runs were actually executed and inspected.
11. Treat agent summaries and CI as evidence inputs, not independent proof of runtime operation or production acceptance.
12. Ensure monitoring/watchlist functionality is read-only unless a separate owner-approved specification explicitly authorizes a state-changing action.

## 7. Salvor Bots — owner-approved production deployment and SOL-fee requirements

This section records approved product direction. It is **not evidence that the functionality exists**, is implemented, or is authorized for production release. It is a separate product workstream and must not be folded into D6.

### 7.1 User experience and deployment model

- All five Salvor Bots appear in the Console UI by default.
- Each bot has its own independent Deploy action.
- Users deploy bots one at a time. Selecting or deploying one bot must not deploy, authorize, or activate any other bot.
- Each Deploy action represents a separate production deployment and a separate wallet authorization.
- The intended destination is production Solana Mainnet. There is no user-facing Testnet deployment flow in this Mainnet product plan. Local Mainnet-fork work remains engineering validation for M1; it is not the production bot deployment environment.
- A production deployment must not be represented as successful merely because a wallet transaction was signed or a fee transfer was observed.

### 7.2 Protocol fee

- The product may charge a protocol-defined deployment fee payable to GraveYield, in addition to Solana network fees.
- The protocol fee asset is **SOL only**.
- No GY token exists or is planned. Introducing a GY token is outside this roadmap.
- Fee amount/schedule, treasury address, fee-change authority, refund rules, and any applicable exemptions remain unspecified. Do not invent or hardcode values in implementation plans.
- Before wallet approval, the UI must separately disclose the protocol fee in SOL, the destination treasury, and the estimated/quoted Solana network fee. The network fee and protocol fee must never be conflated.
- The protocol fee must be bound to the specific bot deployment being authorized. Duplicate submissions, retries, timeouts, and repeated clicks must not cause duplicate charges.
- Collect the protocol fee only when the deployment succeeds, using an atomic or equivalently strongly reviewed design. If off-chain provisioning is involved, explicitly design and review the failure/compensation boundary; a successful SOL transfer alone does not prove that a bot is deployed or running.
- Fee/treasury configuration must not be user-interface controlled. Changes require the specified owner-authorized governance/control path once defined.
- Audit records must bind bot ID, deployment ID, wallet/authorization context, transaction signature, fee amount, treasury, outcome, and relevant timestamps/status transitions.
- Wallet rejection, transaction failure, RPC uncertainty, provisioning failure, timeout, retry, and partial completion must produce safe, unambiguous outcomes. The UI must verify authoritative deployment state before showing a bot as deployed.

### 7.3 Required architecture/specification before implementation

The technical meaning of “deployment” is not yet specified. It may involve on-chain activation/registration, off-chain worker provisioning, or both. Before implementation, prepare a separate bounded specification that defines:

1. The authoritative program/service and state that determine whether a bot is deployed and active.
2. Bot identity, deployment identity, wallet authorization, and the binding between a user action and exactly one bot.
3. The success criteria for deployment, including any off-chain worker readiness/health evidence.
4. How SOL fee collection is coupled to successful deployment, including atomicity or compensation for off-chain work.
5. Idempotency keys, duplicate-charge prevention, retry semantics, timeout handling, and recovery from partial failure.
6. The SOL fee amount/schedule, treasury address, fee-change authority, refund policy, and authorization for any exceptions.
7. Which users/wallets may deploy each bot and what wallet approval authorizes.
8. The authoritative source and freshness rules used by Console to display deployment status.
9. Security review, failure-injection tests, monitoring, audit retention, and production rollout/rollback controls.

No production Mainnet deployment or fee collection is authorized by this roadmap. Do not begin implementation that can charge users or alter Mainnet state until the separate specification is approved, the design is reviewed and tested, and the owner explicitly authorizes the production action.

## 8. Execution and authorization boundaries

The following are **not authorized by this roadmap**:

- Testnet deployment or Testnet transactions as a user-facing Salvor Bots deployment flow.
- Public Mainnet deployment, transactions, fee collection, or state changes.
- Production snapshot publication or stable-pointer activation before D5 operational acceptance and explicit authorization.
- Production workflow dispatch unless explicitly authorized for the specific operation.
- Production key generation, custody changes, or disclosure of secret material.
- Merging PRs or changing repository rulesets without explicit owner authorization.
- Any change to LP-holder entitlements, claim calculations, the 40/40/20 allocation, or the Salvor unclaimed/stranded leaf.

Permitted next actions:
- Read-only inspection of repository state and CI.
- Read-only D6 audit across the three in-scope repositories.
- Local analysis and testing.
- Narrow feature-branch implementation and PR preparation within existing repository permissions, after a source-backed gap report and within approved scope.
- Local-validator/Mainnet-fork preparation that does not touch public clusters.
- Documentation and evidence updates within the approved scope.
- Preparation of the separate Salvor Bots deployment/fee specification; not production execution.

If repository protections block a permitted feature-branch action, inspect and report the exact restriction. Do not change protections as a workaround. Never request, paste, or expose secrets, access tokens, private keys, seed phrases, or credential-bearing RPC URLs.

## 9. Immediate execution checklist

- [x] Workstream C recorded complete; do not reopen absent a source-backed regression or unclosed requirement.
- [x] D1–D5 implementation PRs recorded merged.
- [ ] Complete D5 operational acceptance using one genuine producer run, same-run claims and sink-ledger artifacts, authorized independent RPC revalidation, anchor-slot check, holder/supply/root/sink/locker reconciliation, and exact-byte immutable publication evidence.
- [ ] Until D5 acceptance, ensure sink-bearing artifacts fail closed.
- [ ] Begin D6 with read-only current-HEAD audit of `salvor-bots`, `grave-indexer`, and `graveyield-console`.
- [ ] Identify and document authoritative Salvor claim state and the complete source-to-Console watchlist path.
- [ ] Produce a source-backed D6 gap report before proposing implementation.
- [ ] Keep D6 read-only with respect to claims, entitlements, and distribution; do not redistribute the Salvor leaf.
- [ ] Prepare a separate Salvor Bots deployment/fee architecture specification covering production Mainnet deployment, independent per-bot authorization, SOL-only fee, success coupling, idempotency, failure handling, and authoritative status.
- [ ] Do not implement or execute production deployment/fee collection without separate approval and explicit authorization.
- [ ] Complete applicable D5 and M1 readiness gates before beginning the 15-stage local-fork lifecycle.
- [ ] Preserve actual elapsed time of at least 7,776,000 seconds and two actual local-validator epoch transitions; do not accelerate or synthesize them.

## 10. Reporting format for each implementation task

Every task report must include:

- Repository and exact base/head SHA.
- Requirement and source specification.
- Verified current behavior and how it was independently inspected.
- Exact gap (or explicit statement that no gap was found).
- Files changed and rationale.
- Tests executed, exact commands/CI run IDs, and actual results.
- Cross-repository impact and integration evidence.
- For producer/publication work: producer identity, run/workflow identity, artifact names, byte lengths, digests, snapshot/anchor slots, RPC independence evidence, and immutable publication identity.
- Remaining limitations and trust boundaries.
- Authorization boundary confirmation.
- PR link and merge status, if applicable.

Do not report an item as complete based solely on an agent's assertion, a planned test, a green check from a different commit, mocked execution, or a Devnet smoke that does not establish the stated production acceptance criterion.

---

**Roadmap control statement:** Workstream C is recorded complete. D1–D5 implementation PRs are recorded merged, but D5 operational acceptance remains pending until the genuine producer, independent RPC, reconciliation, and exact-byte publication gates are met. D6 begins with a read-only audit of Salvor no-claim monitoring across `salvor-bots`, `grave-indexer`, and `graveyield-console`. Salvor Bots production deployment and SOL-fee functionality requires a separate approved specification and explicit production authorization. M1 remains the full 15-stage local Mainnet-fork lifecycle; this roadmap does not authorize public Testnet or Mainnet activity.
