# GraveYield — Phase 3 (`P3.1`) D6 Salvor No-Claim Watchlist Read-Only Audit

**Document ID:** `GY-D6-P3-1-AUDIT-2026-12-26`  
**Date:** 2026-12-26 (UTC+8)  
**Workstream:** Roadmap v2.0 §3 / §5 (`P3.1` — D6 Salvor No-Claim Watchlist Read-Only Audit & Sign-Off)  
**Audit Posture:** Strictly read-only inspection across all four engineering repositories; zero protocol, indexer, bot, or Console code mutations.  
**Verdict:** **`PASS_WITH_NON_BLOCKING_NOTES`** (0 blocking code gaps; live D6 unit/route test battery `385 pass, 68 PG-only skip, 0 fail`; operational activation remains gated on owner-supplied inputs and `OD-5` / `D6-OD-13`).

> [!IMPORTANT]
> **Preserved Boundaries:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` in all committed files. Zero Pyth integration (`OD-5` remains open). Nothing in this audit report authorizes D6 production activation, actionability-gate enablement (`D6-OD-13`), or Testnet/Mainnet launch (`OD-6`).

---

## 1. Audited Repository Heads (Verified 2026-12-26)

| Repository | Audited `origin/main` HEAD | Role in D6 Path |
| :--- | :--- | :--- |
| `GraveYield/graveyield-protocol` | `b7768d372ea7994489f571f30a916a05e207841c` | Authoritative on-chain `ClaimRecord`, `PoolRegistry`, `SalvageReceipt`, and SDK decoders |
| `GraveYield/salvor-bots` | `82d4ecd98f88450e69082c2cf84b4a456c25d9a4` | Canonical D6 specification (`GY-D6-SPEC-002 v1.17-draft`) and Owner Decision Record (`GY-D6-ODR-001 v1.6`); `monitor/src/d6/` retired under `DEF-5` (PR `#38`) |
| `GraveYield/grave-indexer` | `15133cd38b5c4c514d2c398369f51ea239d7e058` | Immutable v2 claims distribution artifact & `sink-ledger.json` producer/publication boundary |
| `GraveYield/graveyield-console` | `78076dbcac8a61d03d754f7dba1f417ba84c2252` | Sole canonical D6 engine (`src/lib/gy/d6/*`), Watchlist API/UI, server-side suppression (`GET /api/gy/claims`), and alert ack API |

---

## 2. End-to-End Trace & Verification Matrix

### 2.1 Authoritative On-Chain State (`graveyield-protocol` → Console Vendored SDK)

| Check | Status | Verified Source Evidence |
| :--- | :--- | :--- |
| Vendored SDK byte-for-byte parity | **VERIFIED** | `diff -u` on `accountDecoders.ts`, `pdas.ts`, and `discriminators.ts` between `graveyield-protocol/sdk/src/` and `graveyield-console/src/lib/gy/vendor/graveyield-sdk/` returned empty (exit `0`). |
| `ClaimRecord` PDA & 137-byte layout | **VERIFIED** | Seeds `[b"claim_record", pool_address, lp_holder]` (`programs/grave-vault/src/state/claim_record.rs:6,62`, `sdk/src/pdas.ts:118-128`), discriminator `39e50009413e6007`, 137 B (`8` disc + `32` `pool_address` + `32` `lp_holder` + `8` `amount_lamports` + `8` `lp_balance_at_snapshot` + `8` `claimed_at_slot` + `8` `claimed_at_ts` + `1` `bump` + `32` `_reserved`; `accountDecoders.ts:401-432`). |
| `PoolRegistry` & `SalvageReceipt` layouts | **VERIFIED** | `PoolRegistry` (`pool_registry.rs:35-67`, `accountDecoders.ts:323-349`) and `SalvageReceipt` (201 B, disc `33443f974520cb79`, `salvage_receipt.rs:11-62`, `accountDecoders.ts:352-398`) match field-for-field. D6 `observation.ts:28` decodes only `ClaimRecord` and `PoolRegistry`. |
| Phase 1 (`P1.1–P1.8`) layout impact | **VERIFIED** | Zero drift. Phase 1 changes updated `ProtocolConfig` only (252 B scanner `timelock_seconds`; 210 B vault `pending_authority`, `pending_authority_eta`, `timelock_seconds`, `snapshot_oracle`, `min_lp_burn_bps`), all mirrored in `accountDecoders.ts:72-108,270-306`. |
| On-chain P2 no-claim / redistribution invariant | **VERIFIED** | `claim_lp_proceeds.rs:103-209` enforces only Merkle proof, `u128` floor pro-rata math, conservation, and PDA init double-claim defense. Zero no-claim or redistribution logic exists on-chain; `sweep_dust.rs` sweeps retained memecoin dust only and never touches `lp_holder_pool_vault`. The Salvor LP-holder leaf remains unclaimed/stranded per `DR-003` / `D-04`. |

