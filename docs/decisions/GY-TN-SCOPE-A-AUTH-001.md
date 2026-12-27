# GY-TN-SCOPE-A-AUTH-001 — Owner Decision `OD-5B` (`P4.5.2`): Solana Testnet Scope A Authorization (`TN-D-1`, `TN-D-4`, `TN-D-5`, `TN-BSC-GATES`) & Cargo `testnet` Build Strategy (`DR-018`)

- **Decision ID:** `GY-TN-SCOPE-A-AUTH-001`
- **Register Entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-018`)
- **Roadmap Workstream:** Phase 4.5 — **`P4.5.2`** (Owner Decision **`OD-5B`**)
- **Date:** 2026-12-27 (`UTC+8`)
- **Owner / Approver:** `sethoshi18`
- **Status:** **OWNER APPROVED — `P4.5.2` (`OD-5B`) CLOSED; `P4.5.3` SCOPE A EXECUTION UNBLOCKED**
- **Execution Classification:** Category A record (governance & build-configuration PR — zero public-cluster RPC calls, zero deployment, zero transactions in this PR)
- **Companion Records:** [`../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) (v2.1 Phase 4.5), [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md), [`GY-OD5-PYTH-SCOPE-001.md`](GY-OD5-PYTH-SCOPE-001.md) (`DR-016`), [`../DECISIONS.md`](../DECISIONS.md) (`DR-017`)

---

## 1. Binding Owner Decisions (`OD-5B` — Approved 2026-12-27)

Protocol owner `sethoshi18` has explicitly approved all four Phase 4.5 Testnet Scope A gates and the build-time `declare_id!` strategy:

### 1.1 `TN-D-1` — Scoped Public Solana Testnet Boundary Exception
- **Authorized Cluster:** Solana Testnet (`genesisHash = 4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`).
- **Authorized Categories:**
  - **Category `B-RO`:** Post-deploy Scope A account/config/treasury readback verification (`scripts/testnet/verify_testnet_scope_a.mjs`), Scope C external-program availability probe (`Raydium V4`, `Jupiter v6`, `OpenBook`, `UNCX`), and `P4.5.4` read-only telemetry checks.
  - **Category `B-SC` (Scope A only):** Program deployment (`grave_scanner`, `grave_vault`) and one-time `initialize` (`ProtocolConfig` + `protocol_treasury` 0-byte rent pre-seed).
- **Explicitly Excluded:** Scope B fixture-AMM salvage execution (`TN-D-2` remains blocked), Scope C live Testnet salvage lifecycle transactions, any Pyth integration (`DR-016`), any paid infrastructure/RPC/KMS provisioning, and any Mainnet-Beta mutation (`OD-6` / `KEYS-003`).

### 1.2 `TN-D-4` — Fresh Dedicated Testnet Public Keys (7 Roles)
All 7 Testnet keypairs were freshly generated locally by the Owner (`sethoshi18`), encrypted and held strictly in Owner custody outside git. Zero NS-3 Devnet keys are reused, and all 7 roles (including the 3 `ORACLE-003` signing domains) are mutually distinct:

| Role | Testnet Public Key (`TN-D-4`) | Custody / Purpose |
| --- | --- | --- |
| `deployer` | `6pjjhuDBd1SrWSHtqW9gNnzyaYYmDLaq9UivQuqzuU6T` | Testnet fee payer & upgrade authority (free Testnet SOL) |
| `scannerProgramId` | `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG` | Fresh `grave_scanner` Testnet program ID |
| `vaultProgramId` | `5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o` | Fresh `grave_vault` Testnet program ID |
| `governanceAuthority` | `8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW` | `ProtocolConfig.authority` for both Testnet programs |
| `activityOracle` | `EqAY39BwnaiXW5VaFVYusF61nMctkGrpDL8McfpsaPK3` | Criterion 1 (`C1`) Testnet oracle domain |
| `launchPriceOracle` | `5tx2FsKa43frKYow267TUzkD99KKBuSGmYHWsxyC4ziH` | Criterion 2 (`C2` / `ORACLE-001`) Testnet oracle domain |
| `snapshotOracle` | `BeZZXzomHbk4N8Hdig2ibRwXfXHggkTq4SunfJHYyRGu` | `GY_SNAP1` (`DR-014`) Testnet snapshot oracle domain |

### 1.3 `TN-D-5` — Testnet RPC Endpoint
- **Selected Endpoint:** `https://api.testnet.solana.com` (Solana official public Testnet HTTPS RPC; zero cost, no API key required; passes `assertTestnetRpcUrl`).

### 1.4 `TN-BSC-GATES` — Per-Action Scope A `B-SC` Authorization
Owner explicitly authorizes the following two discrete state-changing actions on Solana Testnet (free Testnet SOL only) for **`P4.5.3`**:
1. **Action A (Deploy):** Compile deterministic `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` Testnet ELFs using `--features testnet` and deploy `grave_scanner` (`HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG`) and `grave_vault` (`5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o`) to Solana Testnet.
2. **Action B (Initialize):** Execute `scripts/testnet/initialize_testnet_scope_a.mjs --confirm-testnet-bsc` (with `GY_TESTNET_TND1_AUTHORIZED=YES` and `GY_TESTNET_BSC_AUTHORIZED=YES`) to initialize both `ProtocolConfig` PDAs and pre-seed `protocol_treasury` (`>= 890,880` lamports).

---

## 2. Deterministic Testnet Build Strategy (Zero Breakage to `ns3_sync.test.mjs`)

To build deterministic `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` Testnet ELFs without modifying `Anchor.toml` or breaking `scripts/devnet/test/ns3_sync.test.mjs`:

1. **Cargo feature forwarding:**
   - `programs/grave-scanner/Cargo.toml` adds `testnet = []`.
   - `programs/grave-vault/Cargo.toml` adds `testnet = ["grave-scanner/testnet"]` so `grave_vault`'s compile-time `seeds::program = grave_scanner::ID` reference automatically embeds `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG` whenever `--features testnet` is active.
2. **Isolated `testnet_id.rs` includes:**
   - `programs/grave-scanner/src/lib.rs` and `programs/grave-vault/src/lib.rs` gate their existing NS-3 `declare_id!` literals with `#[cfg(not(feature = "testnet"))]` and add `#[cfg(feature = "testnet")] include!("testnet_id.rs");`.
   - The fresh Testnet `declare_id!` literals live in `programs/grave-scanner/src/testnet_id.rs` and `programs/grave-vault/src/testnet_id.rs`.
3. **Isolated build output directory:**
   - Default `cargo build-sbf`, `anchor build`, `cargo test`, `fork-harness`, and `ns3_sync.test.mjs` remain 100% unchanged and continue producing the exact NS-3 `v1.1.0` Devnet ELFs.
   - Testnet ELFs compile into `target/deploy-testnet/` via `cargo build-sbf --sbf-out-dir "$REPO_ROOT/target/deploy-testnet" -- --features testnet`.

---

## 3. Preserved Invariants & Explicit Non-Authorization

- **Standing locks unchanged:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `GY_FLEET_DEPLOY_GATE=OFF` remain locked across all committed repositories.
- **Zero Pyth (`DR-016`):** No Pyth crates, feeds, or runtime dependencies enter Testnet Scope A or Mainnet v1.0.
- **Zero paid provisioning:** Zero paid cloud VMs, RPC plans, KMS accounts, or external audits are authorized.
- **Mainnet strictly unauthorized (`OD-6`):** Testnet Scope A authorization does **not** authorize `KEYS-003`, Squads Mainnet multisig cutover, or any Mainnet-Beta transaction or deployment.
