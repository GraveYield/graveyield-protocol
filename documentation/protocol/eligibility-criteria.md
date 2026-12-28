# Six Derelict-Pool Criteria

All six criteria are evaluated by a single pure function (`grave-scanner/src/criteria.rs`) in both Phase 1 and Phase 2. Evaluation is **all-or-nothing**: the first failed check aborts the transaction, and a passing evaluation produces the complete `0x3F` criteria bitmap.

## Criteria Summary (Mainnet-Parity Defaults)

| ID | Criterion | Normative Rule | Launch Default | Evidence Source |
| --- | --- | --- | --- | --- |
| **C1** | Trading Inactivity | `current_unix_ts - last_swap_unix_ts >= inactivity_seconds` | **90 days** (`7,776,000`s) | 112-byte Ed25519 attestation (`activity_oracle`) + `SlotHashes` check |
| **C2** | Price Collapse | `drop_bps >= price_collapse_bps` from launch price | **99%** (`9,900` bps) | Init-once `LaunchPrice` PDA from 168-byte `ORACLE-001` attestation |
| **C3** | Minimum Residual TVL | `current_tvl_lamports >= min_tvl_lamports` | **0.5 SOL** (`500,000,000` lamports) | Live on-chain AMM vault balances |
| **C4** | LP Supply Not Burned | `lp_supply > lp_burn_dust_threshold` (strict `>`) | **`> 1,000`** raw LP units | Live SPL `lp_mint.supply` |
| **C5** | LP Not Locked | `lp_locked_amount == 0` (exact zero) | **`0`** locked units | On-chain UNCX locker marker + `TokenLock` accounts |
| **C6** | Multi-Epoch Confirmation | `current_epoch - first_eligible_epoch >= 2` + bitmap match | **2 epochs** (~4–6 days) | `EligibilityAnchor` PDA + `Clock` sysvar |

## Detailed Rules

### C1 — Trading Inactivity
Measures elapsed time since the pool's last swap against `Clock::unix_timestamp`. A caller-supplied timestamp is never trusted on its own: `last_swap_unix_ts` must be carried inside a fresh 112-byte Ed25519 attestation signed by `ProtocolConfig.activity_oracle` and verified via Solana's `ed25519_program` precompile within the ~512-slot `SlotHashes` window.

### C2 — Price Collapse from Launch
Compares the pool's current reserve ratio against its recorded `LaunchPrice` PDA in Q64.64 fixed-point math:

```
drop_bps = floor((launch_price - current_price) * 10_000 / launch_price)
```

* **Launch price definition:** The quote-per-base reserve ratio immediately before the pool's first successful swap.
* **Mint binding:** Before consuming `LaunchPrice`, the scanner verifies that the recorded `(base_mint, quote_mint)` matches the live pool's parsed mints (`LaunchPriceMintMismatch`, `6033`).
* **Zero Pyth in v1.0 (`DR-016`):** `ORACLE-001` is the sole v1.0 C2 mechanism. A pool that re-floats (`current >= launch`) yields `0` bps and fails immediately.

### C3 — Minimum Residual TVL
A derelict pool must retain at least `min_tvl_lamports` (default **0.5 SOL**) so settlement economics justify transaction and conversion costs. Pools below the floor are out of scope.

### C4 — LP Supply Not Burned
Reads the live SPL LP mint supply. If `lp_supply <= lp_burn_dust_threshold` (default `1,000` raw units), the pool is treated as effectively burned and ineligible.

### C5 — LP Not Locked
Requires `lp_locked_amount == 0`—even a single locked unit fails evaluation. For v1.0, callers must supply the UNCX per-pool lock marker PDA (`["global_lp_tracker", amm_id]`) in `remaining_accounts` (`LockerMarkerAccountRequired`, `6020`). If the marker exists on-chain, complete `TokenLock` evidence is mandatory (`LockerLockEvidenceRequired`, `6021`).

### C6 — Multi-Epoch Confirmation
Prevents transient lulls or timing manipulation from certifying a live pool. Phase 2 must run at least two full Solana epochs after Phase 1 and reproduce the anchor's exact `0x3F` criteria bitmap.
