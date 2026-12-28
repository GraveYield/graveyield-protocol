# Error Codes Reference

Authoritative on-chain error codes emitted by `grave_scanner` and `grave_vault`. Anchor offsets enum variants by `6000`; the **Code** column below is the exact on-chain emitted value.

## GraveScanner (`6000`–`6037`)

Source: `programs/grave-scanner/src/errors.rs` (codes `6012`–`6014` are intentionally reserved).

| Code | Name | Condition |
| --- | --- | --- |
| `6000` | `Unauthorized` | Caller lacks the configured governance authority. |
| `6001` | `PoolNotEligible` | Pool does not satisfy all six derelict-pool criteria. |
| `6002` | `LaunchPriceNotFound` | `LaunchPrice` PDA missing for this pool. |
| `6003` | `UnsupportedAmm` | AMM program mismatch, unsupported layout, non-WSOL/both-WSOL pair, or mis-oriented `record_launch_price` pair. |
| `6004` | `MathOverflow` | Arithmetic overflow during eligibility computation. |
| `6005` | `InvalidClock` | Clock sysvar unavailable or earlier than attested timestamp. |
| `6006` | `InvariantViolation` | Config init/update violates Mainnet threshold floors, `timelock_seconds` bounds (`72h..=30d`), non-zero authority/oracle checks, or no-op toggle/patch. |
| `6007` | `AmmAdapterUnimplemented` | AMM adapter registered as pre-Mainnet stub. |
| `6008` | `LockerAdapterUnimplemented` | Reserved locker stub slot (retired for UNCX by `LOCKER-001`). |
| `6009` | `PoolDataParseError` | Pool account data did not match expected layout. |
| `6010` | `ProtocolPaused` | GraveScanner is paused; evaluations revert (no effect on rent sweep or GraveVault claims). |
| `6011` | `CriteriaBitmapMismatch` | Phase 2 criteria bitmap disagrees with the originating `EligibilityAnchor`. |
| `6015` | `AnchorNotFound` | Phase 2 attempted without an `EligibilityAnchor` PDA. |
| `6016` | `EpochConfirmationPending` | Phase 2 attempted before `first_eligible_epoch + 2`. |
| `6017` | `AnchorInvalidated` | Anchor was invalidated by governance authority. |
| `6018` | `AnchorNotStale` | `sweep_stale_anchor` called before the staleness window elapsed. |
| `6019` | `CertTtlBelowMinimum` | `cert_ttl_seconds` below hard floor of `600`s (10 minutes). |
| `6020` | `LockerMarkerAccountRequired` | UNCX per-pool lock marker PDA missing from `remaining_accounts`. |
| `6021` | `LockerLockEvidenceRequired` | UNCX marker exists on-chain, but no `TokenLock` evidence was supplied. |
| `6022` | `InvalidLockerAccount` | Supplied locker account failed ownership, discriminator, size, or PDA validation. |
| `6023` | `LockerAccountMismatch` | Supplied `TokenLock` belongs to a different `(amm_id, lp_mint)`. |
| `6024` | `AttestationMissing` | No `ed25519_program` verify instruction immediately precedes the scanner instruction. |
| `6025` | `InvalidAttestationOffsets` | Malformed or non-canonical `Ed25519SignatureOffsets` in precompile instruction. |
| `6026` | `AttestationOracleMismatch` | Verified signer pubkey does not match `ProtocolConfig.activity_oracle` / `launch_price_oracle`. |
| `6027` | `AttestationBindingMismatch` | Attestation payload does not match instruction `(amm_program_id, pool_address)` or mints/price. |
| `6028` | `AttestationTimestampInvalid` | Attested last-swap timestamp is zero or in the future. |
| `6029` | `AttestationStale` | Attestation `issued_slot` aged out of `SlotHashes` (~512-slot window). |
| `6030` | `AttestationSlotHashMismatch` | Attested slot hash does not match `SlotHashes` entry. |
| `6031` | `AttestationSlotInvalid` | Attestation `issued_slot` is zero or in the future. |
| `6032` | `InvalidLaunchPrice` | Attested launch price is zero. |
| `6033` | `LaunchPriceMintMismatch` | Recorded `LaunchPrice` mints do not match the live pool's parsed mints. |
| `6034` | `CertStillValid` | Phase 2 re-run attempted while existing `EligibilityCert` is still live. |
| `6035` | `TimelockNotElapsed` | Queued config update or authority transfer executed before 72h+ timelock ETA. |
| `6036` | `AuthorityTransferPending` | `propose_authority` called while another transfer is pending. |
| `6037` | `NoPendingAuthorityTransfer` | `accept_authority` or `cancel_authority_transfer` called with no active proposal. |