### 2.2 Indexer Artifact & `sink-ledger.json` Boundary (`grave-indexer` → Console `reconcile.ts`)

| Check | Status | Verified Source Evidence |
| :--- | :--- | :--- |
| Format v2 & `sink-ledger.json` compatibility | **VERIFIED** | `grave-indexer/src/claimsArtifact.ts:44-105,292-399` and `graveyield-console/src/lib/gy/claimsContract.ts:66-120` match on `format_version === 2`, `gy.sink-ledger.v1`, `UNCX_RAYDIUM_AMM_V4_LOCKER_PROGRAM_ID`, `reconciliation`, `exclusions`, and `provenance.sink_ledger`. |
| Phase 2 `P2.2` (PR `#76`) regression check | **VERIFIED** | PR `#76` (`e8c831c`) modified only `cli.ts`, `evidencePath.ts`, `ingest.ts`, `issue.ts`, `verify.ts`, tests, and `vendor/protocol`; claims artifact and `sink-ledger.json` schemas were untouched. |
| D5 sink gate (`GY_D6_D5_ACCEPTANCE_REF`) | **VERIFIED** | `reconcile.ts:249-266,303-322` classifies sink-bearing artifacts (`exclusions.length > 0 || provenance.sinkLedger !== null`) as `d5-gated` / `d5-gate-unsatisfied` unless an injected owner `d5Resolver` returns `true` (fail-closed default). Canonical ref `GY-D5-ACCEPTANCE-2026-12-16-49812064947` is ratified via `DR-012` (PR `#173`). |

### 2.3 Identity Accuracy, Freshness & Fail-Closed Engine (`graveyield-console/src/lib/gy/d6/`)

| Check | Status | Verified Source Evidence |
| :--- | :--- | :--- |
| `DEF-5` single canonical home | **VERIFIED** | `salvor-bots/monitor/src/d6/` was retired in `salvor-bots` PR `#38` (`b9fabc6`); `graveyield-console/src/lib/gy/d6/` is the sole live implementation, eliminating runtime schema/reason-code drift. |
| Program & scope separation | **VERIFIED** | `config.ts:73-76,255-288` rejects retired NS-1/NS-2 GraveVault IDs and rejects `gravevaultProgramId === expectedAmmProgramId`. `deriveObservationPdas` (`identity.ts:111-123`) accepts only GraveVault root; `observation.ts:319,352` requires `account.owner === gravevaultProgramId` before decoding. |
| Wallet, pool, LP mint & Merkle leaf binding | **VERIFIED** | `inventory.ts:203-205,318-326` canonicalizes wallets to 32-byte hex to reject duplicate encodings (`wallet-duplicate`). `observation.ts:329-334,361-372` enforces `pool_address` and `lp_holder` equality. `reconcile.ts:186-246,270-298` binds `poolAddress`, `lpMint`, `ammProgramId` (against chain-read `PoolRegistry`), and verifies Merkle proof against `registry.merkleRootHex`. |
| Finalized reads, `head_lag <= 32`, & `minContextSlot` | **VERIFIED** | `rpc.ts:202,215,230` hardcodes `commitment: "finalized"` and `encoding: "base64"`. `config.ts:50` sets `D6_HEAD_LAG_TOLERANCE_SLOTS = 32` (`observation.ts:522-530`). `rpc.ts:131-137` and `observation.ts:611-617,664-671` re-check `contextSlot >= minContextSlot` client-side. |
| Trichotomy & dual-provider authority | **VERIFIED** | `observation.ts:80,569-575,729-737,837-884` enforces `record-present` / `record-absent` / `record-unavailable` and marks rows `authoritative` only with an identity-verified, independence-qualified secondary provider (`identity.ts:255-363`). Single-provider, probe-failed, or disagreeing runs stay `provisional` / `unverified` while preserving positive claim evidence (`classify.ts:110-122,173,265-494`). |
| Approval verification & transactional store | **VERIFIED** | `ownerCommit.ts:273-348,627-887` enforces full §7.2 approval (allowlisted signed commit or exact-commit owner review, `config/d6/`-only diff, fail-closed pagination, historical version verification). `store.ts:258-315,471-637` serializes per wallet via `pg_advisory_xact_lock` and rejects stale/provisional transitions. |

### 2.4 Server-Side Suppression, Watchlist API/UI & Strictly Read-Only Posture

