# GY-OPS-ORACLE-003 — Hosted Oracle Custody, Freshness & Rotation Runbook

- **Version:** 1.0.0
- **Status:** ENGINEERING-COMPLETE / LIVE-PROVISIONING-DEFERRED (PHASE 4/5)
- **Date:** 2026-12-26
- **Decisions:** `DR-014` (`GY_SNAP1` snapshot oracle), `DR-015` (72h timelocked config rotation), `DR-016` (`OD-5` Option 1 — `ORACLE-001` sole Mainnet v1.0 C2 mechanism; Pyth deferred to v1.1)
- **Tracked Gates:** `ORACLE-003` ([`../PRE_MAINNET_CHECKLIST.md`](../PRE_MAINNET_CHECKLIST.md)), `G-18`, `OWN-14`
- **Hosted Service Implementation:** `GraveYield/grave-indexer` PR `#77` (`da00fe2`) — `src/sign.ts`, `src/oracleSignerBackend.ts`, `src/oracleService.ts`
- **Non-Authorization Boundary:** This runbook documents the zero-cost engineering, custody policy, rotation procedure, and deterministic wire-level drill for `P3.2`. It does **not** authorize paid cloud/KMS provisioning, live `OWN-14` key generation, or Testnet/Mainnet launch (`OD-6`). `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains unchanged, and zero Pyth operational dependency exists in Mainnet v1.0 (`DR-016`).

---

## 1. Purpose & Three-Domain Oracle Architecture

GraveYield v1.0 relies on three strictly isolated Ed25519 oracle signing domains verified on-chain via the Solana `ed25519_program` precompile:

| Domain | Config Field & Program | Message Layout | Freshness Window | Derivation Source |
| --- | --- | --- | --- | --- |
| **C1 (Inactivity)** | `ProtocolConfig.activity_oracle` (`grave_scanner`) | 112 bytes (`amm_program_id \|\| pool_address \|\| last_swap_unix_ts \|\| issued_slot \|\| slot_hash`) | **~512 slots** (`SlotHashes` sysvar) | `deriveLastSwapV4` over Raydium V4 tx history |
| **C2 (Launch Price)** | `ProtocolConfig.launch_price_oracle` (`grave_scanner`) | 168 bytes (`amm_program_id \|\| pool_address \|\| base_mint \|\| quote_mint \|\| first_swap_slot \|\| first_swap_unix_ts \|\| launch_price_q64x64 \|\| issued_slot`) | **Immortal historical** (init-once `LaunchPrice` PDA; no `SlotHashes` check) | `deriveLaunchPriceV4` on **full-archive RPC** |
| **LP Snapshot (`GY_SNAP1`)** | `ProtocolConfig.snapshot_oracle` (`grave_vault`, `DR-014`) | 192 bytes (`"GY_SNAP1"` 8B tag `\|\| amm_program_id \|\| pool_address \|\| lp_mint \|\| lp_snapshot_merkle_root \|\| lp_total_supply_at_snapshot \|\| min_lp_burn_amount \|\| issued_slot \|\| slot_hash`) | **~512 slots** (`SlotHashes` sysvar) | Sealed `grave-snapshotter` artifact root + supply |

### Trust Boundary Reminder (`DR-016`)

Because `ORACLE-001` is the sole Mainnet v1.0 C2 mechanism (`DR-016`), the protocol retains an operator trust boundary on honest first-swap derivation, full-archive RPC availability, and init-once `LaunchPrice` PDA permanence. This runbook mitigates that operational boundary through hardware/KMS-backed key isolation, strict 3-way key separation, deterministic self-verification, and 72-hour timelocked on-chain key rotation.

---

## 2. Solana Keychain Custody Policy & Key Separation

1. **Production Signing Backend:** Production oracle signing MUST use **Solana Keychain** via `SolanaKeychainSignerBackend` and `createSolanaKeychainHttpTransport` (`grave-indexer/src/oracleSignerBackend.ts`).
   - Non-loopback Keychain HTTP transport endpoints MUST use `https://` (plaintext HTTP is rejected for non-loopback hosts).
   - **Zero raw private keys on host disk:** `LocalFileOracleSignerBackend` is strictly development/local-fork only and is rejected at startup when `mode === "production"`.
