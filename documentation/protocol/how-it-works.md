# How GraveYield Works

GraveYield splits derelict-pool discovery, certification, and settlement cleanly across two on-chain Anchor programs plus an off-chain deterministic snapshotter.

## System Architecture

| Component | Role |
| --- | --- |
| **`grave_scanner`** (Anchor program) | Evaluates the six derelict-pool criteria, manages two-phase `EligibilityAnchor` and `EligibilityCert` PDAs, and verifies C1/C2 Ed25519 oracle attestations. |
| **`grave_vault`** (Anchor program) | Consumes a live `EligibilityCert`, verifies the `GY_SNAP1` snapshot attestation, executes atomic Raydium V4 withdrawal + Jupiter v6 conversion, distributes 40/40/20 proceeds, and serves Merkle-verified LP claims. |
| **`grave-snapshotter`** (Rust CLI) | Deterministically enumerates pre-salvage LP token holders (including beneficial owners of locked LP), builds the SHA-256 Merkle tree, and seals verifiable snapshot artifacts. |
| **`grave-indexer` & Salvage Console** | Off-chain monitoring, read-only D6 claim observation, and non-custodial LP claim preparation UI. |

## End-to-End Lifecycle

```
1. Launch Baseline     record_launch_price (ORACLE-001 168B Ed25519 attestation)
         │
         ▼
2. Phase 1 Anchor      evaluate_pool_phase_1 (all 6 criteria pass → 0x3F bitmap)
         │             writes EligibilityAnchor PDA (first_eligible_epoch)
         ▼
   [ Wait ≥ 2 consecutive Solana epochs (~4–6 days) ]
         │
         ▼
3. Phase 2 Certify     evaluate_pool_phase_2 (fresh C1 attestation + full re-eval)
         │             mints EligibilityCert PDA (default 1h TTL, floor 10m)
         ▼
4. Atomic Salvage      salvage_pool (in-place LP burn → Raydium V4 withdraw CPI
         │             → Jupiter v6 WSOL swap → 40/40/20 settlement)
         ▼
5. Permanent Claims    claim_lp_proceeds (Merkle proof → pro-rata SOL payout)
                       unsweepable vault; remains live even during emergency pause
```

## v1.0 Scope

* **Target chain:** Solana.
* **Supported AMM:** Raydium AMM V4 pools where **exactly one side is WSOL** (both orientations—`coin = WSOL` and `pc = WSOL`—are supported and proven on Mainnet-fork bytecode). Pools with no WSOL side or both WSOL sides revert fail-closed with `UnsupportedBaseToken` (`7019`) / `UnsupportedAmm` (`6003`).
* **Supported locker verification:** UNCX Raydium AMM V4 locker (`LOCKER-001`).
* **Oracle posture:** `ORACLE-001` (168-byte Ed25519 launch-price attestation) is the sole v1.0 C2 mechanism. Zero Pyth dependencies exist in v1.0 (`DR-016`; Pyth integration is deferred to v1.1).
* **Deferred to v1.1:** Non-WSOL settlement pairs (USDC/USDT), additional AMMs (CLMM, Orca Whirlpool, PumpSwap), and additional locker adapters.
