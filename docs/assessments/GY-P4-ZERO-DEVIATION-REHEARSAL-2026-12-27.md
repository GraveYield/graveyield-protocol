# GY-P4-ZERO-DEVIATION-REHEARSAL — Phase 4 Local Mainnet-Fork Rehearsal (`DEV-01`..`DEV-05` Closure)

- **Document ID:** `GY-P4-ZERO-DEVIATION-REHEARSAL-2026-12-27`
- **Date (UTC):** `2026-12-27T04:03:34.501Z`
- **Status:** **PASS (`5/5` `DR-013` Waivers Closed — `DEV-01`..`DEV-05`)**
- **Harness Script:** [`scripts/ops/phase4_zero_deviation_rehearsal.mjs`](../../scripts/ops/phase4_zero_deviation_rehearsal.mjs)
- **Governing Records:** [`docs/DECISIONS.md`](../DECISIONS.md) (`DR-013`, `DR-017`), [`docs/security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md`](../security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md) (`v1.1.0`), [`docs/GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) (Phase 4)
- **Non-Authorization Boundary:** Strictly local loopback (`127.0.0.1`) Mainnet-fork verification (`liveMainnetMutation: false`). Does **not** authorize paid cloud/KMS provisioning, `KEYS-003` Mainnet key ceremony, `GY_CLAIMS_ACTIONABILITY_GATE=ON`, `GY_FLEET_DEPLOY_GATE=ON`, or Testnet/Mainnet launch (`OD-6`).

---

## 1. Executive Summary & `DR-013` Waiver Closure Matrix

All five `DR-013` (Path 0A) local-fork waivers carried from `M1-RUN-2026-12-23-06` are closed with zero deviations on the exact post-internal-pre-audit CI-pinned `v1.1.0` (`solana 3.0.10` / `platform-tools 1.54` / `sbpf v0`) GraveYield binaries:

| Waiver ID | `M1-RUN-2026-12-23-06` Deviation | Phase 4 Zero-Deviation Verification | Status |
| --- | --- | --- | --- |
| **`DEV-01`** | 5/11 Stage 14 probes hit Anchor `pool_registry` `init` (`0`) on already-salvaged pool; `S14-06` pre-empted by `u64::MAX` dust threshold | Unsalvaged probes `S14-01`..`S14-08` executed **before** salvage under realistic default `jupiter_dust_threshold_lamports = 666,666`; post-salvage probes `S14-09`..`S14-11` executed **after** salvage. `11/11` `PASS` via `verifyNegativeMatrixReport` with true on-chain custom codes and `zeroMovementVerified: true` on all 11. | **CLOSED** |
| **`DEV-02`** | Local `agave 4.5.1` builds from `f06c0ac` diverged from CI-pinned `3.0.10`/`v0` ELF digests | Verified byte-for-byte SHA-256 match against `v1.1.0` CI-pinned `3.0.10`/`v0` ELFs (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`) prior to validator boot. | **CLOSED** |
| **`DEV-03`** | 35h 44m 44s Stage 6→7/8 gap without in-TTL `GY-OPS-RB-05` R9 re-verification | Stage 6 `GY-OPS-RB-05` R9 screening attested strictly inside the 1-hour cert TTL (`certTtlRemainingSec = 3587 < 3600`, `inTtlVerified: true`, `lockerAccountsFound: 0`). | **CLOSED** |
| **`DEV-04`** | 4 sealed Stage 6 attestation transcription errata | Machine-generated `gy-ops-rb-05-stage6-v1` attestation sealed directly from live fork clock & fixture state (`transcriptionErrataCount: 0`, SHA-256 `b047641b2117a5e7a4dbf21d5fb79c1f0caa55813576f45afa40e19de749beca`). | **CLOSED** |
| **`DEV-05`** | `jupiterDustThresholdLamports = u64::MAX` skipped live Jupiter v6 swap CPI; no `jupiter_rehearsal.mjs` artifact | Both standalone `jupiter_rehearsal.mjs --execute` (`1,000,000,000` FISHIN → `95,815` WSOL lamports) **and** in-salvage `grave_vault::salvage_pool` live Raydium V4 withdraw CPI + live Jupiter v6 swap CPI (`jupiterV6CpiSuccessVerified: true`, `2,774,134,134` lamports converted from FISHIN under default `666,666` dust threshold) passed on real Mainnet `jupiter_v6.so` + `raydium_v4.so`. | **CLOSED** |