| Check | Status | Verified Source Evidence |
| :--- | :--- | :--- |
| Server-side suppression regardless of gate | **VERIFIED** | `src/app/api/gy/claims/route.ts:128-201,290-294,337-350` runs `applySalvorSuppressionToView` unconditionally after `enforceActionableClaimsSourcePolicy`. `suppression.ts:699-716` strips `preparedClaim` to `null` for governed Salvor wallets (and on `ambiguousWithhold`) regardless of `GY_CLAIMS_ACTIONABILITY_GATE`, while preserving `claimed` / `ClaimRecord` evidence. |
| Phase 2 `P2.4` (Console PR `#35`) safety check | **VERIFIED** | PR `#35` (`8c0b47b` / `a14d767`) loopback overrides (`resolveLoopbackHttpBase`, `resolveClaimsRpcUrl`) do not modify `GY_CLAIMS_ACTIONABILITY_GATE`, `loadSuppressionInventory`, `evaluateSuppression`, or `applySalvorSuppressionToView`. |
| Strictly read-only Watchlist & D6 engine | **VERIFIED** | `d6Rpc` exposes exactly 4 read methods (`rpc.ts:67-85`). Source scan confirms zero `Keypair`, `Signer`, tx/instruction builders, or claim/redistribution triggers in `src/lib/gy/d6/` (`d6ReadOnlyBoundary.test.ts`). `watchlist.ts:212-431` is `SELECT`-only; `GET /api/gy/d6/watchlist` (`route.ts:27-74`) is read-only `no-store` with fail-closed `unavailable` envelope; `watchlist.tsx:1-524` has zero wallet imports, zero signing/claim buttons, and zero redistribution actions. |
| Freshness & machine/human ack separation | **VERIFIED** | `watchlistDisplay.ts:41,125-144` enforces 15-minute staleness (`3 × 5 min`) without ever downgrading `claimed` (surfaces separate `degradedReconciliation` banner), distinguishes `provisional` vs `authoritative`, and renders machine ack (`deliveryAckKind`/`deliveredAt`) separately from human ack (`acknowledgedBy`/`acknowledgedAt`, `watchlist.tsx:479-485`). `POST /api/gy/d6/alerts/ack` (`route.ts:37-129`) fails closed (`503 disabled`) without `GY_D6_OPERATOR_ACK_TOKEN` and never mutates machine delivery columns. |

---

## 3. Live Test Verification (`graveyield-console`)

Executed read-only against `graveyield-console` HEAD `78076dbcac8a61d03d754f7dba1f417ba84c2252` using Bun `1.3.14` (`bun install --frozen-lockfile && bun test src/lib/gy/__tests__/d6*.test.ts src/lib/gy/__tests__/claimsD6Gate.test.ts`):

- **Result:** **`385 pass, 68 skip, 0 fail`** (`2,851 expect()` calls across 18 test files, `1.005s`).
- **Skipped (68):** PostgreSQL integration tests in `d6AlertsPg.test.ts`, `d6Retention.test.ts`, `d6Store.test.ts`, and `d6WatchlistApi.test.ts` (visibly skipped locally when `GY_TEST_DATABASE_URL` is unset; executed in CI).
- **Key suites passing locally:** `claimsD6Gate.test.ts`, `d6Acceptance17x6.test.ts` (`D6-A-6.1`–`6.10`), `d6ReadOnlyBoundary.test.ts`, `d6Observation.test.ts`, `d6Classify.test.ts`, `d6Reconcile.test.ts`, `d6Suppression.test.ts`, `d6WatchlistDisplay.test.ts`, `d6Alerts.test.ts`, `d6AlertDelivery.test.ts`, `d6Runner.test.ts`, `d6HealthCoordination.test.ts`, `d6LockKey.test.ts`, `d6Staging.test.ts`.

---

## 4. Classified Findings (0 Blocking)

### Blocking
- **None.**

### Non-Blocking (Low-Priority Follow-Ups)
1. **Cross-tick genesis-change persistence (`graveyield-console/src/lib/gy/d6/runner.ts:440,1099`):** `verifyProviderGenesis` receives `null` / `previousGenesisHashes: {}` rather than persisted prior hashes. Expected-hash verification still prevents wrong-cluster runs, so this is non-blocking.
2. **Fallback `rpcMethod` label (`graveyield-console/src/lib/gy/d6/runner.ts:298`):** Stamps `rpcMethod: "get_multiple_accounts"` even when `o.sharedBatch === false` (`getAccountInfo` fallback path).
3. **`grave-indexer` `vendor/protocol` pin lag:** Pinned at `d1fa045` (PR `#199`); `graveyield-protocol` `main` (`b7768d3`) adds only docs/evidence PRs `#200` and `#201`, so zero code/ABI delta exists.
4. **Loopback GitHub token forwarding note (`graveyield-console/src/app/api/gy/claims/route.ts:94-95`):** `route.ts` itself does not forward `GY_CLAIMS_GITHUB_TOKEN` into `resolveClaimsSource`, so the route boundary is safe; direct callers of `resolveClaimsStablePointer` should avoid combining `GY_CLAIMS_GITHUB_TOKEN` with a loopback base.
5. **Operator human-ack UI deferred (`graveyield-console/docs/d6-monitoring.md:235`):** `POST /api/gy/d6/alerts/ack` is implemented and tested, while the UI trigger remains intentionally deferred to a future follow-up.

