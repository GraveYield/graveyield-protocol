# Phase 2.4 Exit Gate — Local Mainnet-Fork E2E Evidence (`P2-4-E2E-2026-12-26`)

- **Verdict:** `PASS`
- **Date:** `2026-12-26`
- **Environment:** Local Mainnet-fork only (`http://127.0.0.1:8899`)
- **Live Mainnet Mutation:** `false`
- **Authoritative Handoff:** `GY-PHASE2-COMPLETION-HANDOFF-2026-12-25`
- **Actionability Gate:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains preserved in all committed files across all repositories.
- **Authorization Boundary:** Completing Phase 2.4 does **NOT** authorize Testnet/Mainnet deployment, production key generation, fee collection, or live user-fund operations (`OD-6`).

## 1. Owner-Resolved Run Parameters

1. **Epoch progression mode:** Accelerated local-fork epoch progression (`slotsPerEpoch=32`) so the Phase 2 exit gate completes in minutes. Full unaccelerated 2-epoch progression was proved in `M1-RUN-2026-12-23-06` and remains required in the Phase 4 zero-deviation rehearsal.
2. **Loopback Console claim actionability gate (Option A):** `GY_CLAIMS_ACTIONABILITY_GATE=on` was set strictly as an ephemeral process environment variable, paired with a loopback mock GitHub server on `127.0.0.1`, solely during the local E2E run. All committed files remain `OFF`.

## 2. Pinned Repositories & Deterministic ELFs

| Repository | State During E2E Run | Merged Follow-Up PR |
|---|---|---|
| `graveyield-protocol` | `070ec5c` | This PR (evidence bundle + Roadmap v2.0 update) |
| `grave-indexer` | `15133cd` | — |
| `salvor-bots` | `e0158dd` + `fix/p2-4-salvor-bots-slippage-floor` (uncommitted during run) | PR `#45` (merge `4327988`, commit `f1c7861`) |
| `graveyield-console` | `f183cd8` + `fix/p2-4-console-local-fork-claims` (uncommitted during run) | PR `#35` (merge `8c0b47b`, commit `a14d767`) |
| `graveyield-site` | `24938ce` | — |

Pinned ELFs (`PROVENANCE OK`; historical NS-3 Devnet digests `e24ddc5e…` / `8c71fe9d…` are untouched):

| ELF | Program ID | SHA-256 |
|---|---|---|
| `grave_scanner.so` | `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL` | `11558ca23c7d754f9ae211552852b440410204f76e17ae880c85eb503d985194` |
| `grave_vault.so` | `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya` | `1588b5f7ca8f095075ed7c94603af1ce6426f04d89495f92141f3530e1dac54e` |
| `jupiter_v6_stub.so` | `JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4` | `8a5f60bcc6c1c5407c2e0b5ca9301a4afc038aab8b7d0b2576b99a1a80d770c7` |

## 3. Fork & Oracle Setup

- **RPC URL:** `http://127.0.0.1:8899`
- **Genesis hash:** `3gwU5JXgNu5kHgE6U12ZprPswMo4CiEwAAc62k6ujquP`
- **Slots per epoch:** `32`
- **Pool:** `EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS` (source fixture slot `485986901`)
- **LP mint:** `DPYCSBmFzHgkVKKCDU3KZvkWpPzctWEajiKCPzUC3sNY`
- **AMM program:** `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`
- **Disposable scanner activity oracle:** `FNLhtpJyiQzboMcemCMWVaKLBfdivFbz8dpxZjUGiVBE`
- **Disposable vault snapshot oracle:** `FD4HJqrNR9RUx7ZGyXe7KCTCKZrojysg3i9v7hc4KmSb`
- **Oracles distinct:** `true`

No private keys, keypair files, validator account dumps, or keyed RPC URLs are included in this bundle.

## 4. Transaction Record