2. **Strict Three-Way Key Separation:** `createOracleSignerRegistry` enforces at startup that all three domain public keys are pairwise distinct:
   - `activity_oracle !== launch_price_oracle`
   - `activity_oracle !== snapshot_oracle`
   - `launch_price_oracle !== snapshot_oracle`
   - Reusing any key across two domains or reusing a retired key on rotation is prohibited.
3. **Signature Self-Verification:** Every signature returned by Solana Keychain is verified locally against the exact serialized message bytes (`112B` / `168B` / `192B`) and expected domain public key before leaving `HostedOracleService`.
4. **Network & API Boundary (`startHostedOracleServer`):**
   - Default bind address is loopback (`127.0.0.1`); external exposure MUST sit behind a TLS-terminating reverse proxy / private mesh.
   - `POST /v1/attest/c1`, `POST /v1/attest/c2`, and `POST /v1/attest/snapshot` require timing-safe Bearer token authentication and strict `U64_MAX` / `U128_MAX` decimal validation.
   - `GET /health` responds with `Cache-Control: no-store` and reports per-domain signer public keys, backend type, and slot freshness status without exposing secrets.

---

## 3. `OWN-14` Custodian, Backend & Funded Payer Record (Owner Sign-Off Template)

> **Phase 4/5 Deferral:** Per Owner scope approval (2026-12-26), live paid cloud/Solana Keychain KMS provisioning and live custodian handle population are deferred until Phase 4/5. Fields marked `PENDING_PHASE_4_5` MUST be populated and countersigned by the Owner before Mainnet `KEYS-003` initialization (`OD-6`).

| Record Field | Value / Policy | Status |
| --- | --- | --- |
| **Primary Oracle Custodian** | `PENDING_PHASE_4_5` (Owner-designated operator handle) | Pending Phase 4/5 |
| **Backup Oracle Custodian** | `PENDING_PHASE_4_5` (Secondary break-glass handle, distinct from Primary) | Pending Phase 4/5 |
| **Solana Keychain KMS Provider** | `PENDING_PHASE_4_5` (e.g., AWS KMS / GCP Cloud KMS / Turnkey via Solana Keychain) | Pending Phase 4/5 |
| **`activity_oracle` Key Ref & Pubkey** | `PENDING_PHASE_4_5` (isolated Keychain key ref; Mainnet-only) | Pending Phase 4/5 |
| **`launch_price_oracle` Key Ref & Pubkey** | `PENDING_PHASE_4_5` (isolated Keychain key ref; Mainnet-only) | Pending Phase 4/5 |
| **`snapshot_oracle` Key Ref & Pubkey** | `PENDING_PHASE_4_5` (isolated Keychain key ref; Mainnet-only) | Pending Phase 4/5 |
| **On-Chain Governance Authority** | Squads M-of-N Multisig (`GOV-001` / `OD-6`; `PENDING_PHASE_4_5` address) | Pending Phase 4/5 |
| **Full-Archive RPC Provider (C2)** | `PENDING_PHASE_4_5` (archive-capable Solana RPC endpoint for `deriveLaunchPriceV4`) | Pending Phase 4/5 |
| **Funded Payer Account & Policy** | Separate low-balance operational SOL payer (never holds governance authority or oracle signing keys). Funds `queue_config_update`, `execute_config_update`, and `cancel_config_update` tx fees plus temporary `PendingConfigUpdate` PDA rent (reclaimed on execute/cancel). Minimum reserve floor: `0.5 SOL`; alert at `< 0.25 SOL`; top-up via Custodian approval. | Policy fixed; pubkey `PENDING_PHASE_4_5` |
| **Owner Sign-Off (`OWN-14`)** | `PENDING_PHASE_4_5` | Pending Phase 4/5 |