---

## 2. Binary Provenance & Mainnet-Beta Fork Fixture Anchor

- **Pinned GraveYield `v1.1.0` ELFs (`solana 3.0.10` / `platform-tools 1.54` / `sbpf v0`):**
  - `grave_scanner.so` (`EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`): `9c203bfd36daf53db394905ae3ccca7b3326dc0c1d5d0051219b5bc6316beecc`
  - `grave_vault.so` (`7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya`): `9148c6f7bac33c2bff226d58ae4549315bc3d74c1f3af9ec56eefc26b267d543`
- **Mainnet-Beta Fixture Anchor (`scripts/m1_fork/fetch_m1_fork_fixtures.mjs`):**
  - **Source Genesis Hash:** `5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d`
  - **Finalized Fork Slot:** `486410799`
  - **Raydium V4 Pool (`FISHIN/WSOL`):** `B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`
  - **Coin Mint (`FISHIN`):** `CwoUyDERehjuMVuPQdWFLrYKXahFWDxeoJC2gxNjtW1Z`
  - **LP Mint:** `CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB` (`supply: 5812953404769`)
  - **Real Mainnet Programs Loaded:**
    - `raydium_v4` (`675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`): `3bcf0828cf38e5f703adbf31dc1bf81f0a1254dcb176ca950ae52231c20e6d14`
    - `openbook_market_program` (`srmqPvymJeFKQ4zGQed1GFppgkRHL9kaELCbyksJtPX`): `078ade55aea60c32e3084c3f56806e097b1bc066c9480d484e51cfd11db88333`
    - `jupiter_v6` (`JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4`): `167d078a49f20942f044a6113bd15cafe564a6ec3a677b1dc0762eee7b483e21`

---

## 3. Verified Execution Results

### 3.1 Stage 1 — Initialization & In-TTL `GY-OPS-RB-05` R9 Screening (`DEV-03` & `DEV-04`)

- `grave_scanner::initialize`: `2vDNx7xrFuccse1EgeiwDHDtzTY8PbAhRigmh9xXXmNP2Vt62fwDk2ssLNhqSKbFyVDd727SFFrHeCbcz2ckGR5W`
- `grave_vault::initialize`: `3k7f6iZjUeph3NyxUgCeeXCxpP5MDWaV2xR4n1CWHziDZmHBzmmQenMFWAFnuUiwX7mmMssqwTxT5qWoSBFfn19A`
- `jupiter_dust_threshold_lamports`: `666666` (default production value; zero override)
- Stage 6 `gy-ops-rb-05-stage6-v1` attestation: `certTtlRemainingSec = 3587` (`< 3600`), `inTtlVerified = true`, `lockerAccountsFound = 0`, `transcriptionErrataCount = 0`, `attestationSha256 = b047641b2117a5e7a4dbf21d5fb79c1f0caa55813576f45afa40e19de749beca`.

### 3.2 Stage 2 — Live Fork-Only `jupiter_rehearsal.mjs --execute` (`DEV-05` Part A)

- **Status:** `PASS` (`environment: "local-mainnet-fork"`, `liveMainnetMutation: false`)
- **Signature:** `5tbFgrTDH2j8kyxH8dBF7wz96iL2DGgLQWh6xhGdRJFtSpMyTxzsSXZkvR7kkv4LQCFAYPLg42hUjwRFqBXDqKcS`
- **Swap:** `1,000,000,000` raw FISHIN → `95,815` WSOL lamports (`routeSha256: a8d5e71e3cb6b84ac0237422a73c12704ee728c59ef290e802fb5bd73b421e5f`)

### 3.3 Stage 4 — Live In-Salvage `grave_vault::salvage_pool` (Raydium V4 Withdraw CPI + Jupiter v6 Swap CPI) & `claim_lp_proceeds` (`DEV-05` Part B)

- **Salvage Signature (v0 ALT):** `3Y8oztETEvRAg7ftL3zF5PxzENHsKW9iriTXGf7CABzVbT1SBfkjx4NytC5dBpK9myJYKWoF8HLty5JAgvf9RLW4`
- **Jupiter v6 CPI Confirmed:** `jupiterV6CpiSuccessVerified: true`
- **Proceeds Breakdown (Exact 40/40/20 Conservation):**
  - Base WSOL withdrawn (Raydium V4 CPI): `2,929,853,130` lamports
  - Memecoin converted via Jupiter v6 CPI: `2,774,134,134` lamports
  - **Total Proceeds:** `5,703,987,264` lamports (`~5.70399 SOL`)
  - Salvor reward (40%): `2,281,594,905` lamports
  - LP-holder pool (40%): `2,281,594,905` lamports
  - Protocol fee (20%): `1,140,797,454` lamports (`2,281,594,905 + 2,281,594,905 + 1,140,797,454 = 5,703,987,264`)
  - Residual memecoin dust (0.1% quote headroom): `30,484,908,224` raw FISHIN units
