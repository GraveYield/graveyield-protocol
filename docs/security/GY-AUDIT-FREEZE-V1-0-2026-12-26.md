# GY-AUDIT-FREEZE-V1-0 — v1.0 Security Baseline & Freeze Package (`P3.4` / Post-Pre-Audit `v1.1.0`)

- **Version:** 1.1.0 (Post-Internal-Pre-Audit Refresh)
- **Status:** INTERNAL PRE-AUDIT 100% CLOSED (27/27 MERGED) — PAID EXTERNAL AUDIT DEFERRED BY OWNER
- **Date:** 2026-12-26
- **Scope:** GraveYield `v1.0` Raydium AMM V4 (`grave_scanner`, `grave_vault`, `grave-snapshotter`, and `grave-indexer` Ed25519 oracle boundary)
- **Governing Decisions:** `DR-012` (D5 acceptance), `DR-013` (`OD-1`/`OD-2` M1 acceptance with Phase 4 waivers `DEV-01`..`DEV-05`), `DR-014` (`GY_SNAP1` snapshot Merkle root + min LP burn floor), `DR-015` (2-step authority + 72h timelock retiring `GOV-001`), `DR-016` (`OD-5` Option 1 — `ORACLE-001` sole Mainnet v1.0 C2 mechanism; Pyth deferred to v1.1)
- **Non-Authorization Boundary:** Freezing this post-pre-audit commit baseline records the verified v1.0 security state only. It does **not** authorize paid external audit, paid cloud/KMS provisioning, live `KEYS-003` Mainnet key ceremony, or Testnet/Mainnet launch (`OD-6`). `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged across all committed repositories.

---

## 1. Frozen Commit SHAs & Audit Scope

### Repository Commit Baseline

All on-chain Rust programs, SDK wire builders, snapshotter logic, and hosted oracle boundary code are pinned at the following merged post-internal-pre-audit `main` commits (superseding the initial `v1.0.0` `P3.4` freeze at `graveyield-protocol@6e49562` / `grave-indexer@da00fe2`; this docs-only `v1.1.0` refresh sits directly on top of `3c1a47410c18f4e3dbe8f1568efd48869859002b` with zero Rust, TypeScript, SDK, lockfile, or workflow changes):

| Repository | Frozen `main` Commit SHA | Role in External Audit |
| --- | --- | --- |
| **`GraveYield/graveyield-protocol`** | `3c1a47410c18f4e3dbe8f1568efd48869859002b` (PR `#208` + `#209`) | **Primary Audit Target:** `grave_scanner`, `grave_vault`, `grave-snapshotter`, Ed25519 attestation boundary, Raydium V4 & Jupiter v6 CPIs, Merkle LP claiming, 72h timelocked governance |
| **`GraveYield/grave-indexer`** | `632f244ea37c758eea17c5c3956f60db6ff6a46d` (PR `#78`) | **Oracle Boundary Target:** 3-domain Ed25519 signers (`112B` C1, `168B` C2, `192B` `GY_SNAP1`), `SolanaKeychainSignerBackend`, `< 512`-slot freshness monitor, fail-closed HTTP `503` service |
| **`GraveYield/salvor-bots`** | `5b1f7591ee9d4303ef47f1c72c404ed4d13a7546` (`main`, post-PR `#46` merge `2c3ebc1`) | **Context / Off-Chain Caller:** v0 ALT salvage submission, partial-LP Jupiter quoting, N1 route account vetting (not in primary on-chain audit scope) |
| **`GraveYield/graveyield-console`** | `78076dbcac8a61d03d754f7dba1f417ba84c2252` | **Context / LP Claim UI:** Merkle LP claim submission & `ClaimRecord` reconciliation (`GY_CLAIMS_ACTIONABILITY_GATE=OFF`; not in primary on-chain audit scope) |

### Primary Rust Audit Footprint (`graveyield-protocol@3c1a474`)