---

## 4. 72-Hour Timelocked Key Rotation Procedure (`DR-015`)

> **Supersedes legacy `update_protocol_config`:** Immediate `update_protocol_config` was retired in Phase 1 (`GOV-001` / `DR-015`, PR `#198`). All oracle key rotations on both `grave_scanner` and `grave_vault` MUST execute through the on-chain 72-hour timelocked `PendingConfigUpdate` PDA flow.

### On-Chain Contract Parameters

- **PDA Seed:** `PENDING_CONFIG_UPDATE_SEED = b"pending_config_update"` (`programs/grave-scanner/src/constants.rs`, `programs/grave-vault/src/constants.rs`, `sdk/src/pdas.ts`).
- **SDK PDA Helpers:** `scannerPendingConfigUpdatePda(scannerProgramId)` and `vaultPendingConfigUpdatePda(vaultProgramId)`.
- **Timelock Window:** `72h..=30d` (default `259,200` seconds).
- **Guards:**
  - `queue_config_update` rejects `Pubkey::default()` (zero key) and no-op updates.
  - `execute_config_update` enforces `proposer == authority` and `now >= eta`; early execution reverts with `TimelockNotElapsed` (`6035` on `grave_scanner`, `7014` on `grave_vault`).
  - `cancel_config_update` closes the `PendingConfigUpdate` PDA immediately and returns rent to `authority`.
  - After execution, any attestation signed by a retired key is rejected on-chain with `AttestationOracleMismatch` (`6026` on `grave_scanner`) or `SnapshotOracleMismatch` (`7025` on `grave_vault`).

### Standard Rotation Steps (Planned or Scheduled)

1. **Provision New Key(s) in Solana Keychain:**
   - Generate the replacement Ed25519 key(s) inside Solana Keychain under a new `keyRef` (e.g., `kc:act:v2`).
   - Verify the new public key(s) are distinct from all active and previously retired keys across all three domains.
2. **Queue On-Chain Update (`T + 0h`):**
   - For `activity_oracle` and/or `launch_price_oracle`, submit a Squads multisig proposal invoking `buildScannerQueueConfigUpdateIx` (`accounts: [protocol_config (ro), pending_config_update (w), authority (signer), system_program (ro)]`).
   - For `snapshot_oracle`, submit a Squads multisig proposal invoking `buildVaultQueueConfigUpdateIx` (identical account ordering).
   - Record the transaction signature, `PendingConfigUpdate` PDA address, and exact `eta` Unix timestamp.
3. **72-Hour Monitoring & Cancellation Window (`T + 0h` to `T + 72h`):**
   - Keep the existing `grave-indexer` oracle service running on the active (`v1`) key refs so C1/C2/snapshot issuance continues uninterrupted during the timelock window.
   - Monitor the `PendingConfigUpdate` PDA state. If an unauthorized or misconfigured pubkey is detected, immediately execute `buildScannerCancelConfigUpdateIx` / `buildVaultCancelConfigUpdateIx` to close the PDA.
4. **Execute On-Chain Cutover (`T >= eta`):**
   - Once `Clock::unix_timestamp >= eta`, execute `buildScannerExecuteConfigUpdateIx` and/or `buildVaultExecuteConfigUpdateIx` (`accounts: [protocol_config (w), pending_config_update (w), authority (signer)]`).
   - Confirm `ProtocolConfig` readback matches the exact new pubkey(s) and that the `PendingConfigUpdate` PDA is closed.
5. **Switch Hosted Oracle Service & Verify Rejection of Retired Keys:**
   - Update `grave-indexer` configuration to point the rotated domain(s) to the new Solana Keychain `keyRef` (`v2`) and restart/reload `HostedOracleService`.
   - Confirm `GET /health` reports the new public key fingerprint(s) matching on-chain `ProtocolConfig`.
   - Confirm pre-cutover attestations signed by the retired key(s) are rejected on-chain (`6026` / `7025`).
   - Disable/revoke the retired key version in Solana Keychain after post-cutover verification passes.

