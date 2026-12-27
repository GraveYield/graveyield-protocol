# Solana Testnet Deployment Record — GraveYield Protocol (`P4.5.3`)

> **SCOPE A DEPLOYED & VERIFIED ON SOLANA TESTNET (2026-12-27).**
> Both `grave_scanner` and `grave_vault` (`v1.1.0` post-pre-audit codebase, compiled with `--features testnet --arch v3`) were deployed and initialized by the Owner under [`DR-018`](decisions/GY-TN-SCOPE-A-AUTH-001.md) (`TN-D-1`, `TN-D-4`, `TN-D-5`, `TN-BSC-GATES`) and independently verified read-only (`B-RO`) at slot **`481381338`** against `https://api.testnet.solana.com`.
>
> **Boundaries:** This is a **Solana Testnet Scope A record only**. It is **not** Mainnet approval (`OD-6`), **not** a Mainnet key ceremony (`KEYS-003`), **not** an external security audit, and **not** a Scope C live Raydium/Jupiter salvage on Testnet (see §5: `0/4` external AMM/router programs are executable on Testnet). Zero Pyth dependencies exist (`DR-016` remains deferred to v1.1).

---

## 1. Cluster & Governance Identity (`DR-018`)

| Parameter | Verified Value |
|---|---|
| Cluster | Solana Testnet (`https://api.testnet.solana.com`) |
| Genesis Hash | `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY` |
| Live Cluster Version (at verification) | `solana-core 4.5.0` (`feature-set: 1114245175`) |
| Verification Slot (`B-RO`) | `481381338` (byte parity at `481379440`; Scope C probe at `481371315`) |
| Build Toolchain | `platform-tools v1.54` (`sha256: fcc41631c7f77561bf5412218bf297501dccf0305ea280f338f0ace2aab9f31e`), `--features testnet --arch v3` (`Machine: Linux BPF`, `e_machine: 247`, `Flags: 0x3`) |
| Deploy CLI | Agave CLI `v4.5.1` (required for `SIMD-0500` sBPF `v3` deploys) |
| Live 0-Byte Rent-Exempt Floor | `329,600` lamports (`getMinimumBalanceForRentExemption(0)`) |

### `TN-D-4` Dedicated Testnet Public Keys (Zero NS-3 Devnet Key Reuse)

All seven keypairs were generated locally by the Owner outside Git and outside agent access:

| Role | Public Key |
|---|---|
| `deployer` (fee payer & initial upgrade authority) | `6pjjhuDBd1SrWSHtqW9gNnzyaYYmDLaq9UivQuqzuU6T` |
| `scannerProgramId` (`grave_scanner`) | `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG` |
| `vaultProgramId` (`grave_vault`) | `5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o` |
| `governanceAuthority` (`ProtocolConfig.authority`) | `8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW` |
| `activityOracle` (C1 — pending 72h `DR-015` rotation) | `EqAY39BwnaiXW5VaFVYusF61nMctkGrpDL8McfpsaPK3` |
| `launchPriceOracle` (C2 — pending 72h `DR-015` rotation) | `5tx2FsKa43frKYow267TUzkD99KKBuSGmYHWsxyC4ziH` |
| `snapshotOracle` (`GY_SNAP1` — pending 72h `DR-015` rotation) | `BeZZXzomHbk4N8Hdig2ibRwXfXHggkTq4SunfJHYyRGu` |

---

## 2. Verified On-Chain Deployment & ELF Byte Parity

Both deployed programs are `executable: true`, owned by `BPFLoaderUpgradeab1e11111111111111111111111`, with `exactByteParity: true` between the local deterministic `--arch v3` build artifacts (`scripts/testnet/provenance.manifest.json`) and the live on-chain `ProgramData` bytes.

