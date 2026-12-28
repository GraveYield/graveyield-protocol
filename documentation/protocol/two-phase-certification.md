# Two-Phase Certification & Anchors

Certifying a pool for permanent liquidity settlement cannot rely on a single point-in-time observation. GraveScanner enforces a consensus-native two-phase lifecycle using **EligibilityAnchors** and short-lived **EligibilityCerts**.

## Phase 1 — Anchoring (`evaluate_pool_phase_1`)

Anyone can call `evaluate_pool_phase_1` with a fresh C1 attestation and locker evidence:

* **No state on failure:** If any criterion fails, nothing is written on-chain. An anchor's existence is itself proof that all six criteria passed at `first_eligible_epoch`.
* **Deterministic PDA:** Derived from `["eligibility_anchor", amm_program_id, pool_address]`. One anchor exists per pool; re-running Phase 1 cannot reset an existing anchor's epoch clock.

| Anchor Field | Purpose |
| --- | --- |
| `first_eligible_epoch` | Solana epoch when Phase 1 passed; used by Phase 2 to enforce the 2-epoch wait. |
| `criteria_bitmap` | Exact Phase 1 evaluator bitmap (`0x3F`). Phase 2 must reproduce it bit-for-bit. |
| `writer` | Account that paid rent for the anchor; receives rent back on `sweep_stale_anchor`. |
| `invalidated` | Set by governance via `invalidate_anchor`; permanently blocks certification from this anchor. |

## Phase 2 — Certification (`evaluate_pool_phase_2`)

No earlier than **two full Solana epochs** after `first_eligible_epoch`, anyone can call `evaluate_pool_phase_2`:

1. **Fresh C1 attestation required:** Because Phase 1's attestation aged out of the ~512-slot `SlotHashes` window days earlier, Phase 2 cannot replay stale evidence.
2. **Full re-evaluation:** All six criteria run again against live on-chain reserves, LP supply, and locks. If the pool revived (new swap, liquidity add, or new lock), Phase 2 reverts.
3. **Bitmap equality (`CriteriaBitmapMismatch`, `6011`):** If governance changed thresholds or oracle configuration mid-flight such that the evaluator output differs, certification fails and the pool must re-enter Phase 1.

## EligibilityCert Semantics

Passing Phase 2 writes the `EligibilityCert` PDA (`["eligibility_cert", amm_program_id, pool_address]`), the sole authorization object trusted by `grave_vault`:

* **Short TTL:** Default **1 hour** (`3,600`s), governance-configurable with a hard bytecode floor of **10 minutes** (`600`s, `CertTtlBelowMinimum`, `6019`).
* **One live cert per pool:** Re-running Phase 2 while a cert is still valid reverts with `CertStillValid` (`6034`).
* **Expiry-gated reissuance:** Once expired, Phase 2 can re-run the full evaluation stack to reissue the cert in place and increment `reissue_generation`.
* **Single consumption:** Init-once `PoolRegistry` and `SalvageReceipt` PDAs guarantee a pool can be settled at most once, ever.

## Anchor Housekeeping

| Instruction | Access | Behavior |
| --- | --- | --- |
| `sweep_stale_anchor` | Permissionless | Closes anchors older than `anchor_staleness_seconds` (default 14 days, hard floor 6 days) and refunds rent to `writer`. Reverts early with `AnchorNotStale` (`6018`). |
| `invalidate_anchor` | Authority (immediate) | Marks an anchor invalid so Phase 2 cannot mint a cert (`AnchorInvalidated`, `6017`). Does not revoke an already-minted cert; halting live salvage uses `grave_vault::emergency_pause`. |