| Step | Signature / Detail |
|---|---|
| `scannerInitialize` | `2511DKuB8oE1ywMupskv9mXdpd7WFFiPhTDhXAwhsA6JjtYnhnA9U98V9jri8NgvmTzzMmsychkUBTKRYaVJKqEx` |
| `vaultInitialize` | `4iUsCUsHnYckZgSFoG5UCyxtPiebFmGiJpCiDRb7oNXQob4Cvcn8VSWr7zk8N5AmnW6CJk6UFsFBvHza1Q5B6vDx` |
| `recordLaunchPriceC2` | `5JSWC1ratA1qxvNPY7H6my2Uaezz2XppmoXy5oizJiVtrLj72hYUw7Fxf6zk1ffeHWfuYM8BwTjPBFHrGAU5ExQs` |
| `evaluatePoolPhase1` | `3qpBVKuwKTmmBZYPpnGPwwdVKnJhB8DJJosVKj6Xyb5oqXApiXmkuB5XoEY6XGFBFhucGE3gRtzbKZvYVdMTn4x3` |
| `evaluatePoolPhase2` | `4i76qrD7x21Juu6mBVBSiM95wAe1HbwYzcDg2PQsT9FN6d3mXPaixjaeXcMC1c8m8A1XBKUrHCZAZXGzFLJDT4wt` |
| `rebalanceSalvorLpTo2Pct` | `2xpiUP5GuBAMhV1KNVMf4tW3xFwXmezfhMzKn99e4BpcjyPRCnTaLdtZMHcp12zcJVfzkYT6MPTPg89mEGcfMiWM` |
| `altCreateExtend1` | `5J4HY53biaxH4JARK18FVgz3yteGXanHNpGVCpPgfygKwaD2zuzHqGmj8mb1dpANgAukFs4xUFFVXY8ufeAUDC9x` |
| `altExtend2` | `5XSdvLgM5Xkso5Vy4EFXyXpDtzYVYKrHmUAxdwxGCArvar814z8gR4Xn81y9J7hKVvtapMqxCsHruzro1BTZEFQQ` |
| `salvagePoolV0Alt` | `5SbmpafXTkHs6KPeycXpCt8bCRkEzeowDuBhL74FzQJmMnNsfymMCxNTQXziBXR3kENdEjgL5USkqBTSE9Km9ysN` |

- **Salvage v0 ALT tx:** `852` bytes, `275,962` CU, ALT `6vtBuhv1jeVSFgY5D3xR1DFXH6R919wn4FLt6WrqGMSu`.
- **LP claim (`claim_lp_proceeds`, slot `3118`):** Block `3118` was pruned by `solana-test-validator` before the post-run `getBlock` query, so the raw claim transaction signature was not retrievable post-run. The claim is verified via the decoded on-chain `ClaimRecord` PDA, `PoolRegistry.claimed`, vault and wallet lamport conservation, and Console UI screenshots (see §7).

## 5. Settlement (40/40/20 Conservation)

- **Total proceeds:** `29,431,203` lamports
- **Salvor (40%):** `11,772,481` lamports
- **LP-holder bucket (40%):** `11,772,481` lamports
- **Protocol (20% + remainder):** `5,886,241` lamports
- **Conservation:** `11,772,481 + 11,772,481 + 5,886,241 = 29,431,203` (exact)
- **Protocol treasury:** `890,880` pre-salvage rent floor + `5,886,241` delta
- **`lp_holder_pool_vault` after salvage:** `12,663,361` lamports (`890,880` rent floor + `11,772,481` bucket)

## 6. Snapshot & Mock Stable-Pointer Publication

- **Snapshot slot:** `2839`
- **LP total supply at snapshot:** `20727118657968`
- **Leaf count:** `2`
- **Tree depth:** `1`
- **Merkle root:** `c084c745483721165b353852b6438beb8ed22bf4733218efa14ac799071c4112`
- **On-chain Merkle root match:** `true`
- **Mock stable-pointer versioned tag:** `claims-artifact-prod-20261226T003043Z-070ec5c00000`
- **Artifact integrity:** verified via `artifacts/mock_gh/claims-artifact.sha256`, `artifacts/mock_gh/claims-artifact-manifest.json`, and `artifacts/mock_gh/pointer_meta.json`.

## 7. Console UI Claim & Reconciliation

- **LP holder:** `E9xJbwYCNdrrPVwEPdUt4kouy7HFbvh9eHFCX9tmrLiD`
- **`ClaimRecord` PDA:** `HMoXF9TR2pVY7ezgtweYTgRkHan2w5mjRq3FunA9jqmD`
  - Owner: `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya`
  - Size: `137` bytes (`1,844,400` lamports rent)
  - `claimedAmountLamports`: `11,537,031`
  - `claimedAtSlot`: `3118`
  - `claimedAtTs`: `1798245151`
  - SDK decode verified: `true`