### Emergency Compromise Path (Suspected Key Compromise)

If an active oracle signing key is suspected compromised:

1. **Immediately halt protocol evaluations/salvages:** Invoke `emergency_pause` on `grave_scanner` and/or `grave_vault` via the governance authority (`emergency_pause` is **not** timelocked and takes effect immediately).
2. **Revoke compromised key in Solana Keychain** and shut down the affected `HostedOracleService` instance.
3. **Queue replacement key(s)** via `queue_config_update` (Step 2 above) and wait out the 72-hour timelock while paused.
4. **Execute rotation** (`execute_config_update`), re-enable `HostedOracleService` on the replacement key(s), verify `GET /health` parity, and unpause only after incident review sign-off.

---

## 5. Freshness Monitoring & Alert Thresholds

`grave-indexer/src/oracleService.ts` (`assessSlotFreshness`) enforces slot-age classification for `SlotHashes`-anchored domains:

| Domain | Window Constant | `fresh` | `warn` | `critical` | `expired` |
| --- | --- | --- | --- | --- | --- |
| **C1 (`activity_oracle`)** | `C1_SLOTHASHES_WINDOW_SLOTS = 512` | `< 384` slots | `384..459` slots (`DEFAULT_FRESHNESS_WARN_SLOTS = 384`) | `460..511` slots (`DEFAULT_FRESHNESS_CRITICAL_SLOTS = 460`) | `>= 512` slots |
| **LP Snapshot (`snapshot_oracle`)** | `C1_SLOTHASHES_WINDOW_SLOTS = 512` | `< 384` slots | `384..459` slots | `460..511` slots | `>= 512` slots |
| **C2 (`launch_price_oracle`)** | None (`immortal-historical`) | N/A (always valid once derived) | N/A | N/A | N/A |

### Alert Actions

- **`warn` (`>= 384` slots, ~2.5 min):** Emit operator warning metric/alert; inspect upstream RPC `getRecentSlotHash` latency and Solana Keychain signing round-trip time.
- **`critical` (`>= 460` slots, ~3.0 min):** Page Primary Custodian; verify `salvor-bots` submission pipeline is not queuing stale attestations; prepare RPC endpoint failover.
- **`expired` (`>= 512` slots, ~3.4 min):** Attestation is rejected on-chain against `SlotHashes`; `HostedOracleService` refuses to serve expired slot hashes and fails closed with HTTP `503` until a fresh `SlotHashes` anchor is observed.

---

## 6. Fail-Closed Oracle Downtime Policy

- **Integrity Invariant:** If the hosted oracle service, full-archive RPC, or Solana Keychain becomes unavailable, **new C1/C2/snapshot attestations stall**, while **on-chain protocol integrity, vault custody, and already-settled LP claims remain completely unaffected**.
- **HTTP Service Behavior:**
  - RPC failures, stale/unavailable `SlotHashes`, or Solana Keychain signing errors return HTTP `503 Service Unavailable` and mark `/health` degraded.
  - Malformed client requests return HTTP `400 Bad Request` and **never** poison `/health` readiness state.
- **Prohibited Fallbacks:** Operators MUST NEVER fall back to `LocalFileOracleSignerBackend` in production, reuse another domain's key, bypass Ed25519 self-verification, or weaken `SlotHashes` freshness checks to work around an outage.

---

## 7. Deterministic Wire-Level 3-Key Rotation Drill Evidence (2026-12-26)

### Scope Executed (Zero-Cost Local Verification)

Executed against `grave-indexer@da00fe2` (PR `#77`) and `@graveyield/sdk` (`graveyield-protocol@279f6e7`) under `mode: "production"` with `SolanaKeychainSignerBackend`:

- Verified 6 pairwise-distinct Ed25519 keys (`oldA`/`oldL`/`oldS` vs. `newA`/`newL`/`newS`) across all three signing domains.
- Constructed and verified all 6 timelocked governance instructions (`buildScannerQueueConfigUpdateIx`, `buildScannerExecuteConfigUpdateIx`, `buildScannerCancelConfigUpdateIx`, `buildVaultQueueConfigUpdateIx`, `buildVaultExecuteConfigUpdateIx`, `buildVaultCancelConfigUpdateIx`), confirming exact PDA derivations (`scannerProtocolConfigPda`, `scannerPendingConfigUpdatePda`, `vaultProtocolConfigPda`, `vaultPendingConfigUpdatePda`) and writable account flags.
- Issued C1 (`112B`), C2 (`168B`), and `GY_SNAP1` (`192B`) attestations through `HostedOracleService` pre-rotation (`v1`) and post-rotation (`v2`), verifying that each signature verifies under its own domain key and fails verification under the opposite key generation in both directions.

### Verified Drill Output

```json
{
  "status": "PASS",
  "timelockSecondsDefault": 259200,
  "scannerQueueIxBytes": 81,
  "scannerExecuteIxBytes": 8,
  "scannerCancelIxBytes": 8,
  "vaultQueueIxBytes": 49,
  "vaultExecuteIxBytes": 8,
  "vaultCancelIxBytes": 8,
  "cutoverVerified": {
    "activity_oracle": {
      "oldFp": "AKnL4NNf…/34750f98bd59fcfc",
      "newFp": "F25s3Ddj…/10ba682c8ad13513",
      "msgBytes": 112
    },
    "launch_price_oracle": {
      "oldFp": "9hSR6S7W…/6a3803d5f059902a",
      "newFp": "3Atsbq9N…/b0066359d64f97eb",
      "msgBytes": 168
    },
    "snapshot_oracle": {
      "oldFp": "GyGKxMyg…/b62e867fa2f33afe",
      "newFp": "7vJDrxN4…/56fae12f77164627",
      "msgBytes": 192
    }
  }
}
```

### Live `solana-test-validator 3.0.10` 72-Hour Clock-Warp 3-Key Rotation Drill (2026-12-27 — Gate #1 COMPLETE)

Executed locally on loopback (`127.0.0.1`, zero public-cluster RPC traffic) via `scripts/ops/oracle003_live_rotation_drill.mjs` against Agave `solana-test-validator 3.0.10` and the post-pre-audit `v1.1.0` CI-pinned `3.0.10`/`v0` ELFs (`grave_scanner.so` `9c203bfd36daf53db394905ae3ccca7b3326dc0c1d5d0051219b5bc6316beecc`, `grave_vault.so` `9148c6f7bac33c2bff226d58ae4549315bc3d74c1f3af9ec56eefc26b267d543`):

- **Stage 1 (`initialize`):** Initialized both `ProtocolConfig` PDAs with default `timelock_seconds = 259200` (72h).
- **Stage 2 (`cancel_config_update` round-trip):** Submitted `queue_config_update` followed by `cancel_config_update` on both `grave_scanner` and `grave_vault`; confirmed both `PendingConfigUpdate` PDAs closed (`null`).
- **Stage 3 (Round 1 — `authority` → `v1` 3-key set):** Queued `v1` (`activity_oracle`, `launch_price_oracle`, `snapshot_oracle`), confirmed pre-ETA `execute_config_update` reverts with `6035` (`GraveScannerError::TimelockNotElapsed`) and `7014` (`GraveVaultError::TimelockNotElapsed`), persisted ledger snapshot, warped `SysvarC1ock` from slot `133` → `900,140` (`deltaSeconds = 270,037s >= 259,200s`), executed cutover on both programs, verified on-chain `ProtocolConfig` readback matches all 3 `v1` pubkeys, and confirmed both `PendingConfigUpdate` PDAs closed.
- **Stage 4 (Round 2 — `v1` → `v2` pairwise-distinct 3-key set):** Queued `v2` (6 pairwise-distinct pubkeys across `v1` and `v2`), confirmed pre-ETA `6035` / `7014` rejections, persisted ledger snapshot, warped `SysvarC1ock` from slot `900,265` → `1,800,272` (`deltaSeconds = 405,061s >= 259,200s`), executed cutover on both programs, verified on-chain `ProtocolConfig` readback matches all 3 `v2` pubkeys, and confirmed both `PendingConfigUpdate` PDAs closed.
- **Stage 5 (Post-cutover on-chain attestation enforcement):**
  - `grave_scanner::record_launch_price` (168B C2 Ed25519 attestation): retired `v1` `launch_price_oracle` rejected with `6026` (`GraveScannerError::AttestationOracleMismatch`); active `v2` `launch_price_oracle` accepted on-chain and created the `LaunchPrice` PDA.
  - `grave_vault::salvage_pool` (192B `GY_SNAP1` Ed25519 attestation, `v0` Address Lookup Table transaction): retired `v1` `snapshot_oracle` rejected with `7025` (`GraveVaultError::SnapshotOracleMismatch`); active `v2` `snapshot_oracle` passed `verify_snapshot_attestation` (clearing `7025`) and reached `7017` (`GraveVaultError::AmmCpiUnimplemented`) on the synthetic non-V4 pool fixture.