| Crate / Directory | Rust Source Files | Total Lines | Primary Security Surface |
| --- | ---: | ---: | --- |
| `programs/grave-scanner/src/` | 28 | 7,713 | Raydium V4 layout & WSOL orientation, Ed25519 C1 (`112B`) & C2 (`168B`) precompile verification, UNCX locker PDA introspection, 2-step authority & 72h timelock governance |
| `programs/grave-vault/src/` | 26 | 6,823 | `GY_SNAP1` (`192B`) snapshot attestation verification, `salvage_pool` Raydium V4 withdraw & Jupiter v6 swap CPIs, slippage ceiling & N1 route vetting, 40/40/20 settlement, Merkle LP claims, `sweep_dust`, `withdraw_protocol_treasury`, 2-step authority & 72h timelock governance |
| `snapshotter/src/` | 11 | 6,492 | Deterministic sorted-pair Merkle tree builder, proof generator, sealed `SnapshotArtifact` integrity verifier |
| **Total Primary Rust Scope** | **65** | **21,028** | **All v1.0 Mainnet on-chain & snapshot trust-critical Rust code** |

**Explicit v1.0 Exclusions (Out of Scope / Fail-Closed):**
- Multi-AMM v1.1 adapters (`raydium_clmm`, `orca_whirlpool`, `pumpswap`, `meteora`) are stubbed and fail-closed (`AmmAdapterUnimplemented` / `AmmCpiUnimplemented` / `UnsupportedAmm`).
- Pyth oracle integration (`GY-TN-PYTH-001`) is formally deferred to v1.1 (`DR-016`); zero Pyth code exists in v1.0.

---

## 2. Deterministic Build Toolchain & Pinned ELF Digests

Exact build inputs and verified SHA-256 ELF digests from [`../../scripts/devnet/provenance.manifest.json`](../../scripts/devnet/provenance.manifest.json):

| Field | Pinned Value |
| --- | --- |
| **Solana CLI** | `3.0.10` |
| **Platform Tools** | `1.54` (`sha256: fcc41631c7f77561bf5412218bf297501dccf0305ea280f338f0ace2aab9f31e`) |
| **SBPF Target** | `v0` (`e_machine: 263`, `e_flags: 0`) |
| **`target/deploy/grave_scanner.so`** | `9c203bfd36daf53db394905ae3ccca7b3326dc0c1d5d0051219b5bc6316beecc` |
| **`target/deploy/grave_vault.so`** | `9148c6f7bac33c2bff226d58ae4549315bc3d74c1f3af9ec56eefc26b267d543` |

Auditors can reproduce byte-identical ELFs using the pinned toolchain above and cross-check via `scripts/devnet/ns3_check_provenance.mjs`.

---

## 3. `PRE_MAINNET_CHECKLIST.md` Gate Verification & `PRE-MAINNET-TODO` Inventory

### Checklist Blocker Gate (`docs/PRE_MAINNET_CHECKLIST.md`)

- **Blocking (`🟥`) rows remaining:** **1** — **`KEYS-003`** ONLY (Mainnet program keypair ceremony in `programs/grave-scanner/src/lib.rs` and `Anchor.toml`, intentionally deferred to Phase 5 `OD-6` after Phase 4 verification sign-off).
- **Retired (`✅`) v1.0 blockers:** `LOCKER-001`, `ORACLE-001`, `ORACLE-002`, `CPI-010`, `SLIP-001`, `DUST-001`, `GOV-001`.
- **Medium (`🟡`) operational gate:** `ORACLE-003` (zero-cost Solana Keychain engineering, runbook & wire-level 3-key rotation drill complete in `P3.2`; live paid cloud/KMS provisioning, live `OWN-14` handles & live `solana-test-validator` clock-warp drill deferred to Phase 4/5).
- **v1.1 / tracking rows (`🟧` / `🟡` / `⬜`):** `CPI-002`..`CPI-008`, `KEYS-001`, `KEYS-002`, `LOCKER-002` (all post-v1.0 expansion items).

### Verbatim `scripts/list-pre-mainnet-todos.sh` Inventory (`6` Total Markers)

Zero `PRE-MAINNET-TODO` markers remain in any active v1.0 Raydium V4 execution path. All 6 remaining markers map strictly to v1.1 items:

```text
PRE-MAINNET-TODO inventory (6 total)
============================================

[CPI] (4)
  programs/grave-scanner/src/adapters/meteora.rs:22:/// PRE-MAINNET-TODO(CPI): Meteora DLMM/Dynamic AMM pool layout parsing | reverts: AmmAdapterUnimplemented | verify: against Meteora SDK
  programs/grave-scanner/src/adapters/orca_whirlpool.rs:20:/// PRE-MAINNET-TODO(CPI): Orca Whirlpool layout parsing + token-vault reserve aggregation | reverts: AmmAdapterUnimplemented | verify: against Whirlpool SDK and mainnet pool fixtures
  programs/grave-scanner/src/adapters/pumpswap.rs:20:/// PRE-MAINNET-TODO(CPI): PumpSwap pool layout parsing | reverts: AmmAdapterUnimplemented | verify: against PumpSwap SDK and mainnet pool fixtures
  programs/grave-scanner/src/adapters/raydium_clmm.rs:21:/// PRE-MAINNET-TODO(CPI): Raydium CLMM pool layout parsing + tick-range reserve calculation | reverts: AmmAdapterUnimplemented | verify: against mainnet pool fixtures and Raydium CLMM SDK

[KEYS] (2)
  programs/grave-scanner/src/constants.rs:45:/// PRE-MAINNET-TODO(KEYS): replace flat threshold with percent-of-original-supply or incinerator-balance check | reverts: PoolNotEligible | verify: against historical pool burn distributions
  programs/grave-scanner/src/adapters/meteora.rs:17:/// PRE-MAINNET-TODO(KEYS): confirm Meteora DLMM mainnet program ID and add Dynamic AMM variant | reverts: UnsupportedAmm if owner mismatch | verify: against Meteora SDK constants
```

---

## 4. Priority Audit Focus Areas & Supporting Documentation

Auditors should prioritize adversarial review of the following Phase 1–3 security boundaries:

1. **Ed25519 Precompile & CPI-Spoofing Boundary (`P1.1`, `ORACLE-001`/`ORACLE-002`/`DR-014`):** Instruction sysvar introspection in `grave-scanner/src/attestation.rs` (`112B` C1, `168B` C2) and `grave-vault/src/attestation.rs` (`192B` `GY_SNAP1`), ensuring top-level `ed25519_program` verification, exact message/pubkey binding, and `< 512`-slot `SlotHashes` anchoring.
2. **Raydium V4 Orientation & UNCX Locker Introspection (`P1.2`, `P1.6`, `LOCKER-001`):** `coin_mint`/`pc_mint` WSOL orientation guard in `grave-scanner/src/adapters/raydium_v4.rs` and `grave-vault/src/instructions/salvage_pool.rs`, plus UNCX marker PDA dust-to-PDA DoS resistance in `grave-scanner/src/adapters/locker.rs`.
3. **Salvage Settlement, Slippage Ceiling, N1 Route Vetting & Dust Sweep (`P1.3`–`P1.5`, `SLIP-001`, `DUST-001`):** `GY_SNAP1` Merkle root + `min_lp_burn_amount` floor, post-withdraw slippage ceiling enforcement before Jupiter CPI, cross-pool `vault_authority` ATA isolation, N1 forbidden-account checks, 100%-withdrawal `memecoin_reserve == 0` guard, and permissionless one-shot `sweep_dust`.
4. **Governance Timelock & Treasury Custody (`P1.7`, `DR-015`, `GOV-001`):** 2-step `pending_authority` transfer, 72-hour timelocked `PendingConfigUpdate` queue/execute/cancel across both programs, immediate `emergency_pause`, `protocol_treasury` rent pre-seed, `withdraw_protocol_treasury`, and Mainnet threshold floors.
5. **Oracle Operational Boundary (`ORACLE-003`, `DR-016`):** Residual `ORACLE-001` trust boundary mitigated operationally via Solana Keychain 3-domain separation, freshness alerts, and 72h timelocked rotation.

### Reference Documentation Index