- **`PoolRegistry` claimed after:** `11,537,031` lamports
- **`lp_holder_pool_vault` delta:** `-11,537,031` (`12,663,361 → 1,126,330` = `890,880` rent floor + `235,450`, i.e., `235,449` salvor floor share + `1` lamport rounding dust)
- **`lpHolder` balance:** `110,000,000,000 → 110,009,687,631` (net delta `+9,687,631` = `11,537,031` payout − `1,844,400` `ClaimRecord` rent − `5,000` single-signature tx fee; exact)
- **UI state transition:** `claimable` → `claimed — on-chain record` (`confirmationUnknownTrapHit: false`)

Screenshots:
- [claims_claimable.png](artifacts/claims_claimable.png)
- [claims_reconciled.png](artifacts/claims_reconciled.png)

## 8. Bugs Discovered & Resolved During E2E

| ID | Repo | File | Summary | Status |
|---|---|---|---|---|
| `E2E-BUG-1` | `salvor-bots` | `fleet-core/src/estimator.ts` | Double-applied `effectiveSlippageBps` to `convertedWsol` after AMM fee + price impact, producing `minQuoteOutputLamports` below on-chain `salvage_pool.rs` spot floor (`7007 SlippageExceeded`). | Fixed and merged in `GraveYield/salvor-bots#45` (merge `4327988`, commit `f1c7861`) |
| `E2E-BUG-2` | `graveyield-console` | `next.config.ts` | Dev CSP `connect-src` omitted loopback `http://127.0.0.1:* http://localhost:*` (blocking local-fork browser RPC); invalid `http://[::1]:*` removed after Chromium flagged it. | Fixed and merged in `GraveYield/graveyield-console#35` (merge `8c0b47b`, commit `a14d767`) |

## 9. Follow-Up Notes Carried to Phase 3

- **`E2E-NOTE-3` (`salvor-bots/fleet-core/src/pipeline.ts`):** Raydium V4 withdraw deducts `needTakePnlCoin` + dynamic `calcPnlX` and divides by `pool.lpReserve` (not `lp_mint.supply`), yielding ~0.03% fewer tokens than `coinVault * lp / lpMint.supply` and causing `0x28` Insufficient funds if Jupiter swaps the unadjusted estimate.
- **`E2E-NOTE-4` (`salvor-bots/fleet-core/src/pipeline.ts:142`, retracted):** Initial E2E note claimed `oracle.secretKey` did not exist on `@solana/web3.js@3.1.1` `Keypair`; PR review verified `@solana/web3.js@3.1.1` declares `get secretKey(): Uint8Array` (64 bytes), so `LocalAttestationSource` has no defect there.
- **`salvor-bots/fleet-core/src/pipeline.ts:304-307` & `:349`:** `effectiveSlippage` at lines `304-307` omits the `1,000` bps clamp (clamped downstream in `estimator.ts`); `jupiterDustThresholdLamports` at line `349` is passed without a bounds check.
- **`graveyield-console/src/lib/gy/estimator.ts`:** Sync estimator port with `GraveYield/salvor-bots#45`.
- **`graveyield-console/src/app/api/gy/claims/route.ts:267`:** Pass the RPC endpoint argument to `scrubRpcError(e)`.

## 10. Contents & Integrity Check

- `p2_4_e2e_report.json` — structured report with repo commits, ELF digests, tx signatures, conservation math, and bugs/notes.
- `artifacts/c1_bundle.json` — canonical C1 evidence bundle (`local-mainnet-fork`).
- `artifacts/chain_state.json` — post-salvage chain state snapshot.
- `artifacts/sink-ledger.json` — empty sink ledger used for the local-fork snapshot.
- `artifacts/mock_gh/claims-artifact.json`, `claims-artifact-manifest.json`, `claims-artifact.sha256`, `pointer_meta.json` — mock stable-pointer publication artifacts.
- `artifacts/claims_claimable.png`, `artifacts/claims_reconciled.png` — Playwright Console UI verification captures.
- `SHA256SUMS.txt` — SHA-256 digests over all files in this directory.

Verify locally:
```bash
env -C evidence/p2_4/P2-4-E2E-2026-12-26 sha256sum -c SHA256SUMS.txt
env -C evidence/p2_4/P2-4-E2E-2026-12-26/artifacts/mock_gh sha256sum -c claims-artifact.sha256
```