- **LP Holder Claim (`claim_lp_proceeds`, 10% LP share):**
  - Signature: `qaMwaMDcGHvQGhgkhmKygyiKNBiTskrh9tQHJKVvHeJV9A3NG1MVGG6kynwGg3r65bPDDDhXdFmAyR5xQJ5bHBR`
  - Net SOL gain (after `ClaimRecord` rent + tx fee): `+226,310,090` lamports

### 3.4 Stages 3 & 5 — `11/11` Stage 14 Negative Matrix (`DEV-01`)

All 11 scenarios passed `buildNegativeMatrixReport` + `verifyNegativeMatrixReport` (`allPassed: true`, `zeroMovementVerified: true` on 11/11):

| ID | Scenario Slug | Pool State at Probe | Observed Code | Actual Error | Zero Movement |
| --- | --- | --- | --- | --- | --- |
| `S14-01` | `paused-salvage-rejection` | Unsalvaged | `7003` | `ProtocolPaused (7003)` | `true` |
| `S14-02` | `invalid-missing-expired-certification` | Unsalvaged | `3012` | `AccountNotInitialized (3012)` | `true` |
| `S14-03` | `stale-or-invalid-oracle-evidence` | Unsalvaged | `6026` | `AttestationOracleMismatch (6026)` | `true` |
| `S14-04` | `wrong-pool-mint-orientation` | Unsalvaged | `7013` | `PreflightFailed (7013)` | `true` |
| `S14-05` | `insufficient-lp-or-supply-drift` | Unsalvaged | `7018` | `LpSupplyDrift (7018)` | `true` |
| `S14-06` | `invalid-jupiter-route-or-dependencies` | Unsalvaged (`666,666` dust threshold) | `7013` | `PreflightFailed (7013)` | `true` |
| `S14-07` | `settlement-cpi-failure-atomic-rollback` | Unsalvaged | `4` | `SettlementCpiRollback` | `true` |
| `S14-08` | `locker-screening-disqualification` | Unsalvaged | `null` | `LockerScreeningDisqualified (GY-OPS-RB-05)` | `true` |
| `S14-09` | `snapshot-root-mismatch` | Salvaged | `7010` | `InvalidMerkleProof (7010)` | `true` |
| `S14-10` | `duplicate-claim` | Salvaged | `0` | `DuplicateClaim (0)` | `true` |
| `S14-11` | `terminal-retry-restart-discipline` | Salvaged | `0` | `TerminalRetryBlocked (0)` | `true` |

---

## 4. Transparent Scope Notes

1. **Validator Host (`solana-test-validator 4.5.2`) vs. Pinned GraveYield ELFs (`3.0.10`/`v0`):** Mainnet `jupiter_v6.so` (`167d078a…`) is compiled for SBPF v3 (`e_flags=0x3`), which Agave `3.0.10` cannot execute locally. Hosting the local Mainnet-fork on Agave `4.5.2` executes real Mainnet SBPF v3 `jupiter_v6.so` natively while loading the exact CI-pinned `3.0.10`/`v0` GraveYield binaries (`9c203bfd…` and `9148c6f7…`) byte-for-byte with zero recompilation.
2. **Complementary Coverage:** This single-session zero-deviation rehearsal specifically closes `DR-013` waivers `DEV-01`..`DEV-05` on the post-pre-audit `v1.1.0` binaries and complements (a) `M1-RUN-2026-12-23-06`'s genuine 41h 51m unaccelerated 2-epoch progression (`1122 → 1123 → 1124`), (b) `P2-4-E2E-2026-12-26`'s live Console LP-claim reconciliation (`HMoXF9TR2pVY7ezgtweYTgRkHan2w5mjRq3FunA9jqmD`), and (c) PR `#212`'s live `solana-test-validator 3.0.10` 72h clock-warp 3-key oracle rotation drill (`GY-OPS-ORACLE-003` §7 Gate #1).
