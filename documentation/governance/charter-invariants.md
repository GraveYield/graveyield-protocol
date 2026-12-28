# Charter Invariants

GraveYield separates **bytecode-enforced invariants** (impossible to violate without a program upgrade) from **process-enforced commitments** (governed by multisig policy and public notice). Governance operates under these rules, never above them.

## The Ten Invariants

| # | Invariant | Enforcement | Mechanism / Tripwire |
| --- | --- | --- | --- |
| 1 | **20% protocol share is a hard ceiling** | Bytecode | `queue_config_update` / `execute_config_update` reject `protocol_share_bps > 2,000` (`ProtocolShareExceedsCeiling`, `7005`). |
| 2 | **`lp_holder_pool_vault` is unsweepable** | Bytecode (structural) | Only Merkle-verified `claim_lp_proceeds` can debit the vault. No admin sweep instruction exists (`LpHolderPoolUnsweepable`, `7006`). |
| 3 | **Claims stay live during emergency pause** | Bytecode | `claim_lp_proceeds` never reads `emergency_paused`; pausing halts only new `salvage_pool` calls. |
| 4 | **No token, NFT, points, airdrop, or staking** | Charter / design | Zero mint authority, zero staking state, zero tokenomics layer. |
| 5 | **7-day public notice + 72h timelock on standard upgrades** | Charter (process) | Operated via Squads v4 multisig transaction buffers. |
| 6 | **24h timelock + 5-day post-mortem on emergency upgrades** | Charter (process) | Public disclosure and multisig execution commitment. |
| 7 | **72-hour minimum timelock on parameter & authority changes** | Bytecode (`DR-015`) | `PendingConfigUpdate` (`queue_config_update` → `execute_config_update`) and 2-step `propose_authority` → `accept_authority` enforce `timelock_seconds` in `72h..=30d` (`TimelockNotElapsed`, `6035` / `7014`). |
| 8 | **Multisig custody (3-of-5 launch → 4-of-7 post-audit)** | Charter (process) | Tracked for Mainnet custody ceremony under `KEYS-003`. |
| 9 | **One settlement per pool, ever** | Bytecode | Init-once `PoolRegistry` and `SalvageReceipt` PDAs block repeat settlement before any lamports move. |
| 10 | **Restitution is structural, not discretionary** | Bytecode | Unsweepable vault + non-expiring claims ensure LP funds can only reach snapshot-verified holders. |

## Immediate Circuit Breakers

Only two authority actions bypass the 72-hour timelock because they are strictly protective:

* `emergency_pause` — halts new evaluations (`grave_scanner`) or new settlements (`grave_vault`) while leaving LP claims fully operational.
* `invalidate_anchor` — blocks a specific `EligibilityAnchor` from advancing to Phase 2 certification.

## Treasury Withdrawals

`withdraw_protocol_treasury` operates exclusively on `protocol_treasury` and enforces `InsufficientTreasuryBalance` (`7031`) so the account's rent-exempt lamport floor (`Rent::minimum_balance(0)`) is always preserved.
