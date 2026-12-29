# Running a Salvor

Anyone can participate as a **salvor** on GraveYield Protocol. Salvors monitor Solana AMM pools for derelict liquidity, submit the permissionless certification and settlement transactions, and earn **40% of net recovered proceeds** (default split) in the same atomic settlement transaction.

{% hint style="info" %}
**Current Status:** GraveYield Protocol is **Live on Solana Testnet (Scope A)**. Mainnet salvage (`OD-6`) and automated fleet deployment (`GY_FLEET_DEPLOY_GATE=off`) remain locked until Phase 4.5 exit gates and independent external audits complete.
{% endhint %}

## How a Salvor Bot Works

A salvor keeper follows a deterministic four-stage loop against `grave_scanner` and `grave_vault`:

1. **Discover Candidates:** Monitor Raydium AMM V4 pools (with exactly one WSOL side) that meet all on-chain derelict thresholds—at least **90 days** of trading inactivity, **≥99%** price collapse from launch, **≥0.5 SOL** residual TVL, unburned LP supply (`> 1,000` raw units), and **zero** locked LP in UNCX lockers.
2. **Phase 1 — Anchor (`evaluate_pool_phase_1`):** Submit a transaction with a preceding `ed25519_program` verify instruction carrying a fresh 112-byte C1 activity attestation and UNCX locker accounts. Passing all six checks creates the pool's `EligibilityAnchor` PDA (`first_eligible_epoch`, `0x3F` bitmap).
3. **Phase 2 — Certify (`evaluate_pool_phase_2`):** After at least **two full Solana epochs** (~4–6 days), re-run evaluation with a fresh C1 attestation. If all six checks still pass and the criteria bitmap matches the anchor, `grave_scanner` mints an `EligibilityCert` PDA (default **1-hour TTL**).
4. **Atomic Settlement (`salvage_pool`):** Before the certificate expires, submit `salvage_pool` with:
   * A preceding `ed25519_program` verify instruction carrying the 192-byte `GY_SNAP1` snapshot attestation.
   * Enough LP tokens in the salvor's token account to meet the anti-griefing burn floor (`min_lp_burn_bps`, default **1.00%** of LP supply).
   * Valid Raydium V4 withdrawal accounts and a Jupiter v6 swap route respecting `max_slippage_bps` (default **3%**).

If any check fails, the entire transaction reverts atomically with zero funds moved.

## Salvor Economics & Incentives

| Parameter | Launch Default | Notes |
| --- | --- | --- |
| **Salvor Share** | **40%** (`4,000` bps) | Paid atomically to the salvor wallet in `salvage_pool`. |
| **LP Holder Share** | **40%** (`4,000` bps) | Credited to the unsweepable `lp_holder_pool_vault` for permanent Merkle claims. |
| **Protocol Share** | **20%** (`2,000` bps) | Hard bytecode ceiling; cannot be raised by governance. |
| **Minimum LP Burn Floor** | **1.00%** (`100` bps) | Prevents 1-LP-unit griefing (`InsufficientLpBurn`, `7030`). |
| **Max Swap Slippage** | **3.00%** (`300` bps) | Enforced on-chain before the Jupiter v6 swap CPI (`SlippageExceeded`, `7007`). |
| **Priority Fee Ceiling** | **1.0 SOL** (`1,000,000,000` lamports) | Operator/SDK-enforced cap to prevent unprofitable fee wars. |

## Permissionless Housekeeping

Even outside full pool settlements, anyone can run two lightweight housekeeping instructions:

* **`sweep_stale_anchor` (`grave_scanner`):** Closes any `EligibilityAnchor` older than `anchor_staleness_seconds` (default 14 days) and returns rent to the original anchor writer.
* **`sweep_dust` (`grave_vault`):** One-shot cleanup for retained post-settlement memecoin dust—transfers residual tokens to the protocol treasury ATA and refunds the closed vault ATA's rent to the caller.

## Operational & Safety Boundaries

* **Non-custodial & permissionless:** Salvors never take custody of other LP holders' funds; the protocol enforces the 40/40/20 split and LP Merkle vault directly in program bytecode.
* **No privileged fast-track:** Every salvor competes under identical on-chain eligibility rules, 2-epoch confirmation windows, and certificate TTLs.
* **Mainnet readiness:** Public reference keeper documentation and Mainnet-Beta endpoints will be published once Phase 4.5 exit gates, `OD-6`, and external security audits are signed off.
