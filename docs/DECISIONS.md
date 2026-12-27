# GraveYield — Decision Records

> Append-only register of binding decisions that gate or resolve items in
> `docs/BASELINE_REPORT.md` (blocker register B1–B9, next steps NS-1–NS-9)
> and `docs/PRE_MAINNET_CHECKLIST.md`. New decisions are appended; existing
> entries are not rewritten except by explicit owner direction (DR-002
> wording cleanup, 2026-11-04). Each entry states the decision, the evidence
> basis, and the consequence surface so a future reader can reconstruct why
> the tree looks the way it does without replaying the original discussion.

## Register

| ID | Date (UTC) | Decision | Resolves |
|---|---|---|---|
| DR-001 | 2026-10-25 | NS-1: deployer key custody resolved — dead key; path B (fresh devnet deployment); current deployment retained as frozen static reference | B1, NS-1 (gates NS-2) |
| DR-002 | 2026-11-03 | NS-2 authority key lost (forensics 2026-11-03; owner-side search empty); NS-2 deployments preserved untouched as historical evidence; NS-3 approved with fresh deployment identities — keys generated and held by the owner, deployment executed manually by the owner | phase-4 assessment B1, decision D1 (branch b) |
| DR-003 | 2026-11-19 | M1 owner decision package: D-04 acquisition/P2/register/sinks; D-05/Q-04; D-09/Q-05; D-02 governance trust; dedicated fork keys; D-06 P1–P7; D-16/G-18b unavailable; GY-M1-CR-001 cluster ruling; authorize M1 execution specification | M1 specification and owner-decision provenance |
| DR-004 | 2026-12-08 | Approved C2 oracle decision (`GY-D5-TRACK-B-002`): ORACLE-001 (168-byte Ed25519 first-swap launch-price attestation, >=9,900 bps) remains the current C2 mechanism with zero Pyth integration; Pyth approved as a planned Testnet-phase engineering workstream (`GY-TN-PYTH-001`) with its detailed technical role open; D5-first sequencing (`TN-D-6 = Option 2`) preserved | `GY-D5-TRACK-B-002` (C2 direction settled; Pyth Testnet technical role open) |
| DR-005 | 2026-12-09 | Consolidated D5 owner-settled decisions (`GY-D5-OWNER-DECISIONS-001`): OD-1 appoints Gemini Neon 4 as independent D5 reviewer (qualification/independence evidence open) and sets Google Drive `GraveYield / D5 / Evidence Archive` (>=2-year retention, SHA-256 manifest, dated run folders, separate encrypted backup; operational verification open); OD-2 reaffirms Helius (`SNAPSHOTTER_RPC_URL`) producer / Alchemy (`GY_REVALIDATION_RPC_URL`) revalidator (independence and secret provisioning unverified); C2 reaffirms `ORACLE-001` current with Pyth as a planned Testnet workstream (`GY-D5-TRACK-B-002`); Testnet sequencing reaffirms D5 operational acceptance first, then Testnet (Testnet not skipped) | `OD-1` appointment & archive policy settled; `OD-2` provider selection, `C2`/`Pyth`, and `TN-D-6` D5-first sequencing consolidated (operational verification & execution gates remain open) |
| DR-006 | 2026-12-10 | Updated D5 owner decisions (`GY-D5-OWNER-DECISIONS-001` §5): OD-1 appoints **Gemini Agent** as independent D5 reviewer superseding Neon 4 (historical 2026-12-09 appointment preserved; qualification/independence evidence & review UNVERIFIED) and adopts stricter evidence retention (`certification lifetime + >=2 years`, preserving Google Drive `GraveYield / D5 / Evidence Archive`, SHA-256 manifest, dated run folders, separate encrypted backup; setup UNVERIFIED); OD-2 retains Helius (producer) / Alchemy (revalidator) without claiming infrastructure independence (`BL-02` UNVERIFIED); OD-3 records FISHIN/WSOL as settled initial salvage candidate with LP-holder/custody accounting and `gy.sink-ledger.v1` UNVERIFIED/pending; OD-4 approves `finalized` commitment (exact run parameters UNVERIFIED; `OD-5` BLOCKED); OD-8/RC-0 approves read-only ruleset verification, live-workflow secret reconciliation preserving the `GY_CLAIMS_GITHUB_TOKEN` discrepancy, and fail-closed presence checks only (no ruleset changes or secret readback) | `OD-1` reviewer update & stricter retention baseline, `OD-2` allocation reaffirmation, `OD-3` candidate selection, `OD-4` commitment selection, and `OD-8`/`RC-0` prep direction OWNER APPROVED (operational verification & `OD-5`–`OD-7` remain UNVERIFIED/BLOCKED) |
| DR-007 | 2026-12-11 | OD-4 D5 production parameters fixed (`GY-D5-OD4-PRODUCTION-PARAMETERS-001`): fixes Solana Mainnet-Beta FISHIN/WSOL pool (`B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`), Raydium AMM V4 (`675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`), base mint (`CwoUyDERehjuMVuPQdWFLrYKXahFWDxeoJC2gxNjtW1Z`), quote mint (`So11111111111111111111111111111111111111112`), LP mint (`CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB`), Classic SPL Token (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`), Helius (`SNAPSHOTTER_RPC_URL`) / Alchemy (`GY_REVALIDATION_RPC_URL`) provider allocation, dispatch branch `main`, and `finalized` commitment (approved in `DR-006` §5.5) | `OD-4` / `B-5` (`BL-07` / `RC-0.6`) production parameters OWNER APPROVED (live pool state UNVERIFIED; `OD-1`–`OD-3`, `OD-5`–`OD-8` & D5 0/9 gates remain open/BLOCKED) |
| DR-008 | 2026-12-11 | OD-2 resolved by owner acceptance of residual infrastructure-dependency risk (`GY-D5-OD2-RESOLUTION-001`): reaffirms Helius (`SNAPSHOTTER_RPC_URL` in `graveyield-protocol` & `grave-indexer`) / Alchemy (`GY_REVALIDATION_RPC_URL` in `grave-indexer`) without change; acknowledges shared upstream infrastructure is not ruled out and hostname checks/revalidation do not prove infrastructure independence; waives written provider attestations & independent infrastructure assessment as `OD-2` / Gate 3 acceptance prerequisites under the current D5 profile | `OD-2` **`OWNER-RESOLVED`** (residual risk accepted); `BL-02` **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**; infrastructure independence **`UNVERIFIED`**; D5 remains `0/9` gates (`OPEN`) |
| DR-009 | 2026-12-16 | OD-1 independent agent reviewer qualification closed (`GY-D5-OD1-CLOSURE-001`): owner evaluated committed Track B `OD-1` dossier (`GY-D5-TRACK-B-OD1-2026-12-10`) and formally closed `OD-1` (`B-1` / `BL-04` / `RC-0.1`) for **Gemini Agent**, binding the four Gate 9 operating controls (external `agent_model_version` recording, fresh memory-isolated invocation, pre-Gate-9 verification of `GraveYield / D5 / Evidence Archive` + separate encrypted backup + post-review digest check, and normative §5 attestation) | `OD-1` / `BL-04` / `RC-0.1` **`OWNER-CLOSED`** (reviewer qualification); production Drive archive + backup **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**; Gate 9 remains **`NOT DEMONSTRATED`**; D5 remains `0/9` gates (`OPEN`) |
| DR-010 | 2026-12-16 | OD-3 governed per-pool sink ledger approved (`GY-D5-OD3-SINK-LEDGER-001`): owner (`sethoshi18`) approved explicit-empty `gy.sink-ledger.v1` (`gy-sink-ledger-fishin-wsol-2026-12-16-v1`, `297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`, `entries: []`) for FISHIN/WSOL after reconciling all `7` LP holder ATAs (`5812953404769` raw LP) to System Program EOAs with zero GraveYield affiliation, paired with fresh-context independent-agent `CONCUR` attestation (Gemini Agent) | `OD-3` / `BL-05` / `RC-0.5` **`OWNER-CLOSED`** (`D-04-D` satisfied); `RC-0.7` (`BL-06` locker screening) and `OD-5` remain open; D5 remains `0/9` gates (`OPEN`) |
| DR-011 | 2026-12-16 | OD-5 owner dispatch authorization (`GY-D5-OD5-DISPATCH-AUTHORIZATION-001`): authorizes one genuine read-only `claims-snapshot.yml` run on `refs/heads/main` with `DR-007` FISHIN/WSOL parameters and `DR-010` `297`-byte explicit-empty sink ledger, plus copy-out and standalone revalidation | `OD-5` / `RC-0.8` / `BL-01` **`OWNER-AUTHORIZED (SINGLE GENUINE PRODUCER RUN ONLY)`** (later amended via PR #172 for Run #2 `49812064947`; see `DR-012`) |
| DR-012 | 2026-12-16 | OD-7 D5 Operational Acceptance (`GY-D5-OD7-ACCEPTANCE-001`, PR #173 `3cbdf0a`): owner (`sethoshi18`) accepts all 9/9 D5 gates (`PASS_WITH_QUALIFICATIONS`, `GY_D6_D5_ACCEPTANCE_REF=GY-D5-ACCEPTANCE-2026-12-16-49812064947`), including Producer Run #2 `49812064947`, Infura independent revalidation (`12/12`), immutable `grave-indexer` publication (`49854241245`), Gate 8 10/10 fail-closed demos, Gate 9 independent review (`CONCUR_WITH_QUALIFICATIONS`), and verified Drive + off-device encrypted archive | D5 Operational Acceptance **`9/9 CLOSED (PASS_WITH_QUALIFICATIONS)`**; M1 Stage 8+ unblocked; `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `OD-2` `UNVERIFIED` preserved |
| DR-013 | 2026-12-24 | M1 Final Owner Acceptance & §9 Dispositions (`GY-M1-ACCEPTANCE-001`, Path 0A): owner (`sethoshi18`) accepts live 15-stage local Mainnet-fork run `M1-RUN-2026-12-23-06` (run baseline `f06c0ac`, PR `#191` / `main @ 528d854`, `bundle_manifest.json` SHA-256 `6f9c6d21...`, independent review `conv:93d94eafe8adaf9b52878855f45742b1` SHA-256 `ead43fa7...`) with explicit waivers on `DEV-01`..`DEV-05` conditioned on zero-deviation Phase 4 Pre-Mainnet Fork Rehearsal; confirms `D-16`/`G-18b` `UNAVAILABLE`; records `OWN-13` Console PR `#13`/`#14` `CLOSED UNMERGED / RETIRED` (remaining parity fixes & `O7` dust-threshold reference carried to Phase 2 `P2.3`) | M1 **`15/15 OWNER-CLOSED (PASS_WITH_OWNER_WAIVERS)`**; Phase 0 M1 acceptance complete (pending post-merge M1 credential revocation) → **Roadmap v2.0 Phase 1** unblocked; `GY-M1-SPEC-001` §8 non-claims & `GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved |
| DR-014 | 2026-12-25 | Phase 1 `P1.3 [HIGH]` (`OD-3` Option A, PR `#197`): oracle-attested 192-byte `GY_SNAP1` LP-holder snapshot Merkle root in `grave-vault::salvage_pool` via immediately-preceding `ed25519_program` precompile (P1.1 CPI-wrapper defense + `SlotHashes` ~512-slot freshness) plus governance-configurable `min_lp_burn_bps` (default `100` bps = `1.00%`, `1..=10_000`) and oracle-attested `min_lp_burn_amount` floor; `snapshot_oracle` (32B) + `min_lp_burn_bps` (2B) carved from `ProtocolConfig._reserved` (preserving 210-byte footprint); error codes `7023..=7030` added and `7022` broadened | **`OD-3` `OWNER-RESOLVED` (Option A)**; closes permissionless fake-Merkle-root theft & 1-LP-unit griefing; `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, zero Pyth integration, and no Mainnet authorization preserved; `sdk/src/` + `salvor-bots` wire sync queued for Phase 2 |
| DR-015 | 2026-12-25 | Phase 1 `P1.7 [MEDIUM]` (`OD-4` Option A, PR `#198`): `OBS-04` `protocol_treasury` 0-byte rent pre-seed in `grave-vault::initialize`, governance-gated `withdraw_protocol_treasury` preserving rent-exempt minimum (isolated from unsweepable `lp_holder_pool_vault`), true on-chain 2-step `pending_authority` transfer + 72h timelock `PendingConfigUpdate` queue/execute/cancel across both `grave-vault` and `grave-scanner` (`GOV-001` retired; `emergency_pause` stays immediate; 210B/252B footprints preserved), and Mainnet program-level threshold floors (`GY-M1-SPEC-001` §9); error codes `6035..=6037` and `7031..=7033` added, `7014` now live | **`OD-4` `OWNER-RESOLVED` (Option A)**; `GOV-001` retired; `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, zero Pyth integration, and no Mainnet authorization preserved; `sdk/src/` + `salvor-bots` wire sync queued for Phase 2 |

---

## DR-001 — NS-1: deployer key custody resolved — dead key; path B (fresh devnet deployment) — 2026-10-25

**Decision.** The devnet deployer keypair is **not recoverable**. The
custody answer demanded by the baseline report's NS-1 ("key recoverable:
yes/no") is **NO**. Consequently the baseline's path A (NS-3,
upgrade-in-place under key recovery) is closed, and path B (NS-2, fresh
devnet deployment with new program keypairs) is the selected and sole
remediation path.

**Custody answer:** `recoverable = no`.

**Evidence basis.**

1. `docs/OPS.md` §7 (custody note): "deployer keys were throwaways, wiped
   per custody policy." This is the project's own operational record and
   the primary evidence.
2. `docs/DEVNET.md` (key custody note): the devnet keypairs "are
   throwaways. They live OUTSIDE the repository … NEVER reuse them for
   mainnet" — consistent with a custody policy that treats devnet keys as
   disposable.
3. `docs/BASELINE_REPORT.md` §1.4/§6 on-chain verification: a single key
   (`GCCuhCXd…68yk`) is simultaneously upgrade authority, config authority,
   and both oracle authorities; the report judged the custody claim
   "consistent with evidence" (frozen ~5.97 SOL balance, zero program
   upgrades since deploy, config init-once semantics that even a recovered
   *different* key cannot undo).

Because the three sources agree and the owner has directed execution of
the NS-1 work item as framed by this session (2026-10-25: "Proceed to
NS-1"), the long-standing "unknown" is hereby resolved on the written
record. No attempt is made to contact, reconstruct, or brute-force any
key material — the decision is administrative, not a recovery exercise.

**Consequences.**

1. **B1 reclassified**: Critical / "unknown" → **resolved (dead key
   confirmed)**. B2's upgrade-in-place resolution branch is closed; B2 is
   resolved exclusively by fresh deployment (NS-2).
2. **Path B selected (NS-2)**: generate fresh scanner / vault / deployer
   keypairs (custody handoff outside git), fund the deployer ≥ 6 SOL,
   `scripts/devnet/deploy_devnet.sh`, `protocol_admin.mjs init-all`, run
   both drills, and sync every program-ID reference (list below).
3. **The current deployment becomes a frozen static reference.** Programs
   `5JiCVxES6RYcrFGnFkqKyDmr7fc3EkYaSCbfgJq7zvNF` (GraveScanner) and
   `HUyoG5vUmYZJDjdBCxRLLAfm98vEXh63WL3pLARox3v6` (GraveVault), deployed
   2026-10-09 at slots 508888241/508888318, are retained untouched as
   permanent, verifiable proof of the Phase 11 drill and the spec-default
   configs. Their transaction signatures stay recorded in `docs/DEVNET.md`
   (moved to a historical-record section). Nothing is closed, drained, or
   otherwise mutated on-chain — the old deployment is documentation
   evidence, not an active system.
4. **Active-code ID surface (KEYS-003-style sync, devnet edition):**
   `declare_id!` ×2 (`programs/grave-scanner/src/lib.rs`,
   `programs/grave-vault/src/lib.rs`), `Anchor.toml` `[programs.*]`,
   `scripts/devnet/deploy_devnet.sh` expected IDs,
   `scripts/devnet/protocol_admin.mjs` constants, SDK constants in
   `sdk/src/client.ts` (single source of truth, byte-equal mirrored into
   `salvor-bots/src`), `indexer/src/config.ts`, `ops/src/config.ts`,
   `console` (`data.ts`), and the pinned PDA vectors in tests
   (`sdk/test/pdas.test.ts`, `adversary/test/replay.adversary.test.ts`,
   `ops/test/*`, six `grave-vault` fork suites). Old IDs must remain only
   as historical/appendix mentions in active code paths
   (NS-2 acceptance check).
5. **No protocol change.** This decision alters key material and deployed
   addresses only. Wire formats, instruction layouts, PDA seeds, economics
   constants, and all behavioral code are untouched; the fresh deployment
   runs the current `main` ELFs built by the CI-pinned toolchain.

**Verification hook.** NS-2 acceptance criteria (baseline §7) apply
unchanged: both configs decode at spec defaults, both drills pass
(pause → intruder-reject → unpause), `getProgramAccounts` shows exactly 2
program-owned accounts, zero references to the old IDs remain in active
code paths, and `docs/DEVNET.md` carries the new signature table with
correct UTC dates.

---

## DR-002 — NS-2 authority key lost; NS-3 fresh deployment (owner-held keys, owner-executed) — 2026-11-03

**Decision.** The NS-2 (DR-001 refresh) authority keypairs were lost
with the recorded 2026-10-26 operator-workspace reset; the shared
authority key (`AsB5uPtT7S6FB9G7nGp58nWA8iPFaH3bDuj49ss1EWXa`) is
**permanently unrecoverable**. That one key held every privileged role
of the NS-2 deployment — ProgramData upgrade authority for both
programs, ProtocolConfig authority for both, and both scanner oracle
signers (role verification: `docs/LEGACY_DEPLOYMENTS.md` §2–§3) — so
no authority-dependent action on NS-2 can be signed anymore. The NS-2
programs remain deployed on devnet and are preserved untouched as a
historical record; they are not the active deployment target. The next
supported devnet deployment will be **NS-3**, using fresh program IDs
and owner-controlled keypairs. The redeployment will be executed
manually by the owner with their own assistant, one verified step at a
time; agents may assist with preparation and verification but must not
handle private keys or independently execute deployment transactions.

**Custody answer:** `recoverable = no` (owner-side search 2026-11-03:
empty; closes decision D1 → branch (b)).

**Evidence basis.**

1. Forensic report 2026-11-03
   (`GraveYield_DR-001_Keypair_Custody_Forensics_2026-11-03`, owner's
   copy): keypairs minted 2026-10-25 in the operator-workspace custody
   directory, consumed by the deployment + drills, destroyed by the
   recorded 2026-10-26 workspace reset; export to owner recorded as
   "unverified"; zero keypair files ever committed to any repository.
2. Read-only RPC verification 2026-11-03: all four accounts live;
   authority embedding unchanged since the deploy slots
   (`docs/LEGACY_DEPLOYMENTS.md` §3).
3. Owner confirmation 2026-11-03: no custody keypairs found in any
   handed-over artifact or personal storage.

**Consequences.**

1. `docs/LEGACY_DEPLOYMENTS.md` is the canonical historical record for
   NS-1 and NS-2 (lineage, full addresses, on-chain state,
   legacy-vs-active guidance).
2. `docs/DEVNET.md` carries a supersession notice; its body below the
   notice is the preserved NS-2 execution record.
3. The active-code ID surface (DR-001 consequence 4 catalogue) keeps the
   NS-2 IDs until the owner-approved NS-3 sync; those constants are
   inert legacy references in the meantime. Development and testing
   continue against localnet until NS-3 is deployed.
4. A Redeployment Readiness Report (2026-11-03, owner's copy) lists the
   prerequisites and verification steps for NS-3.

**Verification hook.** NS-3 acceptance mirrors NS-2's (baseline §7):
both configs decode at spec defaults on the NEW IDs, both drills pass,
zero references to the NS-2 IDs remain in active code paths (legacy
mentions allowed only in `docs/LEGACY_DEPLOYMENTS.md`,
`docs/DECISIONS.md`, the historical sections of `docs/DEVNET.md`, and
historical evidence artifacts), and `docs/DEVNET.md` carries the new
signature table with correct UTC dates.

---

## DR-003 — M1 owner decision package and execution-spec authorization — 2026-11-19

**Owner decision bundle:** `GY-M1-ODR-001`
**Related cluster ruling:** `GY-M1-CR-001`
**Approval:** Owner approved all ten decision items on 2026-11-19 with no amendments.

**Decision.** The owner approves:
1. D-04-A: voluntary OTC acquisition from consenting LP holders.
2. D-04-B: P2 Salvor operational renunciation of its LP-holder claim; direct 40% Salvor allocation remains.
3. D-04-C: mandatory per-pool acquisition and restitution register.
4. D-04-D: owner approval, independent review, and published exclusion ledger for sink declarations.
5. D-05: ratify `GY-OPS-RB-05` and Q-04 with protocol-wide scope and best-effort limitations.
6. D-09: canonical `grave-indexer` → protocol evaluation/queue → Salvor execution architecture; wire Q-05.
7. D-16 and G-18b: record as unavailable, with no operative M1 effect until original definitions are recovered.
8. D-02: documented governance-trust posture for M1; program-level threshold floors and multisig/timelock controls are required before Mainnet.
9. KEYS: owner-controlled dedicated local-fork keys, separate deployment and oracle identities, and no Mainnet key reuse.
10. D-06: ratify P1–P7 and define “match” as snapshot-time ownership.

The complete terms, limitations, and evidence requirements are in [`decisions/GY-M1-OWNER-DECISIONS-001.md`](decisions/GY-M1-OWNER-DECISIONS-001.md).

**Cluster ruling.** `GY-M1-CR-001` selects a local Solana Mainnet-fork validator with genuine Mainnet fixtures, actual elapsed time, actual local-validator epoch transitions, Mainnet-compatible Jupiter integration confined to the fork, and dedicated fork keys. It amends the D-03 execution environment and D-08 cluster wording. It does not prove Jupiter compatibility or authorize key generation, deployment, or transactions.

**D-01 and D-08 formalization.** The M1 sourcing predicate requires exactly one WSOL side, with WSOL as Raydium `pc_mint` / quote side; C3 remains 500,000,000 raw quote-side units. This is an M1 sourcing restriction only. The owner-approved 15-stage lifecycle supersedes the older roadmap scope-freeze definition in substance. M1 completion is not Mainnet readiness. Synthetic/backdated eligibility evidence remains prohibited.

**D-02 transparency.** The six eligibility criteria remain unchanged. The current program does not enforce lower bounds for C1/C3/C4 and permits C2=0 within its upper bound. The no-relaxation posture is a governance trust assumption for M1, not a bytecode guarantee. Program-level floors and multisig/timelock controls are pre-Mainnet requirements.

**D-04 P2 enforcement boundary.** P2 is operational renunciation. The Salvor-controlled leaf remains in the distribution and is not claimed; its amount is not redistributed. Current claim code does not enforce this rule. A project-wallet watchlist and monitoring are required. Sink declarations require owner approval, independent review, and a published per-pool exclusion ledger. Unsupported nonzero exclusions fail closed until the live Rust producer/CLI path supports them.

**D-05 limitation.** Q-04 is protocol-wide. Confirmed non-UNCX locks and unknown custodians disqualify. Only UNCX is verified in-repository at ratification; other candidate lockers require independent program/layout validation before reliance. Mandatory wording: “Best-effort screening against a ratified inventory — not universal detection.”

**D-06 trust boundary.** P1–P7 are ratified as an M1 operational procedure. Holder-level re-enumeration, drift invalidation, and atomic binding are not implemented at the assessed baseline. The specification must not claim cryptographic holder-level guarantees.

**D-09 and Q-05.** `grave-indexer` is canonical for discovery and C1 evidence; protocol handles candidate evaluation, scoring, queueing, and submission scheduling; GraveScanner is the on-chain eligibility authority; GraveVault is settlement; SDK is canonical for wire/PDA/instruction construction; Salvor bots consume one designated path; `ops/` supervises. Q-05 is resolved by wiring this canonical path. D-09 is distinct from the in-spec launch-price D9.

**D-16 / G-18b.** Both identifiers are recorded as `UNAVAILABLE — original owner definition not supplied`. No meaning is inferred and neither has operative M1 effect until original definitions are recovered and explicitly adopted. This does not retire G-18 / ORACLE-003.

**Key custody.** M1 uses dedicated owner-controlled local-fork keys, separate deployment and oracle identities, no Mainnet key reuse, and no repository storage of key material. The exact custodian/storage/rotation/funded-payer record remains an execution prerequisite. No key generation or transfer is authorized here.

**Authorization.** The owner authorizes preparation and commitment of the M1 execution specification and associated governance/operations documentation. This is documentation authorization only. It does not authorize code implementation, broad refactoring, key generation or transfer, deployment, program upgrades, live transactions, pool operations, real-user funds, or Mainnet production activity.

**Verification and remaining gates.** M1 execution remains gated by the engineering and operational prerequisites in `docs/M1_EXECUTION_SPEC.md`, including the SlotHashes fix and regression test, D-01 sourcing predicate, canonical indexer wiring, Rust snapshotter sole-producer wiring, independent snapshot validation, sink CLI support, Jupiter fork validation, cluster plumbing, P2 no-claim monitoring, locker-screening execution, and oracle custody/funded-payer records. OWN-13 remains open. OWN-14 remains open beyond the key-custody policy stated above.

---

## DR-004 — Approved C2 oracle decision and Pyth Testnet engineering workstream — 2026-12-08

**Decision record:** [`decisions/GY-D5-TRACK-B-002.md`](decisions/GY-D5-TRACK-B-002.md)
**Testnet design plan:** [`testnet/GY-TN-PYTH-001.md`](testnet/GY-TN-PYTH-001.md)
**Testnet readiness matrix:** [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md)

**Decision.** The owner explicitly approves:
1. **ORACLE-001 remains the current C2 mechanism.** On-chain Criterion 2 continues to use protocol-configured 168-byte Ed25519 launch-price attestations (`ProtocolConfig.launch_price_oracle`, `record_launch_price`, init-once `LaunchPrice` PDA), with the launch-price baseline defined as the pool's quote-per-base reserve ratio immediately before its first successful swap and a collapse threshold of at least 9,900 basis points (99%).
2. **Zero Pyth dependency in the current implementation.** Pyth does not replace ORACLE-001 today, and historical v3.0/Whitepaper descriptions of Pyth as an active C2 dependency remain superseded.
3. **Pyth approved as a planned Testnet-phase engineering workstream.** Detailed technical architecture and role (reference/comparison source, additional validation source, or proposed future alternative) remain **OPEN** (`PYTH-OD-1` through `PYTH-OD-4`) pending Testnet evaluation and separate owner decisions. Any future change to the current on-chain C2 mechanism requires a separate owner-approved specification amendment.
4. **D5-first sequencing preserved (`TN-D-6 = Option 2`).** This decision does not close any D5 gate (`0 of 9` currently passed) and does not authorize public Testnet RPC queries (`Category B-RO` / `TN-D-1`), Testnet deployment/initialization/transactions (`Category B-SC`), D5 producer dispatch (`OD-5`), publication (`OD-6`), acceptance (`OD-7`), or `D-1-FISHIN-RO-001`.
5. **Record-ID hygiene (proposed):** Historical PR #135 (`docs/ops/d5-run-preparation/provider-independence-attestation-DRAFT.md:3`) also carries `GY-D5-TRACK-B-002`; this register retains `GY-D5-TRACK-B-002` for the C2/Pyth decision (matching Roadmap v1.5.1 §4.8/§11 and PR #134) and proposes re-numbering the BL-02 draft to `GY-D5-TRACK-B-003` upon owner sign-off.

---

## DR-005 — Consolidated D5 owner-settled decisions (OD-1, OD-2, C2/Pyth, and D5-first Testnet sequencing) — 2026-12-09

**Detailed decision record:** [`decisions/GY-D5-OWNER-DECISIONS-001.md`](decisions/GY-D5-OWNER-DECISIONS-001.md)
**Related preserved records:** [`decisions/GY-D5-AGENT-REVIEW-001.md`](decisions/GY-D5-AGENT-REVIEW-001.md), [`ops/d5-run-preparation/rpc-provider-allocation.md`](ops/d5-run-preparation/rpc-provider-allocation.md) (`GY-D5-TRACK-B-001`), [`decisions/GY-D5-TRACK-B-002.md`](decisions/GY-D5-TRACK-B-002.md) (`DR-004`), [`testnet/GY-TN-PYTH-001.md`](testnet/GY-TN-PYTH-001.md), [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md)

**Decision.** The protocol owner formally records the following settled D5 governance decisions so they do not need to be repeatedly re-established:

1. **OD-1 — Independent D5 reviewer appointed:** **Gemini Neon 4** is appointed as the independent D5 reviewer under [`decisions/GY-D5-AGENT-REVIEW-001.md`](decisions/GY-D5-AGENT-REVIEW-001.md) (rev 2; `reviewer_kind = "independent-agent"`, never represented as a human signature or owner approval). **Qualification and independence evidence remain to be documented** before OD-1/BL-04 is fully evidenced.
2. **OD-1 archive — Evidence retention & backup policy settled:** Primary archive is Google Drive **`GraveYield / D5 / Evidence Archive`**, with a **minimum two-year retention** period, a **SHA-256 manifest** per frozen bundle, **dated run folders**, and a **separate encrypted backup**. **Retention-baseline reconciliation with the existing RB-05 precedent (`certification lifetime + >=2 years`) and operational verification remain open.**
3. **OD-2 — RPC provider selection settled:** **Helius** is selected for the Rust `grave-snapshotter` producer (`SNAPSHOTTER_RPC_URL`) and **Alchemy** is selected for independent revalidation (`GY_REVALIDATION_RPC_URL`), reaffirming `GY-D5-TRACK-B-001`. **Provider-infrastructure independence (`BL-02`) and all five required `RC-0` secret placements (`SNAPSHOTTER_RPC_URL` in both `graveyield-protocol` and `grave-indexer`, plus `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN`, and `GY_CLAIMS_GITHUB_TOKEN` in `grave-indexer`) remain unverified** (fail-closed presence gates only; no credential readback).
4. **C2 — `ORACLE-001` remains current; Pyth is a planned Testnet workstream:** Reaffirms `DR-004` / `GY-D5-TRACK-B-002`: `ORACLE-001` (168-byte Ed25519 first-swap launch-price attestation, >=9,900 bps collapse) remains the current C2 mechanism, and **Pyth is a planned Testnet engineering workstream, not a current C2 dependency** (`PYTH-OD-1` through `PYTH-OD-4` remain open in `GY-TN-PYTH-001`).
5. **Testnet sequencing — D5 operational acceptance first, then Testnet:** Reaffirms `TN-D-6 = Option 2`: D5 operational acceptance (`OD-7`) precedes public Testnet work, and **Testnet is not skipped**.

**Historical record preservation.** All existing decision IDs and historical records (`DR-001`–`DR-004`, `GY-D5-AGENT-REVIEW-001`, `GY-D5-TRACK-B-001`, `GY-D5-TRACK-B-002`, and PR #135) are preserved untouched. `GY-D5-TRACK-B-002` is not silently renumbered; the pre-existing ID collision flagged in `DR-004` remains recorded as-is pending separate owner sign-off.

**Explicit non-authorization and gate status.** Documenting these decisions is strictly Category A governance work. It does **not** close any D5 operational acceptance gate (`0 of 9` currently passed) and does **not** authorize public RPC activity (Mainnet or Testnet, including `Category B-RO` / `TN-D-1` and `D-1-FISHIN-RO-001`), program deployment or initialization, on-chain transactions (`Category B-SC`), D5 producer dispatch (`OD-5`), exact-byte immutable publication (`OD-6`), or final D5 operational acceptance (`OD-7`). Those actions retain their separate explicit authorization gates.

---

## DR-006 — Updated D5 owner decisions (Gemini Agent reviewer appointment, stricter retention rule, FISHIN/WSOL candidate, finalized commitment, and GitHub/secret preparation direction) — 2026-12-10

**Detailed decision record:** [`decisions/GY-D5-OWNER-DECISIONS-001.md`](decisions/GY-D5-OWNER-DECISIONS-001.md) (§5 addendum; historical `DR-005` / PR #144 record preserved untouched in §§1–4)
**Related preserved records:** [`decisions/GY-D5-AGENT-REVIEW-001.md`](decisions/GY-D5-AGENT-REVIEW-001.md), [`ops/d5-run-preparation/rpc-provider-allocation.md`](ops/d5-run-preparation/rpc-provider-allocation.md) (`GY-D5-TRACK-B-001`), [`ops/d5-run-preparation/run-day-checklist.md`](ops/d5-run-preparation/run-day-checklist.md), [`ops/GY-OPS-RB-05.md`](ops/GY-OPS-RB-05.md), [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md)

**Decision.** On 2026-12-10, the protocol owner explicitly approved the following D5 governance updates:

1. **OD-1 — Independent D5 reviewer (`OWNER APPROVED` / `SELECTED`; evidence & review `UNVERIFIED`):** **Gemini Agent** supersedes **Neon 4** (recorded as Gemini Neon 4 in `DR-005` / PR #144 on 2026-12-09) as the current owner-designated independent D5 reviewer. Neon 4's historical appointment is preserved in the record. The review requires a fresh review context, read-only access to the frozen evidence bundle, separation from the producer and evidence-preparation process, and a structured written review identifying passed, failed, and unverified requirements per `GY-D5-AGENT-REVIEW-001.md` (rev 2), with the review attestation explicitly capturing `agent_identity`, exact `agent_model_version`, fresh `reviewer_invocation_identity`, `review_procedure` (name, version, and digest), and reviewed evidence bundle and artifact digests. The reviewer cannot approve D5 on the owner's behalf. Qualification evidence, independence evidence, and the review itself remain **UNVERIFIED**.
2. **OD-1 (Evidence retention) (`OWNER APPROVED`; operational setup `UNVERIFIED`):** Adopts the stricter retention rule — **retain D5 certification evidence for the certification lifetime plus at least two additional years** — resolving the retention-baseline reconciliation left open in `DR-005` in favor of `GY-OPS-RB-05.md`. Preserves the existing archive arrangements: primary archive `GraveYield / D5 / Evidence Archive` in the owner's Google Drive, SHA-256 manifest per frozen evidence bundle, dated run folders, and a separate encrypted backup. Archive configuration and backup verification remain **UNVERIFIED**.
3. **OD-2 — RPC provider allocation (`OWNER APPROVED` / `SELECTED`; infrastructure independence `UNVERIFIED`):** Retains the existing allocation — **Helius** as snapshot producer (`SNAPSHOTTER_RPC_URL`) and **Alchemy** as independent RPC revalidator (`GY_REVALIDATION_RPC_URL`) — without reopening provider selection or proposing a switch or plan upgrade. Explicitly records that Helius and Alchemy are separate competing providers, but underlying infrastructure independence has not yet been established, shared upstream infrastructure or dependencies have not been ruled out, and competition alone does not prove infrastructure independence (`BL-02` remains **UNVERIFIED**).
4. **OD-3 — FISHIN/WSOL pool accounting (`OWNER APPROVED` / `SELECTED`; accounting & ledger `UNVERIFIED`):** Records **FISHIN/WSOL** as the settled initial salvage candidate. Next accounting work must identify and reconcile every LP-token holding account, raw LP-token balance, controlling authority or program, custody classification, any burn/locker/protocol-controlled/treasury-related/other exclusion classification, and supporting evidence to produce an independently reviewable per-pool `gy.sink-ledger.v1` (or an explicitly documented empty ledger with supporting evidence if no qualifying exclusion accounts exist). LP-holder inventory, custody investigation, and exclusion ledger remain **UNVERIFIED**; public Mainnet RPC investigation remains **BLOCKED** pending separate authorization.
5. **OD-4 — Production snapshot commitment (`OWNER APPROVED` / `SELECTED`; run parameters `UNVERIFIED`; dispatch `BLOCKED`):** Approves **`finalized`** as the commitment level for the D5 production snapshot. Exact pool, AMM program, LP mint, token program, and other run parameters must still be verified and documented before any producer dispatch; approval of the commitment level does not authorize executing the snapshot (`OD-5` remains **BLOCKED**).
6. **GitHub controls (`OD-8`) and secret requirements (`RC-0`) (`OWNER APPROVED` preparation direction; posture & secrets `UNVERIFIED`):** Verify effective GitHub ruleset and branch-protection posture without modifying repository rulesets without separate authorization; reconcile actual workflow secret requirements against live workflow definitions before provisioning secrets; use fail-closed secret-presence checks only; never read back, display, log, or commit secret values. Preserves the known `GY_CLAIMS_GITHUB_TOKEN` discrepancy (`run-day-checklist.md` rev 3) until live workflow requirements are reconciled and prohibits provisioning an unnecessary secret based solely on an outdated checklist.

**Historical record preservation.** All historical records (`DR-001`–`DR-005`, PR #144, Neon 4's 2026-12-09 appointment, `GY-D5-AGENT-REVIEW-001`, `GY-D5-TRACK-B-001`, `GY-D5-TRACK-B-002`, and PR #135) are preserved intact. No protocol behavior, program code, economic allocation (`40% / 40% / 20%`), eligibility criteria (`C1`–`C6`), or holder rights are altered.

**Explicit non-authorization and gate status.** This record is strictly Category A documentation. D5 remains at **`0 of 9` gates fully passed** (`0` Verified / `6` Partially verified / `2` Not verified / `1` Not verified/Blocked). This decision grants **no operational authorization** and does **not** authorize public Mainnet or Testnet RPC activity, producer workflow dispatch (`OD-5`), claims artifact publication (`OD-6`), final D5 acceptance (`OD-7`), deployment/initialization/transactions/salvage, treasury transfers or wallet operations, secret provisioning or credential changes, GitHub ruleset changes, or FISHIN/WSOL holder investigation using public Mainnet RPC.

---

## DR-007 — OD-4: D5 production parameters fixed — 2026-12-11

**Detailed decision record:** [`decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md)
**Related preserved records:** [`decisions/GY-D5-OWNER-DECISIONS-001.md`](decisions/GY-D5-OWNER-DECISIONS-001.md) (`DR-006` §5.5 `finalized` commitment approval), [`ops/d5-run-preparation/run-day-checklist.md`](ops/d5-run-preparation/run-day-checklist.md) (`RC-0.6`), [`ops/d5-run-preparation/rpc-provider-allocation.md`](ops/d5-run-preparation/rpc-provider-allocation.md) (`GY-D5-TRACK-B-001`), [`assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) (`BL-07`, `OD-4`, `B-5`)

**Decision.** On 2026-12-11, the protocol owner fixed the complete set of governed `OD-4` production parameters for the future, separately authorized genuine D5 producer run (`claims-snapshot.yml` on `main`):

- **Cluster:** Solana Mainnet-Beta *(owner-selected target cluster only, not runtime-enforced by an in-code genesis-hash pin; endpoint cluster identity must be independently established before any separately authorized run, and an explicit genesis-hash pin remains a separate owner decision per `GY-D5-TRACK-B-001` §4.1 / §6)*
- **Pool:** `B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`
- **AMM program:** `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`
- **Base mint:** `CwoUyDERehjuMVuPQdWFLrYKXahFWDxeoJC2gxNjtW1Z`
- **Quote mint:** `So11111111111111111111111111111111111111112`
- **LP mint:** `CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB`
- **Token program:** Classic SPL Token (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`)
- **Commitment level:** `finalized` (citing explicit owner approval recorded on 2026-12-10 in `DR-006` / `GY-D5-OWNER-DECISIONS-001.md` §5.5)
- **Producer / independent revalidator allocation:** Helius (`SNAPSHOTTER_RPC_URL`) / Alchemy (`GY_REVALIDATION_RPC_URL`) — provider selection only; infrastructure independence (`OD-2` / `BL-02`) remains `OPEN / UNVERIFIED`
- **Dispatch branch:** `main` (`refs/heads/main`)

**Governance & non-authorization boundary.** These values must be copied verbatim into `claims-snapshot.yml` inputs when a future run is separately authorized, and changing any governed parameter requires a new or amended owner decision prior to dispatch. Owner approval of parameter values fixes the governed run inputs only; it is **not** independent verification of live pool state, satisfies **0 of 9** D5 operational acceptance gates, leaves `OD-1`–`OD-3`, `OD-5`–`OD-8`, `RC-0.3`, and `RC-0.7` (`BL-06`) open, and grants **no authorization** for public RPC calls, workflow dispatch (`OD-5`), revalidation, publication (`OD-6`), acceptance (`OD-7`), deployment, transactions, or secret handling.

---

## DR-008 — OD-2: Owner acceptance of provider infrastructure residual risk — 2026-12-11

**Detailed decision record:** [`decisions/GY-D5-OD2-RESOLUTION-001.md`](decisions/GY-D5-OD2-RESOLUTION-001.md)
**Related preserved records:** [`decisions/GY-D5-OWNER-DECISIONS-001.md`](decisions/GY-D5-OWNER-DECISIONS-001.md) (§7 addendum; historical §§1–6 preserved untouched), [`ops/d5-run-preparation/track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md`](ops/d5-run-preparation/track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md), [`ops/d5-run-preparation/rpc-provider-allocation.md`](ops/d5-run-preparation/rpc-provider-allocation.md), [`ops/d5-run-preparation/run-day-checklist.md`](ops/d5-run-preparation/run-day-checklist.md) (`RC-0.2`, `RC-0.3`), [`assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md), [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md)

**Decision.** On 2026-12-11, the protocol owner explicitly resolved **`OD-2`** by accepting the residual risk that **Helius** (`SNAPSHOTTER_RPC_URL` in `graveyield-protocol` and `grave-indexer`) and **Alchemy** (`GY_REVALIDATION_RPC_URL` in `grave-indexer`) may share underlying infrastructure or upstream dependencies. The existing provider allocation is reaffirmed with **no** provider replacement, plan upgrade, endpoint change, or credential rotation authorized.

**Owner acknowledgments and waiver.** The owner explicitly acknowledges that different provider identities and distinct hostnames do not prove different underlying infrastructure, that shared upstream infrastructure or subcontractor dependencies may exist, and that neither hostname-level endpoint-independence checks (`assertRevalidationEndpointIndependence` / `revalidationEndpointIdentityKey`, `rc03-secret-preflight`) nor mandatory Alchemy revalidation proves infrastructure independence. Written provider-infrastructure attestations and an independent assessment of underlying provider infrastructure independence are **waived as prerequisites for `OD-2` acceptance** under the current D5 profile, enacting a narrow owner-approved amendment superseding only those `OD-2` / `BL-02` attestation prerequisites for Roadmap v1.4 §5.2 Gate 3 without rewriting Roadmap v1.4 or fabricating Roadmap v1.5.1.

**Mandatory status distinctions:** `OD-2` is **`OWNER-RESOLVED`** (residual infrastructure-dependency risk accepted); `BL-02` is **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**; provider infrastructure independence remains **`UNVERIFIED`**; provider attestations and independent infrastructure assessment are **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**; and `D5` operational acceptance remains **`OPEN`** at **`0/9`** gates.

**Mandatory controls & non-authorization.** All six controls in `GY-D5-OD2-RESOLUTION-001.md` §3 apply (hostname-level independence enforcement, mandatory Alchemy revalidation, secret hygiene, explicit `UNVERIFIED` non-misrepresentation, change-control re-evaluation triggers, and preserved non-authorization for public RPC, `OD-5`, `OD-6`, `OD-7`, and all other gates).
---

## DR-009 — OD-1: Owner evaluation and closure of independent agent reviewer qualification — 2026-12-16

**Detailed decision record:** [`decisions/GY-D5-OD1-CLOSURE-001.md`](decisions/GY-D5-OD1-CLOSURE-001.md)
**Related preserved records:** [`decisions/GY-D5-AGENT-REVIEW-001.md`](decisions/GY-D5-AGENT-REVIEW-001.md) (rev 2), [`decisions/GY-D5-OWNER-DECISIONS-001.md`](decisions/GY-D5-OWNER-DECISIONS-001.md) (`DR-006` §5.1–§5.2), [`ops/d5-run-preparation/track-b/OD-1/od1-reviewer-qualification-record.md`](ops/d5-run-preparation/track-b/OD-1/od1-reviewer-qualification-record.md), [`ops/d5-run-preparation/track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md`](ops/d5-run-preparation/track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md), [`ops/d5-run-preparation/run-day-checklist.md`](ops/d5-run-preparation/run-day-checklist.md) (`RC-0.1`), [`assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) (`BL-04`, `OD-1`, `B-1`, Gate 9)

**Decision.** On 2026-12-16, the protocol owner (`sethoshi18`) evaluated the committed Track B `OD-1` qualification dossier (`GY-D5-TRACK-B-OD1-2026-12-10`, including the non-production fresh-context exercise passing `119/119` schema checks and detecting `2/2` planted discrepancies) and formally closed **`OD-1` (`B-1` / `BL-04` / `RC-0.1`)** for **Gemini Agent** under the current D5 operational acceptance profile.

**Mandatory status distinctions & controls:** `OD-1` (`B-1` / `RC-0.1`) and `BL-04` are **`OWNER-CLOSED`** for Phase 0 scheduling; `GraveYield / D5 / Evidence Archive` (Google Drive, Viewer-only sharing for reviewer, retention ≥ certification lifetime + 2 years) and its separate encrypted backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**; Gate 9 remains **`NOT DEMONSTRATED`** until a genuine D5 evidence bundle exists and is independently reviewed; and D5 operational acceptance remains **`OPEN`** at **`0/9`** gates. All four Gate 9 operating controls in `GY-D5-OD1-CLOSURE-001.md` §2 are binding (external `agent_model_version` recording, fresh memory-isolated invocation, pre-Gate-9 archive/backup verification + post-review `evidence_bundle_digest_sha256` immutability check, and normative `GY-D5-AGENT-REVIEW-001` rev 2 §5 attestation). Zero operational authorization is granted.

---

## DR-010 — OD-3: Owner approval and independent-agent review of governed FISHIN/WSOL `gy.sink-ledger.v1` — 2026-12-16

**Detailed decision record:** [`decisions/GY-D5-OD3-SINK-LEDGER-001.md`](decisions/GY-D5-OD3-SINK-LEDGER-001.md)
**Related preserved records:** [`ops/d5-run-preparation/track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`](ops/d5-run-preparation/track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json) (`297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`), [`ops/d5-run-preparation/track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md`](ops/d5-run-preparation/track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md), [`decisions/GY-M1-OWNER-DECISIONS-001.md`](decisions/GY-M1-OWNER-DECISIONS-001.md) (§5.4 `D-04-D`), [`decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md) (`DR-007`), [`ops/d5-run-preparation/run-day-checklist.md`](ops/d5-run-preparation/run-day-checklist.md) (`RC-0.5`)

**Decision.** On 2026-12-16, protocol owner `sethoshi18` approved the explicit-empty governed sink ledger `gy-sink-ledger-fishin-wsol-2026-12-16-v1` (`entries: []`, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`) under `D-04-D` for FISHIN/WSOL (`B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`) following offline Ed25519/ATA reconciliation of all `7` EXT-01 LP accounts (`5812953404769` raw LP tokens, finalized slot `482034599`), owner-executed finalized `getMultipleAccounts` confirming all `7/7` owners are System Program EOAs (slot `482097268`), owner non-affiliation confirmation, and a fresh-context independent-agent `CONCUR` attestation (**Gemini Agent**, `reviewer_kind: "independent-agent"`).

**Mandatory status distinctions & non-authorization:** `OD-3` (`RC-0.5` / `B-4` / `BL-05`) is **`OWNER-CLOSED`** for Phase 0 scheduling; `RC-0.7` (`BL-06` `GY-OPS-RB-05` locker screening) and `RC-0.8` (`OD-5` dispatch authorization) remain open; `GY_CLAIMS_ACTIONABILITY_GATE=OFF`; and D5 operational acceptance remains **`OPEN`** at **`0/9`** gates. Zero operational authorization is granted.

---

## DR-011 — OD-5: Owner dispatch authorization for single genuine `claims-snapshot.yml` producer run — 2026-12-16

**Detailed decision record:** [`decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md`](decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md)
**Related preserved records:** [`decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md) (`DR-007`), [`decisions/GY-D5-OD3-SINK-LEDGER-001.md`](decisions/GY-D5-OD3-SINK-LEDGER-001.md) (`DR-010`), [`ops/d5-run-preparation/track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md`](ops/d5-run-preparation/track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md) (`RC-0.7` / `BL-06`), [`ops/d5-run-preparation/run-day-checklist.md`](ops/d5-run-preparation/run-day-checklist.md) (`RC-0.8`)

**Decision.** On 2026-12-16, with all seven pre-dispatch preconditions (`RC-0.1`–`RC-0.7`) closed on `main`, protocol owner `sethoshi18` explicitly authorized **one (1)** genuine read-only dispatch of [`.github/workflows/claims-snapshot.yml`](../.github/workflows/claims-snapshot.yml) (`grave-snapshotter-cli`) on `refs/heads/main` with `DR-007` FISHIN/WSOL parameters (`pool: B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`, `amm: 675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`, `lp_mint: CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB`, `commitment: finalized`) and the exact `297`-byte `DR-010` governed sink ledger (`gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`), plus immediate copy-out (`RC-3.2`–`RC-3.4`) and standalone Alchemy revalidation (`RC-4.1`–`RC-4.3`).

**Mandatory status distinctions & non-authorization:** `OD-5` (`RC-0.8` / `B-6` / `BL-01`) is **`OWNER-AUTHORIZED (SINGLE GENUINE PRODUCER RUN ONLY)`**. `OD-6` (`RC-0.9` / `BL-08` publication), `OD-7` (acceptance), deployment, on-chain transactions, and `GY_CLAIMS_ACTIONABILITY_GATE` activation (remains **`OFF`**) are **NOT** authorized. `OD-2` infrastructure independence remains **`UNVERIFIED`**, `OD-1` Drive archive + backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**, and D5 operational acceptance remains **`OPEN`** at **`0/9`** gates.

---

## DR-012 — OD-7: D5 Operational Acceptance (9/9 `PASS_WITH_QUALIFICATIONS`) — 2026-12-16

**Detailed decision record:** [`decisions/GY-D5-OD7-ACCEPTANCE-001.md`](decisions/GY-D5-OD7-ACCEPTANCE-001.md) (merged via PR #173 `3cbdf0a`)
**Related preserved records:** [`decisions/GY-D5-OD2-RESOLUTION-001.md`](decisions/GY-D5-OD2-RESOLUTION-001.md) (`DR-008`), [`decisions/GY-D5-OD1-CLOSURE-001.md`](decisions/GY-D5-OD1-CLOSURE-001.md) (`DR-009`), [`decisions/GY-D5-OD3-SINK-LEDGER-001.md`](decisions/GY-D5-OD3-SINK-LEDGER-001.md) (`DR-010`), [`decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md`](decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md) (`DR-011`)

**Decision.** On `2026-12-16T17:55:15Z`, protocol owner `sethoshi18` formally accepted D5 Operational Acceptance (`9/9` gates closed, **`PASS_WITH_QUALIFICATIONS`**, `GY_D6_D5_ACCEPTANCE_REF=GY-D5-ACCEPTANCE-2026-12-16-49812064947`), covering Producer Run #2 (`49812064947` on `main` @ `77b83245a15b`, authorized by `DR-011` Amendment 1 / PR #172), Infura independent second-RPC revalidation (`12/12`), immutable `grave-indexer` publication (Run `49854241245`, release `claims-artifact-prod-20261216T170458Z-77b83245a15b`), Gate 8 (`10/10` fail-closed demos), Gate 9 independent review (`CONCUR_WITH_QUALIFICATIONS`), verified `OD-1` Drive + off-device AES-256 archive, and explicit owner disposition of all four Gate 9 qualifications recorded in `GY-D5-OD7-ACCEPTANCE-001.md`.

**Preserved boundaries:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged; `OD-2` provider infrastructure independence (Helius vs. Infura) remains explicitly **`UNVERIFIED`** (`DR-008`); zero Pyth integration (`GY-D5-TRACK-B-002`); and D5 acceptance unblocks M1 Stage 8+ without authorizing Mainnet deployment or claims activation.

---

## DR-013 — M1 Final Owner Acceptance (`M1-RUN-2026-12-23-06`, Path 0A) & §9 Open-Item Dispositions — 2026-12-24

**Detailed decision record:** [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md)
**Related preserved records:** [`decisions/GY-M1-OWNER-DECISIONS-001.md`](decisions/GY-M1-OWNER-DECISIONS-001.md) (`DR-003`), [`decisions/GY-D5-AGENT-REVIEW-001.md`](decisions/GY-D5-AGENT-REVIEW-001.md) (Rev 2), [`../evidence/m1/M1-RUN-2026-12-23-06/07-owner-acceptance/M1_ACCEPTANCE_RECORD.md`](../evidence/m1/M1-RUN-2026-12-23-06/07-owner-acceptance/M1_ACCEPTANCE_RECORD.md), [`../evidence/m1/M1-RUN-2026-12-23-06/06-review/independent-review-report.md`](../evidence/m1/M1-RUN-2026-12-23-06/06-review/independent-review-report.md) (SHA-256 `ead43fa78ebc91c6759f20066eb70cb489ae11184fb28f42df0f19cb8d725d14`), [`../evidence/m1/M1-RUN-2026-12-23-06/06-review/sign-off.md`](../evidence/m1/M1-RUN-2026-12-23-06/06-review/sign-off.md), [`M1_EXECUTION_SPEC.md`](M1_EXECUTION_SPEC.md), [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md)

**Decision.** On `2026-12-24T21:28:06Z`, protocol owner `sethoshi18` formally accepted live 15-stage local Mainnet-fork run **`M1-RUN-2026-12-23-06`** (run baseline `f06c0ac`, PR `#191` / merged `main @ 528d854`, Raydium AMM V4 pool `dreyke`, `bundle_manifest.json` SHA-256 `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4`, `m1_evidence_verifier.mjs` `PASS`, independent review `conv:93d94eafe8adaf9b52878855f45742b1`) under **Roadmap v2.0 Path 0A** (**`PASS_WITH_OWNER_WAIVERS`**, acceptance ref `GY-M1-ACCEPTANCE-2026-12-24-M1-RUN-2026-12-23-06`):

1. **`OD-1` (Explicit Waivers on `DEV-01`..`DEV-05`):** Waives Stage 14 Anchor `init` pre-emption on 5/11 probes & `S14-06` `u64::MAX` double pre-emption (`DEV-01`), local `agave 4.5.1` ELF provenance divergence from `f06c0ac` (`DEV-02`), 35h 44m 44s Stage 6→7 (`689,740` slots) / Stage 6→8 (`690,252` slots) window gap (`DEV-03`), sealed Stage 6 attestation transcription errata (`DEV-04`), and config-skipped Jupiter v6 swap leg (`DEV-05`) strictly for local-fork M1 closeout (without amending `GY-M1-SPEC-001` v1.0.1 or `GY-OPS-RB-05` v1.1.0 per §10), **conditioned on zero-deviation closure in Roadmap v2.0 Phase 4** (audited CI-pinned `solana 3.0.10`/`v0` ELFs, unsalvaged + salvaged negative probes with realistic dust threshold recording real `observedCustomCode` values, in-TTL `GY-OPS-RB-05` R9 screening + zero-errata Stage 6 attestation parity, and live fork-only Jupiter v6 swap CPI).
2. **`OD-2` (`GY-M1-SPEC-001` §9 Dispositions):** Confirms `D-16` and `G-18b` remain `UNAVAILABLE` (zero operative effect until original definitions are supplied); records `GraveYield/graveyield-console` PR `#13` and PR `#14` as `CLOSED UNMERGED / RETIRED` (remaining parity fixes & Console `O7` Jupiter dust-threshold reference carried into Roadmap v2.0 Phase 2 `P2.3`); preserves `G-18`/`ORACLE-003`, `OWN-14`, Mainnet threshold floors + Squads multisig/timelock, and independent external security audit open into Phases 1–5.

**Preserved boundaries (`GY-M1-SPEC-001` §8):** M1 closeout does **not** mean Mainnet readiness, production key readiness, universal locker detection, cryptographic proof of holder-level snapshot invariance, completion of independent security audit, activation of all AMM adapters, or permission to use real user funds or conduct Mainnet production operations. `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged; temporary Vultr VM `gy-m1-fork` is destroyed, Draft PR `#190` is closed, and post-merge M1 credential revocation (`M1_FORK_SSH_KEY`, and `GY_GITHUB_PAT` once no longer needed) closes remaining Phase 0 housekeeping. **Roadmap v2.0 Phase 1** (pre-audit on-chain security hardening) is now unblocked.

---

## DR-014 — OD-3 Option A: Oracle-attested LP-holder snapshot Merkle roots & minimum LP burn floor (`P1.3`, PR `#197`) — 2026-12-25

**Related records:** [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) (`P1.3`, `OD-3`), [`PROTOCOL_SPEC.md`](PROTOCOL_SPEC.md), [`error_codes.md`](error_codes.md) (`7022..=7030`), [`technical-documentation.md`](technical-documentation.md), [`grave-scanner-grave-vault-combined.md`](grave-scanner-grave-vault-combined.md)

**Decision.** On `2026-12-25`, protocol owner `sethoshi18` resolved Roadmap v2.0 Phase 1 Owner Decision **`OD-3`** by selecting **Option A** for **`P1.3 [HIGH]`** (implemented in `GraveYield/graveyield-protocol` PR `#197`, branch `fix/p1-vault-snapshot-attestation`):

1. **Oracle-attested 192-byte `GY_SNAP1` snapshot Merkle root (`programs/grave-vault/src/attestation.rs`):** `grave-vault::salvage_pool` requires an immediately-preceding `ed25519_program` precompile verify instruction signing a fixed **192-byte** domain-separated payload (`"GY_SNAP1" ‖ amm_program_id ‖ pool_address ‖ lp_mint ‖ lp_snapshot_merkle_root ‖ lp_total_supply_at_snapshot ‖ min_lp_burn_amount ‖ issued_slot ‖ slot_hash`) placed at fixed instruction-data offset `128..320` (before variable-length `jupiter_route_data`). Verification enforces the P1.1 non-CPI top-level defense (`vault_ix.program_id == crate::ID` and byte-exact `&vault_ix.data[128..320] == expected_msg`), canonical precompile offsets (`num_signatures == 1`, `pk@16`, `sig@48`, `0xFFFF`), non-zero `snapshot_oracle` pubkey equality (`7025`), non-zero Merkle root and binding checks (`7026`), `0 < issued_slot <= Clock::slot` (`7029`), and exact `SlotHashes` ~512-slot freshness (`7027`/`7028`).
2. **Governance-configurable + attested minimum LP burn floor:** `salvor_lp_amount` must satisfy `salvor_lp_amount >= max(ceil(lp_mint.supply * min_lp_burn_bps / 10_000).max(1), attested_min_lp_burn_amount)` or revert with `InsufficientLpBurn` (`7030`), using overflow-safe `u128` ceiling division. Default `min_lp_burn_bps = 100` (`1.00%`), floor `1` bp (`0.01%`), ceiling `10_000` bps (`100%`).
3. **Zero-break `ProtocolConfig` layout:** `snapshot_oracle: Pubkey` (32 bytes, defaulted to `authority` at `initialize`) and `min_lp_burn_bps: u16` (2 bytes, defaulted to `100`) are carved from `_reserved: [u8; 96]` → `_reserved: [u8; 62]`, preserving the exact **210-byte** (`8 + INIT_SPACE`) account footprint. `update_protocol_config` appends `snapshot_oracle: Option<Pubkey>` and `min_lp_burn_bps: Option<u16>` validated atomically (`7022`). `initialize` rejects `Pubkey::default()` authority (`7022`).
4. **Error codes (`7023..=7030`):** Appends `SnapshotAttestationMissing` (`7023`), `InvalidSnapshotAttestationOffsets` (`7024`), `SnapshotOracleMismatch` (`7025`), `SnapshotAttestationBindingMismatch` (`7026`), `SnapshotAttestationStale` (`7027`), `SnapshotAttestationSlotHashMismatch` (`7028`), `SnapshotAttestationSlotInvalid` (`7029`), and `InsufficientLpBurn` (`7030`); broadens `InvariantViolation` (`7022`).

**Security effect & preserved boundaries.** Closes both permissionless fake-Merkle-root theft (40% LP bucket) and 1-LP-unit griefing while preserving permissionless salvaging. `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged; zero Pyth integration; no Mainnet launch authorization is granted. Off-chain `sdk/src/` and `salvor-bots` wire sync are intentionally omitted from PR `#197` (preserving `sdk-sync-check` parity) and queued for Phase 2.

---

## DR-015 — OD-4 Option A: `protocol_treasury` rent pre-seed & withdrawal, on-chain 2-step authority + 72h timelock (`GOV-001` retired), and Mainnet threshold floors (`P1.7`, PR `#198`) — 2026-12-25

**Related records:** [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) (`P1.7`, `OD-4`), [`PRE_MAINNET_CHECKLIST.md`](PRE_MAINNET_CHECKLIST.md) (`GOV-001` retired), [`PROTOCOL_SPEC.md`](PROTOCOL_SPEC.md) (D2), [`error_codes.md`](error_codes.md) (`6006`, `6035..=6037`, `7007`, `7014`, `7022`, `7031..=7033`), [`architecture/charter-invariants.md`](architecture/charter-invariants.md)

**Decision.** On `2026-12-25`, protocol owner `sethoshi18` resolved Roadmap v2.0 Phase 1 Owner Decision **`OD-4`** by selecting **Option A** for **`P1.7 [MEDIUM]`** (implemented in `GraveYield/graveyield-protocol` PR `#198`, branch `fix/p1-governance-treasury-floors`):

1. **`OBS-04` (`grave-vault::initialize`):** Adds the `protocol_treasury` system PDA (`seeds = [b"protocol_treasury"]`) to `initialize` and transfers the deficit up to the 0-byte rent-exempt minimum (`Rent::get()?.minimum_balance(0)` = `890,880` lamports) from `payer`, preventing dust-share transfers from failing rent-exemption checks on a freshly initialized protocol.
2. **`withdraw_protocol_treasury` (`grave-vault`):** Adds authority-gated withdrawal of accumulated protocol share lamports from `protocol_treasury` to a specified destination, strictly preserving the 0-byte rent-exempt floor (`InsufficientTreasuryBalance`, `7031`; zero-amount rejected with `7022`). `lp_holder_pool_vault` remains unsweepable and strictly isolated from treasury withdrawals.
3. **`GOV-001` retired — on-chain 2-step authority transfer & 72h timelock (`grave-vault` & `grave-scanner`):**
   - **2-step `pending_authority` handover:** Adds `propose_authority` (authority-gated; rejects zero/self; rejects duplicate pending proposal with `AuthorityTransferPending` `7032`/`6036`; sets `eta = now + timelock_seconds`), `accept_authority` (signed by `pending_authority`; requires active proposal `NoPendingAuthorityTransfer` `7033`/`6037` and `now >= eta` or `TimelockNotElapsed` `7014`/`6035`), and `cancel_authority_transfer` (authority-gated; clears pending slot).
   - **72h+ timelocked `PendingConfigUpdate` PDA:** Replaces immediate `update_protocol_config` in both programs with `queue_config_update` (validates bounds + rejects no-ops, records `proposer = cfg.authority` and `eta = now + timelock_seconds`), `execute_config_update` (requires `pending.proposer == cfg.authority` and `now >= pending.eta`, re-validates invariants atomically, closes PDA), and `cancel_config_update` (closes PDA; callable by current authority including after authority handover for cleanup). `emergency_pause` and `invalidate_anchor` remain **immediate** (safety circuit breakers).
   - **Zero-break `ProtocolConfig` layouts:** `grave-vault` stays **210 bytes** (`8 + INIT_SPACE`); `grave-scanner` carves `timelock_seconds: i64` (8 bytes, default 72h, bounds `72h..=30d`) out of `_reserved: [u8; 64]` → `_reserved: [u8; 56]`, preserving the exact **252-byte** footprint.
4. **Mainnet program-level threshold floors (`GY-M1-SPEC-001` §9):** Enforced on-chain in both `initialize` and `queue_config_update`/`execute_config_update`:
   - `grave-scanner`: `inactivity_seconds >= 7_776_000` (90 days), `price_collapse_bps >= 9_900` (99%..100%), `min_tvl_lamports >= 500_000_000` (0.5 SOL), `lp_burn_dust_threshold >= 1_000`, `staleness >= 6` days, `cert_ttl_seconds >= 600` (`6019`), `timelock_seconds` in `72h..=30d` (`6006`), non-zero authority/oracles (`6006`).
   - `grave-vault`: `max_slippage_bps` in `1..=1_000` (`7007`), `timelock_seconds` in `72h..=30d` (`7022`), `protocol_share_bps <= 2_000` (`7005`), `min_lp_burn_bps` in `1..=10_000` (`7022`), non-zero authority/`snapshot_oracle` (`7022`).
5. **Error codes:** Activates `grave-vault` `TimelockNotElapsed` (`7014`, previously reserved); appends `grave-vault` `InsufficientTreasuryBalance` (`7031`), `AuthorityTransferPending` (`7032`), `NoPendingAuthorityTransfer` (`7033`), and `grave-scanner` `TimelockNotElapsed` (`6035`), `AuthorityTransferPending` (`6036`), `NoPendingAuthorityTransfer` (`6037`).

**Security effect & preserved boundaries.** Completes Roadmap v2.0 Phase 1 on-chain security hardening (`P1.1`–`P1.7`). `GOV-001` is retired from `PRE_MAINNET_CHECKLIST.md`; note that *Squads M-of-N multisig custody* of the authority key remains a pre-Mainnet operational gate (Phase 5). `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged; zero Pyth integration; no Mainnet launch authorization is granted. Off-chain `sdk/src/`, `scripts/devnet/protocol_admin.mjs`, and `salvor-bots` wire sync for the new governance/treasury instructions are intentionally omitted from PR `#198` (preserving `sdk-sync-check` parity) and queued for Phase 2.

---

## DR-016 — OD-5 (`P3.3`) Option 1: `ORACLE-001` Sole Mainnet v1.0 C2 Mechanism; Pyth Deferred to v1.1 — 2026-12-26

**Related records:** [`decisions/GY-OD5-PYTH-SCOPE-001.md`](decisions/GY-OD5-PYTH-SCOPE-001.md), [`assessments/OD5_P3_3_Pyth_v1_0_vs_v1_1_Decision_Memo_2026_12_26.md`](assessments/OD5_P3_3_Pyth_v1_0_vs_v1_1_Decision_Memo_2026_12_26.md) (PR `#203`, `b23204a`), [`decisions/GY-D5-TRACK-B-002.md`](decisions/GY-D5-TRACK-B-002.md) (`DR-004`), [`testnet/GY-TN-PYTH-001.md`](testnet/GY-TN-PYTH-001.md), [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) (`P3.3`, `OD-5`)

**Decision.** On `2026-12-26`, protocol owner `sethoshi18` resolved the Pyth v1.0 vs. v1.1 scope sub-item of Roadmap v2.0 Owner Decision **`OD-5`** (**`P3.3`**) by approving **Option 1**:

1. **`ORACLE-001` remains the sole Mainnet v1.0 C2 mechanism.** On-chain Criterion 2 (price collapse from launch) stays on the 168-byte Ed25519 first-swap launch-price attestation (`ProtocolConfig.launch_price_oracle`, init-once `LaunchPrice` PDA, `>= 9,900` bps collapse, live mint-pair re-check) proved across all four repositories in Phase 2.4 (`P2-4-E2E-2026-12-26`).
2. **Zero Pyth dependency in Mainnet v1.0; Pyth formally deferred to v1.1.** No Pyth crates, npm packages, program IDs, feed IDs, `PriceUpdateV2` / Lazer account reads, or off-chain Hermes/Benchmarks dependencies enter Mainnet v1.0. [`testnet/GY-TN-PYTH-001.md`](testnet/GY-TN-PYTH-001.md) (`PYTH-OD-1`–`PYTH-OD-4`, `PYTH-T01`–`PYTH-T12`) is preserved intact as a post-v1.0 (**v1.1**) workstream.
3. **Downstream `P3.2` and `P3.4` boundaries locked:** Active `solana 3.0.10`/`v0` ELF digests (`grave_scanner.so` `11558ca2…`, `grave_vault.so` `1588b5f7…`) stay frozen without Pyth churn; `P3.2` (`ORACLE-003` / `OWN-14`) scopes cleanly to the three Ed25519 oracle domains (`activity_oracle`, `launch_price_oracle`, `snapshot_oracle` / `GY_SNAP1`) with Solana Keychain as the target signing backend and zero-cost engineering/runbook/local-fork rotation drill scope (paid cloud/KMS provisioning deferred to Phase 4/5).

**Preserved boundaries & non-authorization.** Closes `P3.3` (`1 of 4` `OD-5` sub-items) only; D6 operational activation, `OWN-14` custodian/payer sign-off (`P3.2`), and external audit firm/freeze SHA (`P3.4`) remain open under `OD-5`. Residual `ORACLE-001` operator trust is mitigated operationally in `P3.2`. `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged; zero Pyth code is added; nothing authorizes paid provisioning or Testnet/Mainnet launch (`OD-6`).

---

## DR-017 — Phase 4 Zero-Cost Closeout, `DR-013` Waiver Closure (`DEV-01`..`DEV-05`), and Owner Governance Record (`D6-OD-13` & Phase 4 Risk Acceptance) — 2026-12-27

**Status:** `PENDING_OWNER_SIGN_OFF` *(formal Owner approval of `DR-017`, `D6-OD-13` read-only/deferred-activation scope, and Phase 4 zero-cost risk acceptance is confirmed upon Owner merging the Phase 4 closeout PR)*
**Related records:** [`assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md), [`scripts/ops/phase4_zero_deviation_rehearsal.mjs`](../scripts/ops/phase4_zero_deviation_rehearsal.mjs), [`ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md`](ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md) (PR `#212`, `aa7c9ec`), [`security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md`](security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md) (`v1.1.0`), [`assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md`](assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md), [`DECISIONS.md`](DECISIONS.md) (`DR-013`, `DR-016`), [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md)

**Verified Phase 4 Zero-Cost Completion Summary:**

1. **Zero-Cost Deep Internal Pre-Audit (`100% CLOSED`, `27/27` valid findings remediated & merged):** 0 Critical, 0 High, 6 Medium, 16 Low, 5 Info merged across `graveyield-protocol` PR `#208`/`#209` (`3c1a474`), `grave-indexer` PR `#78` (`632f244`), and `salvor-bots` PR `#46` (`5b1f759`), followed by post-pre-audit syncs in `salvor-bots` PR `#47` (`c2c6d73`, `VAULT-03` estimator floor) and `grave-indexer` PR `#79` (`4d4c68b`, `ORAC-09` submodule bump). Paid third-party external audit remains explicitly deferred by Owner (`OD-5`).
2. **Live Local 72h Clock-Warp 3-Key Oracle Rotation Drill (`GY-OPS-ORACLE-003` §7 Gate #1 — `CLOSED`, PR `#212` `aa7c9ec`):** Executed on local `solana-test-validator 3.0.10` against the exact `v1.1.0` CI-pinned `3.0.10`/`v0` ELFs (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`), proving pre-ETA `6035`/`7014` enforcement, post-72h `execute_config_update`, retired-key `6026`/`7025` rejection, and active-key signing across all three oracle domains.
3. **Phase 4 Zero-Deviation Local Mainnet-Fork Rehearsal (`PASS` — Closes ALL `DR-013` Waivers `DEV-01`..`DEV-05`):** Executed via `scripts/ops/phase4_zero_deviation_rehearsal.mjs` on real Mainnet-Beta `FISHIN/WSOL` (`B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`, slot `486410799`) with real Mainnet `raydium_v4.so`, `openbook_market_program.so`, and SBPF v3 `jupiter_v6.so` (hosted on local Agave `4.5.2`) loading the exact CI-pinned `v1.1.0` `3.0.10`/`v0` GraveYield ELFs (`DEV-02`):
   - **Stage 1 (`DEV-03`, `DEV-04`):** Realistic default `jupiter_dust_threshold_lamports = 666,666` + in-TTL `GY-OPS-RB-05` R9 Stage 6 attestation (`certTtlRemainingSec = 3587 < 3600`, `lockerAccountsFound = 0`, `transcriptionErrataCount = 0`).
   - **Stage 2 & Stage 4 (`DEV-05`):** Both standalone `jupiter_rehearsal.mjs --execute` (`1,000,000,000` FISHIN → `95,815` WSOL lamports) and in-salvage `grave_vault::salvage_pool` live Raydium V4 withdraw CPI (`2,929,853,130` lamports WSOL) + live Jupiter v6 swap CPI (`jupiterV6CpiSuccessVerified: true`, `2,774,134,134` lamports converted from FISHIN) passed, settling `5,703,987,264` lamports cleanly 40/40/20 (`2,281,594,905` / `2,281,594,905` / `1,140,797,454`) with live `claim_lp_proceeds` crediting `+226,310,090` net lamports to the 10% LP holder.
   - **Stages 3 & 5 (`DEV-01`):** `11/11` Stage 14 negative matrix scenarios (`S14-01`..`S14-08` unsalvaged; `S14-09`..`S14-11` post-salvage) passed `verifyNegativeMatrixReport` with true on-chain custom error codes (`7003`, `3012`, `6026`, `7013`, `7018`, `7013` under realistic `666,666` dust threshold, `4`/rollback, `GY-OPS-RB-05` R9, `7010`, `0`, `0`) and `zeroMovementVerified: true` on all 11.
4. **D6 Watchlist (`D6-OD-13`) & Phase 4 Risk Acceptance:** Records the completed `P3.1` read-only audit (`0` blocking code gaps, `385 pass / 0 fail`) and passing local-fork drill (`graveyield-console` PR `#36`, Run `51932790528`) as the verified zero-cost baseline, with live production D6 operational activation, paid cloud/Solana Keychain KMS provisioning (`ORACLE-003` Gates #2–#3), and external audit explicitly deferred until Phase 5 funding/authorization.

**Preserved boundaries & non-authorization:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `GY_FLEET_DEPLOY_GATE=OFF` remain unchanged across all committed repositories; zero Pyth integration (`DR-016`); zero paid provisioning; `KEYS-003` Mainnet key ceremony, Squads M-of-N multisig custody, and any Testnet/Mainnet launch remain strictly unauthorized (`OD-6`).

---

## DR-018 — Owner Decision `OD-5B` (`P4.5.2`): Solana Testnet Scope A Authorization (`TN-D-1`, `TN-D-4`, `TN-D-5`, `TN-BSC-GATES`) & Cargo `testnet` Build Strategy — 2026-12-27

**Related records:** [`decisions/GY-TN-SCOPE-A-AUTH-001.md`](decisions/GY-TN-SCOPE-A-AUTH-001.md), [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md), [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) (`P4.5.2`, `OD-5B`), [`scripts/testnet/testnet_identities.mjs`](../scripts/testnet/testnet_identities.mjs), [`scripts/testnet/provenance.manifest.json`](../scripts/testnet/provenance.manifest.json)

**Decision.** On `2026-12-27`, protocol owner `sethoshi18` approved Roadmap v2.1 Phase 4.5 Owner Decision **`OD-5B`** (**`P4.5.2`**), closing all four Solana Testnet Scope A authorization gates and locking the deterministic Testnet build strategy:

1. **`TN-D-1` (Scoped Public Testnet Boundary Exception):** Authorizes public Solana Testnet (`genesisHash = 4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`) strictly for Category `B-RO` verification / Scope C external-program probes and Scope A `B-SC` (deploy + `initialize` of `grave_scanner` and `grave_vault`). Scope B fixture-AMM (`TN-D-2`), Scope C live salvage transactions, Pyth (`DR-016`), paid provisioning, and Mainnet (`OD-6`) remain excluded.
2. **`TN-D-4` (7 Fresh Dedicated Testnet Public Keys — Owner-Generated, Owner-Held Outside Git):**
   - `deployer`: `6pjjhuDBd1SrWSHtqW9gNnzyaYYmDLaq9UivQuqzuU6T`
   - `scannerProgramId`: `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG`
   - `vaultProgramId`: `5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o`
   - `governanceAuthority`: `8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW`
   - `activityOracle`: `EqAY39BwnaiXW5VaFVYusF61nMctkGrpDL8McfpsaPK3`
   - `launchPriceOracle`: `5tx2FsKa43frKYow267TUzkD99KKBuSGmYHWsxyC4ziH`
   - `snapshotOracle`: `BeZZXzomHbk4N8Hdig2ibRwXfXHggkTq4SunfJHYyRGu`
3. **`TN-D-5` (Testnet RPC Endpoint):** Locks Solana's official public Testnet HTTPS RPC (`https://api.testnet.solana.com`; zero cost, no API key required).
4. **`TN-BSC-GATES` (Per-Action Scope A Authorization):** Authorizes `P4.5.3` Action A (deploy deterministic `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` Testnet ELFs) and Action B (`scripts/testnet/initialize_testnet_scope_a.mjs --confirm-testnet-bsc` with `GY_TESTNET_TND1_AUTHORIZED=YES` and `GY_TESTNET_BSC_AUTHORIZED=YES`).
5. **Deterministic Cargo `testnet` Build Strategy:** Adds `testnet = []` (`grave-scanner`) and `testnet = ["grave-scanner/testnet"]` (`grave-vault`) with `#[cfg(feature = "testnet")] include!("testnet_id.rs");`, preserving default NS-3 Devnet ELFs, `Anchor.toml`, and `ns3_sync.test.mjs` untouched.

**Preserved boundaries & non-authorization:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `GY_FLEET_DEPLOY_GATE=OFF` remain locked; zero Pyth (`DR-016`); zero paid provisioning; `KEYS-003` and Mainnet launch (`OD-6`) remain strictly unauthorized.