| Field | `grave_scanner` | `grave_vault` |
|---|---|---|
| Program ID | `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG` | `5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o` |
| ProgramData PDA | `CTBSikCk5m9oJQrjcJrM85KydVDBfuiLTCUsWX6NTgzh` | `Hu4feThokkgxxjaAJAbftFrTK9e9bESyhces68cFqemn` |
| Upgrade Authority | `6pjjhuDBd1SrWSHtqW9gNnzyaYYmDLaq9UivQuqzuU6T` | `6pjjhuDBd1SrWSHtqW9gNnzyaYYmDLaq9UivQuqzuU6T` |
| ELF Size (bytes) | `352,824` | `444,992` |
| Local & On-Chain SHA-256 | `5121e3db024ae7dcdaa266c94c04895f187e76dcf48c56980295e50eb1dddd10` | `bb89c1316f70a3e5affb0523df1893500411eedfdb111f2e2731b6188b1874ab` |
| Deploy Slot (`finalized`) | `481379015` | `481379114` |
| Deploy Signature | `3FvVK1Lz34QDEaf65Ly8HquB1zXRz5jJnpPD5Z7L8Qkvxtg1DxhYNoZHz2nrG6JWdQyCTqGVjk8HiDqLtdjgAkVF` | `5tGoaoCMDnHyEGxPiFvRvoESLbxiS8WUyjH5XD91nWpNJDCrEHLszAYywYPkzoEgs8pXpFKMu6kf6AdLLBd38UM1` |
| Initialize Slot (`finalized`) | `481380076` | `481380080` |
| Initialize Signature | `5JfZnrxdMxZ3T4mv85NPNqVXxrzETXW3xyqYALAhLHvRbamUwmXFyDx22F7p6GoWGB25z4D8tCL8ubepNhttozdY` | `5XETDxY6Ux5NuukEMotsoMBFExAWdNBrM4CeN5AKi4H96KqiHNzwCF2sV9qMvhtQVaQbonB3PNDxPPwPiSZtCKkK` |

Remaining `deployer` balance at slot `481381338`: **`7.9357548` SOL** (`7,935,754,800` lamports; funded with `10.0` free Testnet SOL).

---

## 3. Decoded `ProtocolConfig` & `protocol_treasury` Readbacks (Slot `481381338`)

### `grave_scanner` `ProtocolConfig` (`EHwVwAVLPYq8SLq2QJ8mNxj4swgYW1wJRutRB2h2jqzh`)
- **Account metadata:** Owner `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG`, `252` bytes, `978,500` lamports, Anchor discriminator `cf5bfa1c98b3d7d1`, bump `255`.
- **Authority & timelock:** `authority = 8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW`, `pendingAuthority = 11111111111111111111111111111111`, `pendingAuthorityEta = 0`, `timelockSeconds = 259,200` (72h), `paused = false`.
- **Mainnet-parity thresholds:** `inactivitySeconds = 7,776,000` (90d), `priceCollapseBps = 9,900` (99%), `minTvlLamports = 500,000,000` (0.5 SOL), `anchorStalenessSeconds = 1,209,600` (14d), `lpBurnDustThreshold = 1,000`, `certTtlSeconds = 3,600` (1h).
- **Oracles (post-`initialize` default):** `activityOracle = 8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW`, `launchPriceOracle = 8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW`.

### `grave_vault` `ProtocolConfig` (`FQoNzCwZGefowtR8mTBJWvygLtQegTDE6YnU4RuBjYPR`)
- **Account metadata:** Owner `5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o`, `210` bytes, `870,350` lamports, Anchor discriminator `cf5bfa1c98b3d7d1`, bump `253`.
- **Authority & timelock:** `authority = 8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW`, `pendingAuthority = 11111111111111111111111111111111`, `pendingAuthorityEta = 0`, `timelockSeconds = 259,200` (72h), `emergencyPaused = false`.
- **Mainnet-parity splits & floors:** `lpHolderShareBps = 4,000` (40%), `salvorShareBps = 4,000` (40%), `protocolShareBps = 2,000` (20%), `maxPriorityFeeCeilingLamports = 1,000,000,000` (1 SOL), `maxSlippageBps = 300` (3%), `jupiterDustThresholdLamports = 666,666`, `minLpBurnBps = 100` (1.00%).
- **Oracle (post-`initialize` default):** `snapshotOracle = 8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW`.

### `protocol_treasury` PDA (`5zreeAZHd15UPdRUPjgAGA7Mi5trHvHff71Q2sCUE8oM`)
- **Account metadata:** Owner `11111111111111111111111111111111` (System Program), `0` bytes, bump `254`, **`329,600` lamports** — exact match to live `getMinimumBalanceForRentExemption(0) = 329,600`.

### Oracle Rotation Status (`DR-015` 72h Timelock)
By design, `initialize` sets `activity_oracle`, `launch_price_oracle`, and `snapshot_oracle` to `governanceAuthority`. Rotating them to the three dedicated `TN-D-4` oracle keys (`EqAY39…`, `5tx2Fs…`, `BeZZXz…`) is enforced on-chain by the 72-hour timelock (`queue_config_update` → wait `259,200`s → `execute_config_update`). Until that optional rotation completes, run `verify_testnet_scope_a.mjs --allow-initial-authority-oracles` to validate the initial post-deploy state (`oraclesRotated: false`).

---

## 4. Upstream Testnet Cluster Findings (Pre-Mainnet Intelligence)

Executing Phase 4.5 on live Solana Testnet surfaced two upstream Solana runtime changes ahead of Phase 5 Mainnet:

1. **`SIMD-0500` (sBPF `v0`/`v1`/`v2` Deployments Disabled):** Live Testnet (`solana-core 4.5.0`) rejects `v0` ELFs at `BPFLoaderUpgradeable` with `Detected sbpf_version required by the executable which are not enabled`. Building with `--arch v3` (`Flags: 0x3, CPU Version: 3`) and deploying with Agave CLI `v4.5.1` succeeded cleanly on the first attempt. Phase 5 Mainnet must check Mainnet-Beta's active `SIMD-0500` activation epoch and pin `--arch v3` + Agave CLI `v4.5.1` if active.
2. **Activated Lower Solana Rent Floor (`2,575` lamports/byte):** Testnet returns `getMinimumBalanceForRentExemption(0) = 329,600` lamports (`128 * 2,575`) rather than the legacy `890,880` lamports (`128 * 6,960`). `grave_vault::initialize` dynamically calls `Rent::get()?.minimum_balance(0)` and therefore worked without modification; off-chain verifiers (`scripts/testnet/verify_testnet_scope_a.mjs`) were updated to query live `getMinimumBalanceForRentExemption(0)` rather than hardcoding `890,880`.

---

## 5. Scope C External-Program Availability Probe (`B-RO`, Slot `481371315`)

Result: **`scopeCReady: false` (`0/4` executable on Solana Testnet)**.

| External Program | Mainnet Program ID | Exists on Testnet | Executable | Owner on Testnet |
|---|---|---:|---:|---|
| `raydium_v4` | `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8` | `true` | **`false`** | `11111111111111111111111111111111` (`1.2` SOL) |
| `jupiter_v6` | `JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4` | `true` | **`false`** | `11111111111111111111111111111111` (`0.021` SOL) |
| `openbook_v1` | `srmqPvymJeFKQ4zGQed1GFppgkRHL9kaELCbyksJtPX` | `true` | **`false`** | `11111111111111111111111111111111` (`0.2` SOL) |
| `uncx_locker` | `LockrWmn6K5twhz3y9w1dQERbmgSaRkfnTeTKbpofwE` | `false` | **`false`** | `null` |

Full Raydium V4 + Jupiter v6 CPI salvage verification remains covered by the Phase 4 zero-deviation Mainnet-fork rehearsal ([`GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md`](assessments/GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27.md)).

---

## 6. Off-Chain Read-Only Telemetry Verification (`P4.5.4`)

Executed read-only against `https://api.testnet.solana.com` at **`2026-12-27T12:03:04Z`** (slot **`481389202`**, epoch **`1127`**, `11.33%` progress — `48,946 / 432,000` slots) using the exact decoder and state-classification logic of `grave-indexer` and `graveyield-console`:

| Component | Result | Verified Details |
|---|---|---|
| `grave-indexer` (`resolveDeploymentState` logic) | **`ready`** | Both programs `executable: true` under `BPFLoaderUpgradeab1e...`; `ProtocolConfig` PDAs owned by their respective program IDs (`252`B / `210`B), discriminator `cf5bfa1c98b3d7d1`, decodable. |
| `graveyield-console` (`fetchProtocolPulse` decoder logic) | **`PASS`** | Decoded `grave_scanner` (`timelockSeconds: 259,200`, `paused: false`, Mainnet-parity defaults) and `grave_vault` (`4000/4000/2000` bps, `jupiterDustThresholdLamports: 666,666`, `minLpBurnBps: 100`, `emergencyPaused: false`). |
| `graveyield-console` (`fetchEpochTelemetry` logic) | **`PASS`** | `rpcHost: api.testnet.solana.com`, epoch `1127`, slot `481389202`, progress `0.1133`. |
| Safety Gates | **Preserved** | `GY_CLAIMS_ACTIONABILITY_GATE=off`, `GY_FLEET_DEPLOY_GATE=off` (both fail closed by default). |

### Minor Config Gaps Noted for Optional Live Testnet UI Switching
1. **`grave-indexer/src/config.ts`:** `SCANNER_PROGRAM_ID`, `VAULT_PROGRAM_ID`, and `VERIFICATION_RPC_URL` are already env-overridable, while `DESTINATION_CLUSTER` currently accepts `"devnet" | "mainnet-beta" | "local-mainnet-fork"` (not `"testnet"`).
2. **`graveyield-console/src/lib/gy/protocolLive.ts`:** `resolveTelemetryRpc` honors `NEXT_PUBLIC_SOLANA_RPC_URL`, while `PROGRAM_IDS` in `src/lib/gy/data.ts` remain pinned to NS-3 Devnet IDs (intentionally left untouched to keep Devnet default telemetry intact).