- **Threat Model & Attack Battery:** [`../ADVERSARY.md`](../ADVERSARY.md)
- **Pre-Mainnet Blocker Checklist:** [`../PRE_MAINNET_CHECKLIST.md`](../PRE_MAINNET_CHECKLIST.md)
- **Decision Register (`DR-001`–`DR-017`):** [`../DECISIONS.md`](../DECISIONS.md)
- **Phase 4 Zero-Deviation Fork Rehearsal (`DEV-01`..`DEV-05`):** [`../assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](../assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md)
- **Hosted Oracle Custody & 72h Rotation Runbook:** [`../ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md`](../ops/GY-OPS-ORACLE-003-Custody-and-Rotation-Runbook.md)
- **Manual Locker Screening Runbook (`v1.1.0`):** [`../ops/GY-OPS-RB-05.md`](../ops/GY-OPS-RB-05.md)
- **Prior Internal Security Baseline & Findings Register:** [`PHASE5_BASELINE_REPORT.md`](PHASE5_BASELINE_REPORT.md), [`PHASE5_FINDINGS_REGISTER.md`](PHASE5_FINDINGS_REGISTER.md), [`PHASE5_COVERAGE_MATRIX.md`](PHASE5_COVERAGE_MATRIX.md)
- **Phase 2 Cross-Repo E2E Evidence:** [`../../evidence/p2_4/P2-4-E2E-2026-12-26/README.md`](../../evidence/p2_4/P2-4-E2E-2026-12-26/README.md)
- **D6 Watchlist Read-Only Audit (`P3.1`):** [`../assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md`](../assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md)
- **Roadmap v2.0:** [`../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md)

---

## 5. Known Open Items & Phase 4/5 Gate Conditions

1. **Phase 4 Zero-Deviation Fork Rehearsal (`DR-013` Waivers `DEV-01`..`DEV-05`):** **CLOSED (`2026-12-27`, `PASS`)** via `scripts/ops/phase4_zero_deviation_rehearsal.mjs` on the exact post-pre-audit CI-pinned `v1.1.0` `3.0.10`/`v0` ELFs (`9c203bfd…` / `9148c6f7…`); see [`../assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](../assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md).
2. **`ORACLE-003` / `OWN-14` Live Infrastructure (Phase 5):** §7 Gate #1 (live local `solana-test-validator 3.0.10` 72h clock-warp 3-key rotation drill) is **CLOSED** (`PR #212`, `aa7c9ec`); paid cloud/Solana Keychain KMS provisioning and live `OWN-14` custodian/payer handles remain deferred to Phase 5.
3. **D6 Operational Activation (`OD-5` / `D6-OD-13`):** Zero-cost read-only audit + local-fork drill baseline recorded under `DR-017`; live operational activation remains fail-closed pending owner-supplied inputs and live `d6-a-6-10-drill.yml` dispatch.
4. **Mainnet Key Ceremony (`KEYS-003` / `OD-6`):** Fresh Mainnet program keypairs, Squads M-of-N authority transfer, and `GY_CLAIMS_ACTIONABILITY_GATE=ON` require separate explicit Owner Mainnet Authorization in Phase 5.

---

## 6. Owner Phase 4 Verification & Risk-Acceptance Sign-Off (`OD-5` / `DR-017`)

| Field | Value |
| --- | --- |
| **External Third-Party Audit** | `DEFERRED_BY_OWNER` (Zero-Cost Deep Internal Pre-Audit 100% Closed 2026-12-26: 27/27 valid findings remediated & merged) |
| **Post-Pre-Audit Baseline SHA** | `3c1a47410c18f4e3dbe8f1568efd48869859002b` (`graveyield-protocol`) + `632f244ea37c758eea17c5c3956f60db6ff6a46d` (`grave-indexer`) + `5b1f7591ee9d4303ef47f1c72c404ed4d13a7546` (`salvor-bots`, post-PR `#46` merge `2c3ebc1`) |
| **Phase 4 Verification Evidence** | `GY-OPS-ORACLE-003` §7 Gate #1 Live Clock-Warp Drill (`PR #212`, `PASS`) + `GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27` (`DEV-01`..`DEV-05` `5/5 CLOSED`, `PASS`) |
| **Owner Phase 4 Risk Acceptance (`OD-5` / `DR-017`)** | `PENDING_OWNER_SIGN_OFF` (confirmed upon Owner merge of `DR-017` Phase 4 closeout PR; covers `D6-OD-13` zero-cost baseline & Phase 4 risk acceptance; `OD-6` remains strictly unauthorized) |