```json
{
  "status": "PASS",
  "executedAtUtc": "2026-12-27T00:55:47.450Z",
  "elfDigests": {
    "grave_scanner": "9c203bfd36daf53db394905ae3ccca7b3326dc0c1d5d0051219b5bc6316beecc",
    "grave_vault": "9148c6f7bac33c2bff226d58ae4549315bc3d74c1f3af9ec56eefc26b267d543"
  },
  "timelockSeconds": 259200,
  "stages": {
    "cancelRoundTrip": { "pendingPdasClosed": true },
    "round1_authority_to_v1": {
      "preEtaRejections": { "scannerTimelockNotElapsed": 6035, "vaultTimelockNotElapsed": 7014 },
      "clockWarp": { "beforeSlot": 133, "afterSlot": 900140, "deltaSeconds": 270037 },
      "pendingPdasClosed": true
    },
    "round2_v1_to_v2": {
      "preEtaRejections": { "scannerTimelockNotElapsed": 6035, "vaultTimelockNotElapsed": 7014 },
      "clockWarp": { "beforeSlot": 900265, "afterSlot": 1800272, "deltaSeconds": 405061 },
      "pendingPdasClosed": true
    },
    "postCutoverVerification": {
      "retiredLaunchPriceOracleRejectedCode": 6026,
      "activeLaunchPriceOracleAcceptedSig": "5phddab35aPx34QTrPAeEtHL4egSKGH1MeAy3YfNsvaW5P3uYTC54FV4oFTGcDHDrJFoosHh1ZuPfSFxkRMAYDXe",
      "retiredSnapshotOracleRejectedCode": 7025,
      "activeSnapshotOraclePassedAuthToCode": 7017
    }
  }
}
```

### Deferred Phase 4/5 Live Rehearsal & Provisioning Gate

Status of the two Phase 4/5 gates required before `ORACLE-003` moves from `🟡` to `✅`:

1. **COMPLETE (2026-12-27) — Live `solana-test-validator` Clock-Warp Rotation Drill:** Executed via `scripts/ops/oracle003_live_rotation_drill.mjs` against the `v1.1.0` CI-pinned `3.0.10`/`v0` ELFs (`grave_scanner.so` `9c203bfd…`, `grave_vault.so` `9148c6f7…`), verifying all 6 timelocked governance instructions, pre-ETA `TimelockNotElapsed` (`6035` / `7014`), two `+72h` clock warps (`270,037s` and `405,061s`), on-chain `ProtocolConfig` cutover readbacks, and retired-key rejections (`6026` / `7025`) vs. active-key acceptance.
2. **DEFERRED (Phase 4/5 Paid Provisioning) — Paid Cloud & Solana Keychain KMS Provisioning:** Provision production Solana Keychain KMS keys, full-archive RPC endpoint, and funded operational payer; populate all `PENDING_PHASE_4_5` entries in §3 and obtain Owner `OWN-14` countersignature.
