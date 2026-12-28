# GraveYield — Engineering & Mainnet Path Roadmap (v2.0)

- **Version:** `2.2` (Active Solana Testnet Phase — Full Mainnet-Readiness Workstreams)
- **Date:** 28 December 2026 (UTC+8)
- **Supersedes:** [`GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md) (committed historical baseline, 2026-11-30) and the uncommitted `v1.5.1` draft referenced under `TN-D-0` (2026-12-06), while preserving all binding owner decisions [`DECISIONS.md`](DECISIONS.md) (`DR-001`–`DR-018`) and [`M1_EXECUTION_SPEC.md`](M1_EXECUTION_SPEC.md) verbatim.
- **Verified Baseline Anchor:** `GraveYield/graveyield-protocol` `main @ f44c77b` (PR `#219` merged — post-Testnet Scope A deploy [`TESTNET.md`](TESTNET.md) + 5-repo security audit hardening across `site#9`, `indexer#82`, `bots#48`, `console#41`, `protocol#219`; anchored to M1 acceptance `DR-013`, Phase 4 `DR-017`, and Testnet Scope A `DR-018`).
- **Scope:** All five core GraveYield repositories (`graveyield-protocol`, `grave-indexer`, `salvor-bots`, `graveyield-console`, `graveyield-site`)
- **Current Active Target:** **Phase 4.5 — Solana Testnet Phase (`P4.5.6`–`P4.5.10`: Live Governance Drills, Multi-Day Soak, Signer Custody, `v3` Pipeline Freeze & Audit Readiness)** (decoupled from Pyth per `DR-016`).
- **Status:** Active working roadmap — **Scope A Testnet deployment is live (`DR-018`), but this roadmap does NOT authorize paid cloud/KMS provisioning (`OD-5C`), public Mainnet deployment (`OD-6` / `KEYS-003`), production Mainnet key generation, `GY_CLAIMS_ACTIONABILITY_GATE=ON`, `GY_FLEET_DEPLOY_GATE=ON`, fee collection, or live user-fund operations** (each requires explicit owner authorization at its phase gate).

---

## 1. Where GraveYield Stands Today (Post-M1 Baseline)

With **PR `#191`** merged to `main` (`528d854`) and **M1 formally owner-accepted under `DR-013`** ([`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md), Path 0A), GraveYield has completed and closed its first full **15-stage live local Mainnet-fork lifecycle** (`M1-RUN-2026-12-23-06`) against real Mainnet Raydium AMM V4 state (`dreyke` / `EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS`) across **41h 51m of genuine, unaccelerated two-epoch progression** (`1122 → 1123 → 1124`), verified by `m1_evidence_verifier.mjs` (`15/15` stages, `25` SHA-256-sealed files, `0` secret leaks across all `32` bundle files: `31` pre-acceptance PR `#191` files + signed `07-owner-acceptance/M1_ACCEPTANCE_RECORD.md`) and independently reviewed under `GY-D5-AGENT-REVIEW-001` Rev 2 (`conv:93d94eafe8adaf9b52878855f45742b1`).

### 1.1 Completed Foundations

| Track / Milestone | Status | Anchor / Evidence |
|---|---|---|
| Core Solana Programs (`grave_scanner`, `grave_vault`) & NS-3 Devnet | **Deployed & Verified** | `EFJpKtWx...JAQJL`, `7VxUGJNg...shya` ([`DEVNET.md`](DEVNET.md), `56/56 + 14/14`) |
| Rust `grave-snapshotter` & Sorted-Pair Merkle Contract (`SNAPSHOT-001`) | **Complete** | `snapshotter/` (bit-locked against `grave_vault::merkle`) |
| Workstream C (Canonical C1 Evidence, SlotHashes, D-01 Sourcing) | **Complete** | Merged across `graveyield-protocol` & `grave-indexer` |
| **Workstream D5 Operational Acceptance (`OD-7` / `DR-012`)** | **9/9 Closed (`PASS_WITH_QUALIFICATIONS`)** | [`decisions/GY-D5-OD7-ACCEPTANCE-001.md`](decisions/GY-D5-OD7-ACCEPTANCE-001.md) (`GY-D5-ACCEPTANCE-2026-12-16-49812064947`; `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `OD-2` `UNVERIFIED` preserved) |
| **Track 3E / M1 15-Stage Live Fork Lifecycle (`M1-RUN-2026-12-23-06`)** | **15/15 Closed (`DR-013`, Path 0A Waivers)** | PR `#191` (`main @ 528d854`), [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) |
| Public Landing Site Audit & NS-3 Alignment (`graveyield-site`) | **Complete** | `graveyield-site` `main @ 8ba5ba3` |

### 1.2 Five-Repository Health Snapshot

| Repository | Current Role | Known Priority Gaps Going Forward |
|---|---|---|
| `graveyield-protocol` | On-chain `grave_scanner` & `grave_vault`, Rust `grave-snapshotter`, IDL-free SDK, M1 harness | **1 Critical** (`attestation.rs` Ed25519 CPI-spoofing bypass), **2 High** (`salvage_pool` root trust boundary & 1-unit burn; `grave-scanner` hardcoded `pc=quote`), **4 Medium** (singleton ATA WSOL/dust/rent, dust unit mismatch, UNCX dust-DoS, `GOV-001` + treasury sweep/seed) |
| `salvor-bots` | `scout`, `fleet-core`, 3 strategies, `monitor`, `fleet-ops` | **6 live execution bugs** (`BigInt` sim crash, missing Phase 1/2 `remainingAccounts`, full-pool Jupiter quoting, legacy tx overflow/ALTs, unwired N1 `forbiddenAccounts`, dropped `c1Precompile` + unsliced `getProgramAccounts`, `local-mainnet-fork` cluster enum) |
| `grave-indexer` | Raydium V4 discovery, C1 oracle issuance/verification, Console/Claims snapshots | **3 bugs** (unreachable `indeterminate` verifier outcome, skipped-slot `getSlot - 4` arithmetic, `IngestLedger` rewind/provenance) + stale `vendor/protocol` submodule |
| `graveyield-console` | Next.js 16 Ops Console, LP Claims UI, D6 Watchlist | **2 live LP-claim bugs** (`reconcileClaimRecord` raw string vs `PublicKey`, stale `useCallback` on `onApproveAndSubmit`) + hardcoded Devnet RPC on telemetry, stale NS-3 `deployedAt`, dust default drift (`10,000` vs `666,666`) |
| `graveyield-site` | Single-file static site (`index.html`) | Clean today; update post-audit with Mainnet program IDs and published audit report link (Phase 5) |

### 1.3 Post-M1 Roadmap Overview

```mermaid
flowchart LR
    P0["Phase 0\nM1 Closeout &\nOwner Sign-Off"]
    P1["Phase 1\nProtocol Security\nHardening (Pre-Audit)"]
    P2["Phase 2\nOff-Chain Runtime,\nIndexer & Console Fixes"]
    P3["Phase 3\nD6 / ORACLE-003\n& Audit Freeze"]
    P4["Phase 4 (CLOSED)\nInternal Pre-Audit &\nFinal Fork Rehearsal"]
    P4_5["Phase 4.5 (ACTIVE PHASE)\nSolana Testnet Phase\n(Deploy, Soak, Custody & Freeze)"]
    P5["Phase 5\nKEYS-003 Ceremony &\nControlled Mainnet v1.0"]
    P6["Phase 6\nv1.1+ Salvor Bots,\nMulti-AMM & Lockers"]

    P0 --> P1
    P1 --> P2
    P1 --> P3
    P2 --> P3
    P3 --> P4
    P4 --> P4_5
    P4_5 --> P5
    P5 --> P6
```

---

## 2. Binding Protocol & Governance Invariants (Unchanged)

Every phase below MUST preserve these non-negotiable rules; modifying any of them requires an explicit, versioned owner decision ([`M1_EXECUTION_SPEC.md`](M1_EXECUTION_SPEC.md) §10):

1. **All-or-Nothing Eligibility Criteria (C1–C6):**
   - **C1:** `>= 7,776,000s` (90 days) actual inactivity via signed `ORACLE-002` last-swap attestation anchored to `SlotHashes`.
   - **C2:** `>= 9,900 bps` (99%) price collapse from genuine `ORACLE-001` first-swap baseline (zero synthetic baselines; Pyth remains an optional future Testnet workstream per [`decisions/GY-D5-TRACK-B-002.md`](decisions/GY-D5-TRACK-B-002.md) / [`testnet/GY-TN-PYTH-001.md`](testnet/GY-TN-PYTH-001.md)).
   - **C3:** `>= 500,000,000` raw WSOL quote-side units (`0.5 SOL`).
   - **C4:** LP supply strictly `> 1,000` raw units.
   - **C5:** Zero locked LP (UNCX on-chain mandatory + ratified [`ops/GY-OPS-RB-05.md`](ops/GY-OPS-RB-05.md) v2 best-effort screening; unknown custodians fail closed).
   - **C6:** `>= 2` actual epochs between Phase 1 anchor and Phase 2 certification (zero clock acceleration).
2. **Settlement Economics & Holder Protection:**
   - Exact **40% Salvor / 40% LP-Holder / 20% Protocol** split under normative D7 `split_proceeds` (`salvor` and `lp_holder` floored to integer lamports; exact conservation remainder to `protocol`).
   - `lp_holder_pool_vault` is **permanently unsweepable** by any admin or governance key; claims remain available even while `emergency_paused == true`.
   - **P2 Stranded Salvor Leaf:** Salvor-controlled LP leaves remain unclaimed/stranded and are never redistributed.
3. **Producer & Review Discipline:**
   - Rust `grave-snapshotter` is the sole production snapshot producer (no TypeScript production fallback).
   - Independent reviews follow [`decisions/GY-D5-AGENT-REVIEW-001.md`](decisions/GY-D5-AGENT-REVIEW-001.md) Rev 2 (separate invocation, fresh context, read-only, no self-review, verbatim §5.1 limits, non-circular digests).
4. **Product & Token Policy:**
   - **No GY token** exists or is planned. Protocol fees for Salvor Bots (Phase 6) are **SOL-only**.
   - **Authorization Boundary:** Local fork and Devnet work never touch Mainnet. Mainnet deployment, key generation, `GY_CLAIMS_ACTIONABILITY_GATE=ON`, and fee collection require explicit owner authorization.

---

## 3. Execution Phases (Phase 0 → Phase 6)

---

### Phase 0 — M1 Closeout, Housekeeping & Owner Disposition
**Status:** **CLOSED (`DR-013`, 2026-12-24 — Path 0A)** · *(only post-merge temporary M1 credential revocation remaining)* · **Owner:** Project Owner + Engineering

**Objectives:** Formally closed M1 (`M1-RUN-2026-12-23-06`) under [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) (`DR-013`), recorded binding owner dispositions on `OD-1` and `OD-2`, and unblocked Phase 1 pre-audit security engineering.

**Summary & Dispositions:**
1. **Completed Housekeeping:**
   - Vultr VM `gy-m1-fork` destroyed (billing stopped).
   - Superseded Draft PR `#190` closed; PR `#191` merged to `main @ 528d854`.
2. **Remaining Post-Merge Housekeeping:**
   - Revoke/delete temporary M1 credentials (`M1_FORK_SSH_KEY`, and `GY_GITHUB_PAT` once no longer needed) after M1 closeout PR merges.
3. **Owner Disposition on the 5 Run-06 Deviations (`OD-1` — RESOLVED: Path 0A Selected):**
   - **`DEV-01` (Stage 14):** 6/11 scenarios exercised distinct rejection paths; 5/11 (`S14-01`, `04`, `05`, `06`, `07`) hit Anchor `pool_registry` `init` (`0`) on already-salvaged `dreyke` (with `S14-06` also pre-empted by `jupiterDustThresholdLamports = u64::MAX`).
   - **`DEV-02` (ELF Provenance):** Run 06 used local `agave 4.5.1` builds from `f06c0ac` rather than CI-pinned `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` digests in `scripts/devnet/provenance.manifest.json`.
   - **`DEV-03` (Stage 6 Window):** `35h 44m 44s` (`689,740`-slot to Stage 7; `690,252`-slot to Stage 8) gap without `GY-OPS-RB-05` R9 re-verification inside the 1h cert TTL.
   - **`DEV-04` (Stage 6 Errata):** 4 sealed attestation transcription discrepancies (including slot `484761539` vs actual `484881460`).
   - **`DEV-05` (Jupiter Swap Leg):** `jupiterDustThresholdLamports = u64::MAX` skipped live Jupiter swap CPI (exercising Stage 13 `sweep_dust`), with no `jupiter_rehearsal.mjs` artifact retained.
   - **Recorded Choice (`DR-013`):** Owner selected **Path 0A (Waive & Proceed)** — explicit waivers on `DEV-01`..`DEV-05` strictly for local-fork Run `M1-RUN-2026-12-23-06`, **conditioned on zero-deviation closure in Phase 4** (Path 0B supplemental check not selected because Phase 1 modifies program ELFs pre-audit).
4. **Open Spec Identifiers (`GY-M1-SPEC-001` §9 / `OD-2` — RESOLVED under `DR-013`):**
   - `D-16` and `G-18b` confirmed **`UNAVAILABLE`** (zero operative effect until original definitions are supplied).
   - `OWN-13`: `graveyield-console` PR `#13`/`#14` recorded **`CLOSED UNMERGED / RETIRED`** (remaining parity items folded into Phase 2 `P2.3`), and Console **`O7`** (Jupiter dust threshold reference in `protocol.tsx`) carried into Phase 2 (`P2.3`).

**Exit Gate:** **SATISFIED (`DR-013`, 2026-12-24)** — Owner recorded [`M1_ACCEPTANCE_RECORD.md`](../evidence/m1/M1-RUN-2026-12-23-06/07-owner-acceptance/M1_ACCEPTANCE_RECORD.md) and [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) in [`DECISIONS.md`](DECISIONS.md). **Phase 1 is unblocked.**

---

### Phase 1 — On-Chain Protocol Security Hardening (`graveyield-protocol`)
**Target:** Highest Priority · **Hard Prerequisite Before External Audit Freeze**

**Objectives:** Close every Critical, High, and Medium on-chain security and operational defect discovered in the cross-repo audit and live Run 06 execution *before* engaging external security auditors.

**Tasks:**

| ID | Priority | Target File(s) | Work Required |
|---|---|---|---|
| **P1.1** | **CRITICAL** | `programs/grave-scanner/src/attestation.rs` | **COMPLETE (PR `#194`, `a2820f1`) — Fix Ed25519 CPI-Spoofing Bypass:** In `verify_ed25519_offsets_at` / `load_instruction_pair`, enforce BOTH `require_keys_eq!(scanner_ix.program_id, crate::ID, ...)` AND byte-exact equality `&scanner_ix.data[msg_offset..msg_offset + msg_len] == att.msg` for C1 and C2 attestations. Add adversarial CPI-spoof tests proving an attacker wrapper program cannot replay any historical oracle signature. |
| **P1.2** | **HIGH** | `programs/grave-scanner/src/adapters/raydium_v4.rs` | **COMPLETE (PR `#196`, `15b56b5`) — Fix WSOL Orientation Symmetry:** Mirror `grave-vault`'s CPI-010 orientation derivation (detect `coin_mint == WSOL` vs `pc_mint == WSOL`, reject non-WSOL pairs on-chain, and orient `quote_reserve` & `current_price_q64x64` accurately for both sides). |
| **P1.3** | **HIGH** | `programs/grave-vault/src/attestation.rs`, `instructions/salvage_pool.rs` | **COMPLETE (PR `#197`, `DR-014` / `OD-3` Option A) — Oracle-Attested Snapshot Root & Min LP Burn Floor:** Require adjacent `ed25519_program` `GY_SNAP1` (192B at fixed offset `128..320`, P1.1 CPI-wrapper defense + `SlotHashes` freshness, errors `7023..=7029`) plus `max(ceil(lp_supply * min_lp_burn_bps / 10_000).max(1), attested_min_lp_burn)` floor (`7030`, default `100` bps = `1.00%`); carve `snapshot_oracle` + `min_lp_burn_bps` from `_reserved` (210B preserved). |
| **P1.4** | **HIGH** | `programs/grave-vault/src/instructions/salvage_pool.rs` | **COMPLETE (PR `#195`, `6e0f19f`) — Fix Singleton `vault_authority` ATA Vulnerabilities:** (a) Use `jupiter_swap`'s actual delta `_swap_output` instead of post-balance minus `base_received` (closes pre-funded WSOL slippage bypass); (b) migrate vault swap ATAs to per-pool PDAs or strictly forbid any non-current `vault_authority`-owned token accounts in Jupiter routes (closes cross-pool dust theft); (c) reclaim `~0.00293 SOL` ATA/holding rent cleanly back to `salvor` instead of stranding it in `vault_sol_holding_account`. |
| **P1.5** | **MEDIUM** | `programs/grave-vault/src/instructions/salvage_pool.rs`, `constants.rs` | **COMPLETE (PR `#195`, `6e0f19f`) — Fix Dust Threshold Unit Mismatch & 100% Withdrawal Edge Case:** Evaluate `jupiter_dust_threshold_lamports` against pool-implied WSOL value (`memecoin_received * wsol_reserve / memecoin_reserve`), NOT raw `memecoin_received` units; handle post-withdraw `memecoin_reserve == 0` gracefully without `MathOverflow`. |
| **P1.6** | **MEDIUM** | `programs/grave-scanner/src/adapters/locker.rs` | **COMPLETE (PR `#194`, `a2820f1`) — Fix UNCX Marker Dust-to-PDA DoS:** Treat `expected_marker` as absent when `owner == SystemProgram && data_len() == 0` (regardless of dust lamports sent by an attacker). |
| **P1.7** | **MEDIUM** | `programs/grave-vault/src/instructions/` & `programs/grave-scanner/src/instructions/` | **COMPLETE (PR `#198`, `DR-015` / `OD-4` Option A) — Governance, Treasury & Mainnet Floors (`GOV-001` retired & Run-06 `OBS-04`):** (a) Pre-seed `protocol_treasury` with 0-byte rent-exempt minimum (`890,880` lamports) in `vault::initialize`; (b) add `withdraw_protocol_treasury` preserving rent-exempt floor; (c) live on-chain 2-step `pending_authority` transfer + 72h timelock `PendingConfigUpdate` queue/execute/cancel across both programs (`emergency_pause` immediate; 210B/252B footprints preserved); (d) Mainnet program-level threshold floors enforced (`GY-M1-SPEC-001` §9). |
| **P1.8** | **LOW** | `sdk/src/errors.ts`, `.github/workflows/ci.yml`, `scripts/devnet/provenance.manifest.json` | **COMPLETE (PR `#199` `d1fa045`, PR `#198` `ebb9cae`, PR `#207` `ci.yml`, re-pinned in PR `#208`/`#209`):** Phase 1 SDK wire sync & error codes (`6035..=6037`, live `7014`, `7022..=7033`), `m1-fork-tooling-and-evidence` CI job wired in `.github/workflows/ci.yml` (PR `#207`), and deterministic `3.0.10`/`v0` ELFs pinned post-pre-audit (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`). |

**Exit Gate:** Zero Critical/High findings open in `graveyield-protocol`; all host unit tests, adversary suites, and 7 fork suites pass; CI-pinned `3.0.10`/`v0` ELF digests updated in `provenance.manifest.json`.

---

### Phase 2 — Off-Chain Runtime, Indexer & Console Hardening
**Status:** **COMPLETE (2026-12-26)** — all P2.1–P2.4 code merged and Phase 2 exit gate satisfied ([`evidence/p2_4/P2-4-E2E-2026-12-26/README.md`](../evidence/p2_4/P2-4-E2E-2026-12-26/README.md))
**Target:** Parallel with late Phase 1 / immediately following Phase 1 · **Repos:** `salvor-bots`, `grave-indexer`, `graveyield-console`, `graveyield-protocol/sdk`

**Objectives:** Eliminate all confirmed execution bugs across the off-chain stack so the *actual production pipeline* (`grave-indexer → salvor-bots → graveyield-console`) executes an entire lifecycle end-to-end without manual standalone scripts.

**Tasks:**
1. **`salvor-bots` (6 Confirmed Bugs + SDK Sync):**
   - Fix `JSON.stringify(sim.raw.err)` `BigInt` crash (`fleet-core/src/pipeline.ts:883`) and `bigint` custom error code extraction (`pipeline.ts:999`, `src/errors.ts`).
   - Pass full `remainingAccounts` (`coin_vault`, `pc_vault`, `lp_mint`, UNCX marker PDA) to `evaluate_pool_phase_1/2` (`scout/src/submission.ts`, `fleet-core/src/pipeline.ts`).
   - Quote Jupiter on burned LP proportion (`salvorLpAmount / lpSupply`), not full pool reserve (`pipeline.ts:285`).
   - Migrate `certify-and-salvage` submission from legacy `Transaction` to v0 `VersionedTransaction` consuming Jupiter + protocol ALTs (`pipeline.ts:684`).
   - Wire N1 `forbiddenAccounts` into `validateRouteForSalvage` (`pipeline.ts:569`).
   - Include `c1Precompile` in `buildCertifyAndSalvageIxs` (`src/client.ts:640`); replace unsliced `getProgramAccounts` in `scout/src/source.ts` with filtered/paginated queries.
   - Accept `"local-mainnet-fork"` in `scout/src/canonicalC1.ts` so `grave-indexer` Track 3B bundles interoperate seamlessly.
   - Sync mirrored `@graveyield/sdk` with Phase 1 protocol changes.
2. **`grave-indexer` (3 Confirmed Bugs + Submodule Refresh):**
   - Fix `src/verify.ts` so transient `SlotHashes` RPC failures return `"indeterminate"` instead of `"rejected"`.
   - Replace `getSlot("finalized") - 4` arithmetic in `src/issue.ts` with canonical `SDK.fetchRecentSlotHash(connection)`.
   - Fix `IngestLedger` (`src/ingest.ts`) rewind/conflict overwrite bugs, `O(N^2)` `blockedEntries`, and hardcoded `"mainnet-beta"` / `"public-rpc"` provenance.
   - Update `vendor/protocol` submodule to post-Phase-1 `main` and parameterize `verify-path` cluster.
3. **`graveyield-console` (2 Live LP-Claim Bugs + Parity Cleanup):**
   - Fix `reconcileClaimRecord` (`src/lib/gy/tx/reconcile.ts`, `claims.tsx`) to pass `new PublicKey(claimRecordPda)` instead of raw `string` to `connection.getAccountInfo` (fixes the `confirmation-unknown` trap).
   - Add `tx.state` to `onApproveAndSubmit`'s dependency array (`src/components/gy/claims.tsx:494-528`) and re-enable `react-hooks/exhaustive-deps` in `eslint.config.mjs`.
   - Honor `NEXT_PUBLIC_SOLANA_RPC_URL` in `fetchProtocolPulse` / `fetchEpochTelemetry` (`protocolLive.ts`).
   - Update NS-3 `deployedAt` (`data.ts`), align dust threshold spec display (`666_666` / post-P1.5 value), add `sweep_dust` & `7022`, and align versioned claim tx + MWA first-click wallet UX (`shell.tsx`).
4. **Solana Transaction `v1` (`SIMD-0385`) Alignment:**
   - Update `launchPriceAttestation.ts` and `client.ts` (`sdk` & `salvor-bots`) to use `maxSupportedTransactionVersion: 1` (with `0` fallback), matching `lastSwapAttestation.ts`.

**Exit Gate:** **SATISFIED (2026-12-26)** — Full end-to-end local Mainnet-fork integration test (`grave-indexer → salvor-bots → graveyield-console`) passed using CI-pinned Phase 1 ELFs (`11558ca2…`/`1588b5f7…`), accelerated `slotsPerEpoch=32`, and Option A ephemeral loopback claim gate (all committed files remain `GY_CLAIMS_ACTIONABILITY_GATE=OFF`). On-chain `ClaimRecord` PDA `HMoXF9TR2pVY7ezgtweYTgRkHan2w5mjRq3FunA9jqmD` confirmed and reconciled in the Console UI (`claimable` → `claimed — on-chain record`); companion fixes merged in `salvor-bots` PR `#45` (`4327988`) and `graveyield-console` PR `#35` (`8c0b47b`). Non-secret evidence: [`evidence/p2_4/P2-4-E2E-2026-12-26/README.md`](../evidence/p2_4/P2-4-E2E-2026-12-26/README.md). **Phase 2 completion does not authorize Testnet/Mainnet launch (`OD-6`).**

---

### Phase 3 — Operational Acceptance (D6, `ORACLE-003`) & External Audit Freeze
**Target:** Immediately following Phases 1 & 2 · **Repos:** All 4 engineering repos

**Objectives:** Close remaining operational gates (`D6`, `ORACLE-003`/`OWN-14`; note **D5** is already `9/9 CLOSED` via `DR-012`) and freeze a clean, deterministic commit SHA for external auditors.

**Tasks:**
1. **D6 Salvor No-Claim Watchlist Audit & Acceptance (`P3.1` Read-Only Audit COMPLETE — 2026-12-26):**
   - Completed read-only end-to-end audit tracing authoritative on-chain `ClaimRecord` → `grave-indexer` → `graveyield-console` Watchlist UI across all 4 repos (`0` blocking code gaps; live D6 test suite `385 pass, 68 PG-only skip, 0 fail`; [`assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md`](assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md)).
   - Operational activation remains fail-closed pending owner-supplied inputs, live `d6-a-6-10-drill.yml` dispatch, and `OD-5` / `D6-OD-13` owner acceptance (`GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved).
2. **Hosted Oracle Service & Custody Runbook (`P3.2` ZERO-COST SCOPE COMPLETE — 2026-12-26; `ORACLE-003` / `G-18` / `OWN-14`):**
   - Implemented hosted 3-domain Ed25519 oracle service (`activity_oracle` 112B C1, `launch_price_oracle` 168B C2, `snapshot_oracle` 192B `GY_SNAP1`) with **Solana Keychain** backend (`SolanaKeychainSignerBackend`, zero host-disk keys in production, strict 3-way key separation), `< 512`-slot freshness alerting, and fail-closed HTTP `503` service (`GraveYield/grave-indexer` PR `#77`, `da00fe2`).
   - Published custody, funded-payer (`OWN-14` template), fail-closed downtime, and 72h-timelocked `queue_config_update` → `execute_config_update` / `cancel_config_update` rotation runbook (`DR-015`, superseding legacy `update_protocol_config`) with passing deterministic wire-level 3-key rotation drill ([`ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md`](ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md)); `ORACLE-003` downgraded `🟥` → `🟡` in [`PRE_MAINNET_CHECKLIST.md`](PRE_MAINNET_CHECKLIST.md). Live paid cloud/Solana Keychain KMS provisioning, live `OWN-14` custodian handles, and live `solana-test-validator` clock-warp drill are deferred to **Phase 4/5** per Owner scope approval.
3. **Optional Testnet / Pyth Decision (`P3.3` COMPLETE — `DR-016`, 2026-12-26; `GY-TN-PYTH-001` / `GY-TN-READINESS-001`):**
   - Owner approved **Option 1** ([`decisions/GY-OD5-PYTH-SCOPE-001.md`](decisions/GY-OD5-PYTH-SCOPE-001.md) / [`DECISIONS.md`](DECISIONS.md) `DR-016`): `ORACLE-001` remains the sole Mainnet v1.0 C2 mechanism with zero Pyth dependency; Pyth (`GY-TN-PYTH-001`) is formally deferred to **v1.1**.
4. **Security Freeze Package (`P3.4` COMPLETE — 2026-12-26; REFRESHED TO `v1.1.0` POST-PRE-AUDIT):**
   - Executed `scripts/list-pre-mainnet-todos.sh` inventory (`6` total markers, all v1.1 multi-AMM/threshold items; `0` in v1.0 Raydium V4 paths) and verified [`PRE_MAINNET_CHECKLIST.md`](PRE_MAINNET_CHECKLIST.md) has **zero `🟥` blockers except `KEYS-003`**.
   - Initial `v1.0.0` freeze (`graveyield-protocol@6e49562`, `grave-indexer@da00fe2`, `salvor-bots@82d4ecd`, `graveyield-console@78076db`) was refreshed to `v1.1.0` post-pre-audit (`graveyield-protocol@3c1a474`, `grave-indexer@632f244`, `salvor-bots@5b1f759` [PR `#46` merge `2c3ebc1`]) with re-pinned `solana 3.0.10`/`v0` ELF digests (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`) in [`security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md`](security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md). Paid external audit is deferred by Owner under `OD-5`.

**Exit Gate:** D6 operationally accepted by owner; `ORACLE-003` / `OWN-14` runbook + rotation drill complete; security freeze package published (`v1.1.0`).

---

### Phase 4 — Internal Pre-Audit Closeout, Zero-Cost Verification & Final Pre-Mainnet Rehearsal
**Target:** Zero-Cost Hardening & Verification Window (Paid External Audit Deferred by Owner) · **Scope:** `grave_scanner`, `grave_vault`, `grave-snapshotter`, oracle boundary

**Objectives:** Complete the Zero-Cost Deep Internal Pre-Audit (**CLOSED 2026-12-26 — 27/27 confirmed findings remediated & merged** across `graveyield-protocol#208`/`#209`, `grave-indexer#78`, and `salvor-bots#46`), verify the live local clock-warp 3-key oracle rotation drill, and execute a clean zero-deviation Pre-Mainnet Rehearsal on the exact post-pre-audit CI-pinned binaries.

**Tasks:**
1. **COMPLETE (2026-12-26) — Zero-Cost Deep Internal Pre-Audit & Remediation:** 4 parallel read-only specialist tracks + 3 independent adversarial verifiers triaged 40 initial findings into 27 confirmed valid findings (0 Critical, 0 High, 6 Medium, 16 Low, 5 Info; 1 false positive `SCAN-07`; 12 accepted-by-design/frozen v1.0). All 27 findings remediated, CI-verified (56/56 checks green), adversarially approved (`VERDICT: APPROVE`), and merged across `graveyield-protocol#208` (`cccd3dc`), `grave-indexer#78` (`632f244`), `graveyield-protocol#209` (`3c1a474`), and `salvor-bots#46` (merge `2c3ebc1`; `main` `5b1f759`). Paid external third-party audit is deferred by Owner.
2. **COMPLETE (2026-12-26/27) — Zero-Cost Sync & Live Local Clock-Warp Oracle Rotation Drill:** Aligned `salvor-bots/fleet-core/src/estimator.ts` (`onChainMinFloor`) to the `VAULT-03` constant-product floor (`GraveYield/salvor-bots` PR `#47`, `c2c6d73`), bumped `grave-indexer` `vendor/protocol` submodule to `a851c70` for `ORAC-09` (`GraveYield/grave-indexer` PR `#79`, `4d4c68b`), and executed the live local `solana-test-validator 3.0.10` 72h clock-warp 3-key oracle rotation drill (`scripts/ops/oracle003_live_rotation_drill.mjs`) against the `v1.1.0` CI-pinned `3.0.10`/`v0` ELFs (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`), closing `GY-OPS-ORACLE-003` §7 Gate #1 (see [`ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md`](ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md)).
3. **COMPLETE (2026-12-27) — Final Pre-Mainnet Fork Rehearsal (Zero Deviations — Closes All `DR-013` Waivers `DEV-01`..`DEV-05`):**
   - Executed `scripts/ops/phase4_zero_deviation_rehearsal.mjs` (`status: PASS`, [`assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md)) against real Mainnet-Beta `FISHIN/WSOL` (`B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`, slot `486410799`) using the **exact post-pre-audit CI-pinned `v1.1.0` `3.0.10`/`v0` ELFs** (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`; `DEV-02`).
   - Verified **in-TTL `GY-OPS-RB-05` R9 locker-screening attestation** (`certTtlRemainingSec = 3587 < 3600`, `lockerAccountsFound = 0`; `DEV-03`) with **zero-errata Stage 6 parity** (`transcriptionErrataCount = 0`; `DEV-04`).
   - Executed both standalone `jupiter_rehearsal.mjs --execute` (`1,000,000,000` FISHIN → `95,815` WSOL lamports) and in-salvage `grave_vault::salvage_pool` live Raydium V4 withdraw CPI + live Jupiter v6 swap CPI (`jupiterV6CpiSuccessVerified: true`, `2,774,134,134` lamports converted from FISHIN under default `666,666` dust threshold, settling `5,703,987,264` lamports 40/40/20 + live `claim_lp_proceeds`; `DEV-05`).
   - Executed `11/11` Stage 14 negative matrix scenarios across unsalvaged (`S14-01`..`S14-08`) and salvaged (`S14-09`..`S14-11`) states passing `verifyNegativeMatrixReport` (`zeroMovementVerified: true` on all 11; `DEV-01`).
4. **COMPLETE (`DR-017`, PR `#213` merged 2026-12-27):** Recorded Owner governance & risk-acceptance decision in [`DECISIONS.md`](DECISIONS.md) (`DR-017`, closing `D6-OD-13` zero-cost baseline and Phase 4 risk acceptance).

**Exit Gate:** **CLOSED (`DR-017`, 2026-12-27 — PR `#213` merged)** — Zero open Critical/High/Medium internal pre-audit findings; live local 72h clock-warp oracle rotation drill passing (`PR #212`); clean zero-deviation Pre-Mainnet Rehearsal closing `DEV-01`..`DEV-05` verified (`PR #213`). **Advances directly to Phase 4.5 (Solana Testnet Deployment).**

---

### Phase 4.5 — Solana Testnet Phase (Deploy, Live Soak, Custody & Mainnet-Readiness Freeze) (`ACTIVE`)
**Status:** **ACTIVE (Stage 1 Bootstrap Complete; Stage 2 Workstreams `P4.5.6`–`P4.5.10` In Sequence)** · **Scope:** All 5 repositories (`graveyield-protocol`, `grave-indexer`, `salvor-bots`, `graveyield-console`, `graveyield-site`) · **Pyth:** Zero Pyth (`DR-016` remains v1.1)

**Objectives:** Use the live Solana Testnet deployment as a full operational proving ground rather than rushing straight from day-1 deploy into Mainnet. Complete live 72-hour governance and multisig drills, a multi-day telemetry and D6 alerting soak, final pre-freeze engineering (`salvor-bots` KMS signer, `SIMD-0500` `v3` CI builds, deferred audit polish), production custody/RPC provisioning (`ORACLE-003` Gates #2–#3), and a clean frozen `v1.2.0` (`v3`) audit/re-verification gate so every component is 100% launch-ready before Phase 5 (`OD-6` / `KEYS-003`).

#### Stage 1 — Testnet Bootstrap & 5-Repo Security Hardening (COMPLETE)
1. **COMPLETE (`PR #215`, `e43d014`) — `P4.5.1` Category A Testnet Prep (Zero Public Testnet Calls):**
   - Built `scripts/testnet/` mirroring `scripts/devnet/`, strictly pinned to Solana Testnet's genesis hash (`4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`), with deploy, `initialize`, provenance manifest (`scripts/testnet/provenance.manifest.json`), and `B-RO` post-deploy verification scripts.
   - Reconciled [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md) against closed D5 (`DR-012`), M1 (`DR-013`), Pyth v1.1 (`DR-016`), and Phase 4 (`DR-017`).
2. **COMPLETE (`PR #216`, `f91ff0e` / `DR-018`) — `P4.5.2` Owner Testnet Authorization Gates (`OD-5B` — `TN-D-1`, `TN-D-4`, `TN-D-5`, `TN-BSC-GATES`):**
   - Locked `https://api.testnet.solana.com` (`TN-D-5`), authorized `TN-D-1` (`B-RO` + Scope A `B-SC`) and `TN-BSC-GATES`, recorded 7 fresh dedicated Testnet public keys (`TN-D-4`) with Cargo `testnet` feature (`testnet_id.rs`), and published [`decisions/GY-TN-SCOPE-A-AUTH-001.md`](decisions/GY-TN-SCOPE-A-AUTH-001.md).
3. **COMPLETE (2026-12-27, `PR #217`, `e7da117`) — `P4.5.3` Testnet Scope A Deploy, Initialize & `B-RO` Cluster Verification:**
   - Built deterministic `--features testnet --arch v3` ELFs (`platform-tools v1.54`, `Flags: 0x3` per live `SIMD-0500` on `solana-core 4.5.0`), deployed both programs via Agave CLI `v4.5.1` (`grave_scanner` `HdQCYsms…` @ slot `481379015`, `grave_vault` `5hsG8qUi…` @ slot `481379114`), and verified exact on-chain ELF SHA-256 byte parity (`5121e3db…` / `bb89c131…`).
   - Initialized both programs (slots `481380076` / `481380080`), verified decoded `ProtocolConfig` Mainnet-parity defaults and `protocol_treasury` (`329,600` lamports = live `getMinimumBalanceForRentExemption(0)`) at slot `481381338`, recorded `B-RO` Scope C probe (`0/4` executable @ slot `481371315`), and published [`TESTNET.md`](TESTNET.md).
4. **COMPLETE (2026-12-27) — `P4.5.4` Off-Chain Read-Only Testnet Telemetry Check:**
   - Verified `grave-indexer` (`classification: "ready"`) and `graveyield-console` (`ProtocolPulse` + `EpochTelemetry` epoch `1127`, slot `481389202`) decoder/telemetry compatibility read-only against live Solana Testnet (`https://api.testnet.solana.com`), strictly preserving `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `GY_FLEET_DEPLOY_GATE=OFF` (see [`TESTNET.md`](TESTNET.md) §6).
5. **COMPLETE (2026-12-28) — `P4.5.5` Cross-Repo Testnet Alignment & Full 5-Repo Security Audit Hardening:**
   - Completed full 5-repo security & readiness audit (38 initial findings triaged to 22 valid Fix-Now items; 0 Critical/High code defects remaining) and merged all remediation PRs across the entire stack with 100% green CI: `graveyield-site` PR `#8`/`#9` (`63a8d7e`), `grave-indexer` PR `#81`/`#82` (`e43f9e9`), `salvor-bots` PR `#48` (`57aba75`), `graveyield-console` PR `#40`/`#41` (`d57b618`), and `graveyield-protocol` PR `#219` (`f44c77b`).

#### Stage 2 — Testnet Phase Mainnet-Readiness Workstreams (SEQUENTIAL EXECUTION)

| Workstream | Cost / Gate | Scope & Repos | Concrete Deliverables & Verification |
|---|---|---|---|
| **P4.5.6** | **Zero-Cost** (Free Testnet SOL) | `graveyield-protocol` (live Testnet) | **Live Testnet Governance, 72h `DR-015` Timelock & Multisig Drill:** Queue real `queue_config_update` on Testnet `grave_scanner` & `grave_vault`, wait 72 real wall-clock hours, and execute `execute_config_update` rotating all 3 oracle slots from default `governanceAuthority` (`8zFoYg…`) to the 3 dedicated Testnet oracle keys (`EqAY39…`, `5tx2Fs…`, `BeZZXz…`). Exercise live `emergency_pause`/unpause, `cancel_config_update`, `withdraw_protocol_treasury` (preserving live `329,600`-lamport rent floor), unauthorized-signer rejections, 2-step `propose_authority` → `accept_authority`, and Squads M-of-N multisig governance signing on Testnet. |
| **P4.5.7** | **Zero-Cost** (Parallel with 72h wait) | `graveyield-console`, `grave-indexer` | **Multi-Day Live Testnet Telemetry, Console Preview & D6 Alerting Soak:** Run a 5–7 day continuous Testnet soak using a Testnet-targeted `graveyield-console` preview (`NEXT_PUBLIC_SOLANA_CLUSTER=testnet`, gates `OFF`) and scheduled `grave-indexer` Testnet telemetry runs. Verify real RPC jitter resilience, slot drift handling, Explorer cluster links, and live D6 PostgreSQL + webhook alerting soak with zero unhandled errors or state drift. |
| **P4.5.8** | **Zero-Cost** (Engineering PRs) | All 5 repos | **Pre-Freeze Code, Signer Custody & `SIMD-0500` Build Pipeline Engineering:** (a) **`salvor-bots`:** integrate Solana Keychain/KMS signer backend (`BOT-01`), replace static `frontedRentLamports: 1_000_000n` with live `getMinimumBalanceForRentExemption` (`BOT-05`), and evaluate Jito/MEV-protected submission + `SIMD-0385` v1 tx readiness (`BOT-06`); (b) **Paired SDK & Rust Polish:** ship paired `PROTO-10` Testnet SDK exports (`graveyield-protocol/sdk` + `salvor-bots` mirror), fold final Rust defense-in-depth guards (`PROTO-07` `u128` overflow guard in `criteria.rs`, `PROTO-08` `*oracle != Pubkey::default()` in `attestation.rs`), and clean stale comments/manifests (`PROTO-11`/`PROTO-12`); (c) **CI `v3` Pipeline:** upgrade CI deterministic build workflow from `solana 3.0.10 / sbpf v0` to `SIMD-0500` `--arch v3` + Agave CLI `v4.5.1` (`platform-tools v1.54`); (d) **Web Edge:** add Vercel WAF / Upstash API rate limiting (`CON-07`), nonce-based CSP + narrowed `connect-src` (`CON-06`), and `SITE-02` inline script extraction/CSP hash. |
| **P4.5.9** | **Paid Infra Gate (`OD-5C`)** | `grave-indexer`, `salvor-bots`, `graveyield-console`, Ops | **Production Custody, Oracle KMS & Private RPC Provisioning (`ORACLE-003` Gates #2–#3):** Provision live KMS / Solana Keychain signing gateways for all 3 separated oracle keys (`activity_oracle`, `launch_price_oracle`, `snapshot_oracle`) and `salvor-bots` operational signer, verifying end-to-end live signing against Testnet (`ORACLE-003` Gate #2). Finalize live `OWN-14` custodian roster, funded-payer runbook sign-off, and `< 512`-slot freshness / downtime alerting (`ORACLE-003` Gate #3). Provision hardware-backed Squads M-of-N multisig wallets and dedicated private RPC endpoints (primary + failover). |
| **P4.5.10** | **Pre-Mainnet Freeze Gate (`OD-5C`)** | All 5 repos | **Final `v1.2.0` (`v3`) Freeze, Testnet Re-Verify & External Security Audit:** Rebuild frozen `v1.2.0` (`--arch v3`) ELFs incorporating `PROTO-07`/`PROTO-08`, upgrade & re-verify on live Solana Testnet, and run a clean zero-deviation local Mainnet-fork rehearsal against the exact frozen `v3` digests. Complete an independent external security audit on the exact frozen `v1.2.0` commit & ELF digests (or record explicit Owner risk-acceptance sign-off superseding `DR-017`), and confirm `PRE_MAINNET_CHECKLIST.md` has zero open `🟥`/`🟡` blockers except `KEYS-003`. |

**Exit Gate:** All Stage 2 Testnet workstreams (`P4.5.6`–`P4.5.10`) complete with recorded evidence: live 72h Testnet oracle rotation & Squads multisig drill passed, 5–7 day live soak clean, `v1.2.0` (`--arch v3`) CI builds & off-chain custody/edge hardening merged, `ORACLE-003` Gates #2–#3 closed, and external audit (or explicit Owner risk-acceptance sign-off) recorded. **Only after this gate is satisfied may the Owner initiate Phase 5 Mainnet (`OD-6` / `KEYS-003`).**

---

### Phase 5 — Mainnet Key Ceremony, Governance & Controlled Launch (`v1.0` Raydium V4)
**Target:** Requires Explicit Owner Mainnet Authorization · **Scope:** All 5 repositories

**Objectives:** Execute a disciplined, verifiable, guarded Mainnet launch for Raydium AMM V4 pools with multisig governance and full operational telemetry.

**Tasks:**
1. **Mainnet Key Ceremony (`KEYS-003`):**
   - Generate fresh Mainnet program keypairs under secure custody (**NEVER** reuse NS-3 Devnet keypairs).
   - Update `declare_id!`, `Anchor.toml`, fork suites, SDKs, `grave-indexer`, `salvor-bots`, `graveyield-console`, and `graveyield-site`; pin final Mainnet ELF digests in `provenance.manifest.json`.
2. **Governance & Program Deployment:**
   - Build deterministically using the frozen `v1.2.0` `SIMD-0500`-compliant toolchain (`Agave CLI v4.5.1` / `platform-tools v1.54` / `--arch v3`), deploy to Solana Mainnet-Beta, and verify exact on-chain ELF byte parity.
   - Transfer program upgrade authority and `ProtocolConfig` authority to the hardware-backed Squads M-of-N multisig with 72-hour `DR-015` timelock scheduling (`GOV-001` retired).
   - Initialize `grave_scanner` & `grave_vault` with Mainnet thresholds and live rent-exempt `protocol_treasury` seeding (`getMinimumBalanceForRentExemption(0)`), register KMS/Keychain-backed `activity_oracle`, `launch_price_oracle`, and `snapshot_oracle`, and verify live config readbacks.
3. **Controlled Guarded Rollout:**
   - Enable Console LP claims (`GY_CLAIMS_ACTIONABILITY_GATE=ON`) bound to Mainnet RPC + D5-verified immutable claims artifacts.
   - Execute initial controlled salvages on carefully screened Raydium V4 derelict pools (full `GY-OPS-RB-05` v2 + independent review within cert TTL), verifying live 40/40/20 settlement, LP claims, `sweep_dust`, and D6 Salvor watchlist alerts.
   - Publish verified Mainnet program IDs, audit report link, and live status on `graveyield-site`.

**Exit Gate:** Explicit Owner Mainnet Authorization signed; post-deployment Mainnet acceptance verification passing; live monitoring & alerting active.

---

### Phase 6 — Post-Launch Expansion (`v1.1+` Product & Protocol Scale)
**Target:** Post-Mainnet v1.0 Stability · **Requires Separate Approved Specifications**

**Objectives:** Expand GraveYield from v1.0 Raydium V4 salvage into the full multi-AMM protocol and user-facing Salvor Bots product.

**Tasks:**
1. **Salvor Bots Production Deployment & SOL-Fee Architecture (`Roadmap v1.4 §7`):**
   - **Spec-First Gate (Required Before Any Implementation):** Author and obtain owner approval on the dedicated Salvor Bots architecture specification covering:
     - All bots visible individually in the Console **Salvor Fleet** tab, each with its own **Deploy** button so a user can deploy Salvor bots one by one (each single-bot deploy incurring its own Solana gas/transaction fee), plus a one-time **Deploy Fleet** button to deploy the full fleet together (incurring a higher combined gas/transaction fee than a single-bot deploy; no Testnet user-facing flow).
     - **SOL-only** protocol deployment fee (zero GY token), separately disclosed from Solana network fee before wallet signing, bound to a single bot deployment with idempotency keys and duplicate-charge prevention.
     - Atomic or explicitly compensated fee-to-provisioning coupling, authoritative deployment status verification, audit trail binding, failure-injection tests, and governance-controlled fee/treasury parameters.
   - Implement, security-review, and roll out only after separate owner authorization.
2. **Multi-AMM Adapters (`PRE_MAINNET_CHECKLIST.md` `CPI-002`..`CPI-008`, `KEYS-001`):**
   - Raydium CLMM (`CPI-002` / `CPI-006`)
   - Orca Whirlpool (`CPI-003` / `CPI-007`)
   - PumpSwap (`CPI-004` / `CPI-008`)
   - Meteora DLMM & Dynamic AMM (`CPI-005` / `KEYS-001`)
   - Each adapter requires fork tests against real Mainnet pools + incremental security audit before Mainnet activation.
3. **Expanded On-Chain Locker Introspection (`LOCKER-002`) & Burn Threshold (`KEYS-002`):**
   - Promote independently verified Streamflow, PinkSale, and Team Finance adapters from off-chain `locker-inventory.json` to on-chain C5 verification.
   - Evaluate percent-of-original-supply / incinerator-balance LP burn threshold replacement (`KEYS-002`).

---

## 4. Owner Decision Queue (Owner-Only Sign-Offs)

No agent or engineer may decide these items on the owner's behalf:

| # | Phase | Decision Needed | Reference |
|---|---|---|---|
| **OD-1** | Phase 0 | **Closed (`DR-013`, 2026-12-24):** Owner selected **Path 0A** (`PASS_WITH_OWNER_WAIVERS` on `DEV-01`..`DEV-05`, conditioned on zero-deviation Phase 4 rehearsal) | [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) |
| **OD-2** | Phase 0 | **Closed (`DR-013`, 2026-12-24):** `D-16` & `G-18b` confirmed `UNAVAILABLE`; `graveyield-console` PR `#13`/`#14` recorded `CLOSED UNMERGED / RETIRED`; Console `O7` (dust threshold reference) carried to Phase 2 (`P2.3`) | [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) |
| **OD-3** | Phase 1 | **Closed (`DR-014`, 2026-12-25):** Owner selected **Option A** (`P1.3 [HIGH]`, PR `#197`) — oracle-attested `GY_SNAP1` LP-holder snapshot Merkle root + governance `min_lp_burn_bps` (default `100` bps) & attested `min_lp_burn_amount` floor | [`DECISIONS.md`](DECISIONS.md) (`DR-014`) |
| **OD-4** | Phase 1 | **Closed (`DR-015`, 2026-12-25 — PR `#198`):** Option A — on-chain 2-step `pending_authority` + 72h timelock queue/execute/cancel (`GOV-001` retired), `protocol_treasury` rent pre-seed (`OBS-04`), `withdraw_protocol_treasury`, and Mainnet threshold floors | [`PRE_MAINNET_CHECKLIST.md`](PRE_MAINNET_CHECKLIST.md) (`GOV-001` retired) |
| **OD-5** | Phase 3–4 | **Closed (`DR-016` + `DR-017`, 2026-12-27 — PR `#213` merged):** Pyth deferred to v1.1 (`DR-016`); Zero-Cost Deep Internal Pre-Audit `27/27` closed; `GY-OPS-ORACLE-003` §7 Gate #1 live clock-warp drill closed (`PR #212`); Phase 4 zero-deviation rehearsal closed `DEV-01`..`DEV-05` (`PR #213`); paid external audit deferred; `DR-017` (`D6-OD-13` zero-cost baseline & Phase 4 risk acceptance) confirmed by Owner | [`DECISIONS.md`](DECISIONS.md) (`DR-016`, `DR-017`), [`assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md), [`security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md`](security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md) |
| **OD-5B** | Phase 4.5 (Stage 1) | **Closed (`DR-018`, 2026-12-27 — PR `#216` merged):** Authorized Solana Testnet Scope A (`TN-D-1`, `TN-D-4`, `TN-D-5`, `TN-BSC-GATES`); live deployment & telemetry verified in [`TESTNET.md`](TESTNET.md) (`PR #217`) | [`decisions/GY-TN-SCOPE-A-AUTH-001.md`](decisions/GY-TN-SCOPE-A-AUTH-001.md) |
| **OD-5C** | **Phase 4.5 (ACTIVE)** | Authorize paid cloud/KMS/Keychain & private RPC provisioning (`P4.5.9` / `ORACLE-003` Gates #2–#3), live `OWN-14` custodian roster, and external security audit engagement vs. formal risk-acceptance sign-off on frozen `v1.2.0` (`P4.5.10`) | [`ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md`](ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md) |
| **OD-6** | Phase 5 (**LOCKED**) | **Locked behind Phase 4.5 Exit Gate:** Authorize `KEYS-003` Mainnet key ceremony, Squads signers/threshold, `GY_CLAIMS_ACTIONABILITY_GATE=ON`, and Mainnet v1.0 launch | [`PRE_MAINNET_CHECKLIST.md`](PRE_MAINNET_CHECKLIST.md) (`KEYS-003`) |
| **OD-7** | Phase 6 | Approve Salvor Bots deployment/SOL-fee specification (fee amount, treasury, refund rules, governance authority) before implementation | [`GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md) §7.3 |

---

## 5. Master Execution Tracker

### Phase 0 — M1 Closeout
- [x] Execute M1 Stages 1–15 live on local Mainnet-fork (`M1-RUN-2026-12-23-06`) and merge PR `#191` (`main @ 528d854`)
- [x] Destroy temporary Vultr VM `gy-m1-fork`
- [x] Close superseded Draft PR `#190`
- [x] Complete Owner Decision `OD-1` (Path 0A explicit waivers on `DEV-01`..`DEV-05`, gated on Phase 4 rehearsal) and sign M1 Acceptance Record ([`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) / `DR-013`)
- [x] Record owner disposition on `D-16`, `G-18b` (`UNAVAILABLE`), and `OWN-13` (Console PR `#13`/`#14` `CLOSED UNMERGED / RETIRED`; Console `O7` dust-threshold reference carried to Phase 2 `P2.3`) (`OD-2` / `DR-013`)
- [ ] Revoke temporary M1 credentials (`M1_FORK_SSH_KEY`, and `GY_GITHUB_PAT` once no longer needed) after M1 closeout PR merges

### Phase 1 — Protocol Security Hardening (`graveyield-protocol`)
- [x] **P1.1 [CRITICAL]:** Patch Ed25519 CPI-spoofing bypass in `grave-scanner/src/attestation.rs` + adversarial regression tests (PR `#194`, `a2820f1`)
- [x] **P1.2 [HIGH]:** Add on-chain WSOL orientation handling/guard in `grave-scanner/src/adapters/raydium_v4.rs` (PR `#196`, `15b56b5`)
- [x] **P1.3 [HIGH]:** Implement owner-approved oracle-attested `GY_SNAP1` snapshot Merkle root + min LP burn floor (`OD-3` Option A / `DR-014`, PR `#197`)
- [x] **P1.4 [HIGH]:** Fix `salvage_pool.rs` `_swap_output` slippage bypass, cross-pool `vault_authority` ATA isolation, and stranded rent (PR `#195`, `6e0f19f`)
- [x] **P1.5 [MEDIUM]:** Fix dust threshold unit mismatch (quote lamports vs raw memecoin) & 100%-withdrawal `memecoin_reserve == 0` guard (PR `#195`, `6e0f19f`)
- [x] **P1.6 [MEDIUM]:** Fix UNCX locker marker dust-to-PDA DoS in `grave-scanner/src/adapters/locker.rs` (PR `#194`, `a2820f1`)
- [x] **P1.7 [MEDIUM]:** Pre-seed `protocol_treasury` in `vault::initialize`, add `withdraw_protocol_treasury`, retire `GOV-001` (2-step authority + 72h timelock queue/execute/cancel), enforce Mainnet threshold floors (PR `#198`, `DR-015` / `OD-4` Option A)
- [x] **P1.8 [LOW]:** Add Error `7022` (and all Phase 1 error codes) to SDK (PR `#199`, `d1fa045`) and re-pin `3.0.10`/`v0` ELFs in `provenance.manifest.json` (PR `#198`, `ebb9cae`)
- [x] **P1.8 (Owner CI Follow-Up):** Wired `m1-fork-tooling-and-evidence` job into `.github/workflows/ci.yml` (`PR #207`, `16/16` unit tests + `PASS` on retained M1 Stage 15 bundle)

### Phase 2 — Off-Chain Runtime, Indexer & Console Hardening
- [x] **P2.1:** Fix all 6 `salvor-bots` bugs (`BigInt` sim/errors, `remainingAccounts`, partial-LP Jupiter quote, v0 ALT tx, N1 `forbiddenAccounts`, `c1Precompile` + filtered `getProgramAccounts`) + `local-mainnet-fork` enum (salvor-bots PR `#44`, `15615de`; protocol PR `#199`, `d1fa045`)
- [x] **P2.2:** Fix all 3 `grave-indexer` bugs (`verify.ts` `indeterminate`, `issue.ts` `fetchRecentSlotHash`, `ingest.ts` rewind/provenance) + update `vendor/protocol` (grave-indexer PR `#76`, `15133cd`)
- [x] **P2.3:** Fix both `graveyield-console` LP-claim bugs (`reconcileClaimRecord` `PublicKey`, `onApproveAndSubmit` deps + ESLint) + telemetry RPC, NS-3 `deployedAt`, dust display, `sweep_dust`/`7022` (graveyield-console PR `#34`, `937407d`)
- [x] **P2.4:** Align Solana tx `v1` (`SIMD-0385`) fallback across `launchPriceAttestation.ts` / `client.ts` (protocol PR `#199`, `d1fa045`; salvor-bots PR `#44`, `15615de`) and pass full cross-repo local Mainnet-fork E2E (`indexer → bots → console`) with fixes merged in `salvor-bots` PR `#45` (`4327988`) & `graveyield-console` PR `#35` (`8c0b47b`) — Phase 2 exit gate **satisfied** (`GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved; evidence: [`evidence/p2_4/P2-4-E2E-2026-12-26/`](../evidence/p2_4/P2-4-E2E-2026-12-26/README.md))

### Phase 3 — Operational Acceptance & Audit Freeze
- [x] D5 operational acceptance (`DR-012` / `GY-D5-OD7-ACCEPTANCE-001.md`: `9/9 CLOSED`, `PASS_WITH_QUALIFICATIONS`, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`)
- [x] **P3.1:** Complete D6 Salvor no-claim watchlist read-only audit (`PASS_WITH_NON_BLOCKING_NOTES`, 0 blocking code gaps, `385 pass / 68 PG-skip / 0 fail`; [`assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md`](assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md)) and live local-fork drill (`graveyield-console` PR `#36`, Run `51932790528` **PASS**; operational activation remains gated on owner inputs & `OD-5` / `D6-OD-13`)
- [x] **P3.2:** Zero-cost `ORACLE-003` 3-domain hosted oracle service (`activity_oracle` C1, `launch_price_oracle` C2, `snapshot_oracle` `GY_SNAP1`, Solana Keychain backend, `< 512`-slot freshness alerts, fail-closed HTTP `503`; `grave-indexer` PR `#77` `da00fe2`) + custody/72h-timelock rotation runbook, `OWN-14` template & wire-level 3-key rotation drill ([`ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md`](ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md); `ORACLE-003` `🟥` → `🟡`; live paid cloud/KMS provisioning, live `OWN-14` handles & live validator clock-warp drill deferred to Phase 4/5)
- [x] **P3.3:** Confirm Pyth v1.0 vs v1.1 scope (`OD-5` / `DR-016`, 2026-12-26 — Owner approved **Option 1**: `ORACLE-001` sole Mainnet v1.0 C2 mechanism, Pyth `GY-TN-PYTH-001` formally deferred to v1.1; [`decisions/GY-OD5-PYTH-SCOPE-001.md`](decisions/GY-OD5-PYTH-SCOPE-001.md))
- [x] **P3.4:** Initial `v1.0.0` freeze (`graveyield-protocol@6e49562`, `grave-indexer@da00fe2`) superseded by `v1.1.0` post-pre-audit baseline (`graveyield-protocol@3c1a474`, `grave-indexer@632f244`, `salvor-bots@5b1f759` [PR `#46` merge `2c3ebc1`]), verified `PRE_MAINNET_CHECKLIST.md` (zero `🟥` blockers except `KEYS-003`; `list-pre-mainnet-todos.sh`: 6 v1.1-only markers), and updated [`security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md`](security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md) (paid external audit deferred by Owner under `OD-5`)

### Phase 4 — Internal Pre-Audit Closeout, Zero-Cost Verification & Final Rehearsal
- [x] Complete Zero-Cost Deep Internal Pre-Audit & remediate all 27 confirmed valid findings across `graveyield-protocol` (`#208`, `#209`), `grave-indexer` (`#78`), and `salvor-bots` (`#46`) with 100% CI + hostile adversarial `APPROVE` (paid external audit deferred by Owner)
- [x] Complete zero-cost post-pre-audit code syncs (`salvor-bots` PR `#47` `c2c6d73` + `grave-indexer` PR `#79` `4d4c68b`) and live local `solana-test-validator 3.0.10` 72h clock-warp 3-key oracle rotation drill (`graveyield-protocol` PR `#212` `aa7c9ec`, closing `GY-OPS-ORACLE-003` §7 Gate #1)
- [x] Pass clean Final Pre-Mainnet Fork Rehearsal closing `DEV-01`..`DEV-05` (`scripts/ops/phase4_zero_deviation_rehearsal.mjs`, [`assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md), `DR-017` merged via PR `#213`)

### Phase 4.5 — Solana Testnet Phase (CURRENT ACTIVE PHASE)
- [x] **P4.5.1 (Category A Prep):** Built `scripts/testnet/` (`cluster_guard.mjs` pinned to `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, `provenance.manifest.json`, `verify_testnet_scope_a.mjs`, `initialize_testnet_scope_a.mjs`, and `9/9` offline `testnet_prep.test.mjs` unit tests) and reconciled [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md) (`PR #215`)
- [x] **P4.5.2 (Owner Gates `OD-5B` / `DR-018`):** Recorded Owner sign-off ([`decisions/GY-TN-SCOPE-A-AUTH-001.md`](decisions/GY-TN-SCOPE-A-AUTH-001.md)) on `TN-D-1`, `TN-D-4`, `TN-D-5`, `TN-BSC-GATES`, and Cargo `testnet` feature (`PR #216`)
- [x] **P4.5.3 (Testnet Scope A Execution):** Deployed & initialized `grave_scanner` (`HdQCYsms…`) + `grave_vault` (`5hsG8qUi…`) on Solana Testnet (`--arch v3` / `Agave v4.5.1`), verified ELF byte parity & live readbacks, published [`TESTNET.md`](TESTNET.md), and ran `B-RO` Scope C check (`0/4` executable) (`PR #217`)
- [x] **P4.5.4 (Read-Only Telemetry):** Verified `grave-indexer` & `graveyield-console` read-only telemetry against live Solana Testnet (`GY_CLAIMS_ACTIONABILITY_GATE=OFF` & `GY_FLEET_DEPLOY_GATE=OFF` preserved; [`TESTNET.md`](TESTNET.md) §6)
- [x] **P4.5.5 (5-Repo Alignment & Audit Hardening):** Completed full 5-repo security audit & merged all 22 Fix-Now remediations (`site#8/#9`, `indexer#81/#82`, `bots#48`, `console#40/#41`, `protocol#219`; `0` Critical/High code defects open)
- [ ] **P4.5.6 (Live Governance & 72h Timelock Drill — Zero-Cost):** Execute live 72h wall-clock `DR-015` oracle rotation on Testnet (`8zFoYg…` → `EqAY39…`/`5tx2Fs…`/`BeZZXz…`), `emergency_pause`/unpause, `cancel_config_update`, `withdraw_protocol_treasury`, 2-step `propose_authority` → `accept_authority`, and Squads M-of-N multisig rehearsal
- [ ] **P4.5.7 (Multi-Day Live Testnet Soak — Zero-Cost):** Run 5–7 day continuous Testnet soak with Testnet-targeted Console preview (gates `OFF`), scheduled `grave-indexer` telemetry, and D6 PostgreSQL + webhook alerting verification
- [ ] **P4.5.8 (Pre-Freeze Engineering & `v3` CI Pipeline):** Ship `salvor-bots` Keychain/KMS signer (`BOT-01`), live rent query (`BOT-05`), MEV/v1 tx evaluation (`BOT-06`), paired `PROTO-10` SDK exports, final Rust guards (`PROTO-07`, `PROTO-08`) + hygiene (`PROTO-11`/`12`), `SIMD-0500` `--arch v3` CI builds, and Console/Site edge hardening (`CON-06`, `CON-07`, `SITE-02`)
- [ ] **P4.5.9 (Production Custody & Infra Provisioning — `OD-5C`):** Provision live KMS/Solana Keychain gateways for all 3 oracles + `salvor-bots` (`ORACLE-003` Gate #2), finalize `OWN-14` custodian sign-off & freshness alerting (`ORACLE-003` Gate #3), hardware-backed Squads M-of-N multisig, and private RPCs
- [ ] **P4.5.10 (Final `v1.2.0` Freeze, Re-Verify & Audit — `OD-5C`):** Build & verify frozen `v1.2.0` (`--arch v3`) ELFs on Testnet + zero-deviation local Mainnet-fork rehearsal, complete external security audit (or explicit Owner risk-acceptance sign-off), and clear all non-`KEYS-003` blockers in [`PRE_MAINNET_CHECKLIST.md`](PRE_MAINNET_CHECKLIST.md)

### Phase 5 — Mainnet Ceremony & Controlled Launch (`v1.0` Raydium V4)
- [ ] Execute `KEYS-003` fresh Mainnet key ceremony & pin Mainnet ELF digests
- [ ] Deploy to Mainnet-Beta, transfer authorities to Squads multisig + 72h timelock, register KMS oracles
- [ ] Launch guarded Raydium V4 Mainnet rollout, enable Console LP claims, update `graveyield-site` with Mainnet IDs & audit report

### Phase 6 — Post-Launch Expansion (`v1.1+`)
- [ ] Author & obtain owner approval for Salvor Bots Mainnet deployment + SOL-only fee architecture specification (`OD-7`)
- [ ] Implement & audit v1.1 multi-AMM adapters (`CPI-002`..`CPI-008`, `KEYS-001`: Raydium CLMM, Orca Whirlpool, PumpSwap, Meteora)
- [ ] Expand on-chain C5 locker adapters (`LOCKER-002`: Streamflow, PinkSale, Team Finance) & refine `KEYS-002`