### Doc-Drift (Non-Blocking Cleanup Candidates)
1. `graveyield-console/src/lib/gy/d6/{config.ts:6,70, inventory.ts:2, ownerCommit.ts:4}` header comments still reference retired `salvor-bots/monitor/src/d6/*` (`DEF-5`).
2. `salvor-bots/docs/specs/D6_Owner_Decision_Record.md:153` (§5) still carries the historical v1.0 line *"nothing is implemented..."*, superseded by §14.1–§14.2.
3. `graveyield-console/src/lib/gy/d6/watchlistDisplay.ts:10` (and `watchlist.tsx:12-13`, `d6-monitoring.md:227`) refers to "six" display conditions while `WatchlistDisplayState` defines 7 members.
4. `graveyield-console/src/lib/gy/claimsContract.ts:24` doc-comment example shows `"format_version": 1` while code enforces `DISTRIBUTION_FORMAT_VERSION = 2`.

---

## 5. Operational Activation Boundary (Owner Supply Still Required)

Code-level D6 readiness is verified, but **production activation remains fail-closed** until the owner supplies the remaining operational inputs documented in `graveyield-console/docs/d6-owner-activation-staging.md` and `salvor-bots/docs/specs/D6_Owner_Decision_Record.md` §5:

- **Closed:** `GY_D6_D5_ACCEPTANCE_REF="GY-D5-ACCEPTANCE-2026-12-16-49812064947"` (`DR-012`, `PASS_WITH_QUALIFICATIONS`).
- **Still owner-supplied before D6 production activation:**
  1. Signed/allowlisted `config/d6/salvor-inventory.v1.json` (touching `config/d6/` only) + `GY_D6_APPROVER_ALLOWLIST` (`D6-OD-14`) + `GY_D6_INVENTORY_DIGEST`.
  2. Real deployment scope (`GY_D6_CLUSTER`, `GY_D6_GRAVEVAULT_PROGRAM_ID`, `GY_D6_EXPECTED_AMM_PROGRAM_ID`, `GY_D6_POOL_ADDRESS`, `GY_D6_LP_MINT`) and matching `GY_D6_INVENTORY_SCOPE_*`.
  3. `GY_D6_RPC_PRIMARY_URL` (HTTPS) plus independent secondary RPC and `GY_D6_PROVIDER_INDEPENDENCE_REF` (`OD-2` / `DR-008` remains `UNVERIFIED`; without it, observations remain provisional).
  4. `GY_D6_DATABASE_URL` (Managed PostgreSQL, `D6-OD-8`) and `GY_D6_OPERATOR_ACK_TOKEN`.
  5. Operational envelope, delivery, spool, coordination, and archival credentials (`D6-OD-8/9/18/24/25/26/28/30/31/33`).
  6. Live workflow dispatch run ID for `.github/workflows/d6-a-6-10-drill.yml`.
  7. Separate owner authorization (`D6-OD-13` / `OD-5`) before any change to `GY_CLAIMS_ACTIONABILITY_GATE`.

---

## 6. Risk Notes

- **Console-side control, not on-chain prevention:** P2 Salvor no-claim enforcement is strictly operational renunciation + Console-side suppression. A direct on-chain transaction by a Salvor wallet would still succeed on-chain and be detected as `claimed` by D6 monitoring (never hidden).
- **Local PG integration skips:** The 68 PostgreSQL integration tests did not execute locally (no `GY_TEST_DATABASE_URL`); their CI green status on `graveyield-console` PR `#35` covers them, and live operational drills (`d6-a-6-10-drill.yml`) remain required before activation.
- **Provider independence (`OD-2`):** Until two evidenced-independent RPC providers are qualified under `GY_D6_PROVIDER_INDEPENDENCE_REF`, D6 cannot emit authoritative `confirmed-unclaimed` classifications (all rows stay `provisional`, by fail-closed design).
- **No launch or gate authorization:** Accepting this `P3.1` read-only audit does not activate D6 in production, flip `GY_CLAIMS_ACTIONABILITY_GATE`, introduce Pyth (`OD-5`), or authorize Testnet/Mainnet launch (`OD-6`).