## GraveVault (`7000`–`7033`)

Source: `programs/grave-vault/src/errors.rs`.

| Code | Name | Condition |
| --- | --- | --- |
| `7000` | `Unauthorized` | Caller lacks the configured governance authority. |
| `7001` | `InvalidEligibilityCert` | `EligibilityCert` PDA missing, invalid, or wrong owner. |
| `7002` | `EligibilityCertExpired` | `EligibilityCert` TTL elapsed; re-run Phase 2 to reissue. |
| `7003` | `ProtocolPaused` | Vault is paused; only `claim_lp_proceeds` remains callable. |
| `7004` | `InvalidShareSplit` | LP / salvor / protocol shares do not sum to `10,000` bps. |
| `7005` | `ProtocolShareExceedsCeiling` | Attempted to raise `protocol_share_bps` above the `2,000` bps (20%) Charter ceiling. |
| `7006` | `LpHolderPoolUnsweepable` | Reserved tripwire: `lp_holder_pool_vault` has no sweep instruction path in v1.0. |
| `7007` | `SlippageExceeded` | Jupiter swap slippage exceeded cap, or `max_slippage_bps` outside `1..=1,000`. |
| `7008` | `PriorityFeeExceedsCeiling` | Reserved priority-fee ceiling code (SDK/operator-enforced in v1.0). |
| `7009` | `MathOverflow` | Arithmetic overflow during settlement distribution. |
| `7010` | `InvalidClaimProof` | LP holder Merkle proof failed verification. |
| `7011` | `ClaimAlreadyProcessed` | Claim already processed for this `(pool, lp_holder)` pair. |
| `7012` | `BelowDustThreshold` | Reserved dust threshold code (v1.0 skips swap and logs residual). |
| `7013` | `PreflightFailed` | Pre-flight check against on-chain pool failed. |
| `7014` | `TimelockNotElapsed` | Queued config update or authority transfer executed before 72h+ timelock ETA. |
| `7015` | `AmmRedemptionFailed` | Raydium V4 `remove_liquidity` CPI failed or returned zero output. |
| `7016` | `JupiterSwapFailed` | Jupiter v6 swap CPI failed or returned zero output. |
| `7017` | `AmmCpiUnimplemented` | Pool owner is not Raydium V4 (stubbed AMM in v1.0). |
| `7018` | `InvalidSnapshotData` | `lp_total_supply_at_snapshot` does not match on-chain LP mint supply. |
| `7019` | `UnsupportedBaseToken` | Pool has neither or both sides as WSOL (exactly one WSOL side required in v1.0). |
| `7020` | `DustNothingToSweep` | `sweep_dust` found an empty vault memecoin ATA. |
| `7021` | `DustAlreadySwept` | `sweep_dust` already ran for this pool (one-shot by design). |
| `7022` | `InvariantViolation` | On-chain invariant violated on init, config update, authority transfer, or treasury withdrawal. |
| `7023` | `SnapshotAttestationMissing` | No `ed25519_program` verify instruction immediately precedes `salvage_pool`. |
| `7024` | `InvalidSnapshotAttestationOffsets` | Non-canonical `GY_SNAP1` precompile offsets (`192` bytes at offset `128`) or CPI-wrapper spoof. |
| `7025` | `SnapshotOracleMismatch` | Signer pubkey does not match `ProtocolConfig.snapshot_oracle`. |
| `7026` | `SnapshotAttestationBindingMismatch` | `GY_SNAP1` domain, pool, LP mint, Merkle root, supply, or min burn binding failed. |
| `7027` | `SnapshotAttestationStale` | `GY_SNAP1` `issued_slot` aged out of `SlotHashes` (~512-slot window). |
| `7028` | `SnapshotAttestationSlotHashMismatch` | `GY_SNAP1` slot hash mismatch against `SlotHashes`. |
| `7029` | `SnapshotAttestationSlotInvalid` | `GY_SNAP1` `issued_slot` is zero or in the future. |
| `7030` | `InsufficientLpBurn` | `salvor_lp_amount` below required minimum LP burn floor (`min_lp_burn_bps` / attested floor). |
| `7031` | `InsufficientTreasuryBalance` | Treasury withdrawal would breach `protocol_treasury` rent-exempt floor. |
| `7032` | `AuthorityTransferPending` | `propose_authority` called while another transfer is pending. |
| `7033` | `NoPendingAuthorityTransfer` | `accept_authority` or `cancel_authority_transfer` called with no active proposal. |
