# Settlement & LP Claims

Once `grave_scanner` issues a live `EligibilityCert`, any salvor can settle the pool atomically via `grave_vault::salvage_pool`, funding permanent, Merkle-verified restitution for original LP holders.

## Atomic Settlement (`salvage_pool`)

`salvage_pool` executes all settlement steps in a single atomic transaction:

1. **Certificate & Pause Verification:** Validates `EligibilityCert` ownership, pool binding, `0x3F` bitmap, freshness (`EligibilityCertExpired`, `7002`), and confirms `emergency_pause` is off (`ProtocolPaused`, `7003`).
2. **Snapshot Attestation (`GY_SNAP1`, `DR-014`):** Verifies the preceding `ed25519_program` instruction covering the 192-byte snapshot attestation from `ProtocolConfig.snapshot_oracle`, checking `SlotHashes` freshness, pool/LP-mint binding, and matching `lp_total_supply_at_snapshot == lp_mint.supply`.
3. **Anti-Griefing LP Burn Floor:** Enforces `salvor_lp_amount >= max(ceil(lp_supply * min_lp_burn_bps / 10_000), attested_min_lp_burn_amount)` (default `min_lp_burn_bps = 100` / 1.00%, `InsufficientLpBurn`, `7030`). LP tokens are burned **in place** from the salvor's token account.
4. **Raydium V4 Withdraw CPI:** Redeems the LP position directly from the Raydium V4 pool into WSOL and the pool's memecoin.
5. **Jupiter v6 Conversion CPI:** Converts recovered memecoin into WSOL while vetting route accounts (blocking any route touching vault custody/state accounts) and enforcing `max_slippage_bps` (default **3%** / `300` bps; hard bounds `1..=1,000` bps, `SlippageExceeded`, `7007`). If output is below `jupiter_dust_threshold_lamports` (`666,666`), the swap is skipped and retained memecoin is recorded on the receipt.
6. **40/40/20 Settlement Distribution:** Distributes net recovered lamports atomically:
   * **40% (`4,000` bps)** → `lp_holder_pool_vault` (unsweepable LP restitution pool)
   * **40% (`4,000` bps)** → Salvor wallet
   * **20% (`2,000` bps)** → `protocol_treasury` (computed as remainder, strictly capped at `<= 2,000` bps)

### Dust Recovery (`sweep_dust`)
If any memecoin remains in the vault ATA after settlement (below-threshold dust or swap residual), anyone can call the one-shot `sweep_dust` instruction to move it to the protocol treasury's ATA, close the vault ATA (returning rent to the caller), and stamp `dust_swept_at_ts` (`DustAlreadySwept`, `7021`).

## Off-Chain Snapshot & Merkle Tree (`grave-snapshotter`)

The Rust `grave-snapshotter` crate produces deterministic, byte-identical `SnapshotArtifact` files:

* **Completeness gate:** `Σ enumerated balances == lp_mint.supply` is a hard requirement; burned LP does not enumerate, and locked LP is attributed to the beneficial `TokenLock.lock_owner`.
* **Leaf format:** `SHA256(pubkey_32_bytes || balance_le_u64)` (40-byte preimage, byte-locked to `grave_vault::merkle::compute_leaf`).
* **Tree convention:** Sorted-pair SHA-256 (`min || max`); odd nodes promote unchanged without adding a proof sibling.

## LP Holder Claims (`claim_lp_proceeds`)

Original LP holders withdraw their pro-rata share of `lp_holder_pool_vault` by submitting their Merkle proof:

* **No expiration:** Claims remain open indefinitely.
* **Live during emergency pause:** `claim_lp_proceeds` intentionally does not check `emergency_paused`, so restitution can never be frozen by governance.
* **Single claim per holder:** Tracked by a per-`(pool, lp_holder)` receipt PDA (`ClaimAlreadyProcessed`, `7011`).
