// SPDX-License-Identifier: Apache-2.0
//
// GraveVault error codes. The on-chain code numbers are stable and MUST match
// the spec (docs/error_codes.md, Combined Tech Doc v3.0.1 §3.5).
//
// Anchor's `#[error_code]` macro emits `From<MyError> for u32` as
// `(self as u32) + OFFSET`, where OFFSET defaults to 6000. We override OFFSET
// to 7000 so the discriminants below stay at 0..=14 and the on-chain codes
// land at the canonical 7000..=7014 range documented in `docs/error_codes.md`.
//
// Without the `offset = 7000` override, the explicit discriminants (7000..)
// would compound with the 6000 default offset and emit codes 13000..=13014
// instead — silently breaking every downstream consumer (indexer parsers,
// SDK error matchers, IDL clients).
//
// Do not renumber existing variants. New variants append at the next free
// discriminant.

use anchor_lang::prelude::*;

#[error_code(offset = 7000)]
pub enum GraveVaultError {
    /// On-chain code 7000. Caller lacks the configured governance authority.
    #[msg("Unauthorized: caller is not the protocol multisig.")]
    Unauthorized = 0,

    /// On-chain code 7001. EligibilityCert PDA missing or owned by the wrong program.
    #[msg("Invalid or expired EligibilityCert.")]
    InvalidEligibilityCert = 1,

    /// On-chain code 7002. EligibilityCert TTL has passed. Re-run Phase 2.
    #[msg("EligibilityCert is expired.")]
    EligibilityCertExpired = 2,

    /// On-chain code 7003. Protocol is paused — only `claim_lp_proceeds` is callable.
    #[msg("Protocol is paused. salvage_pool is unavailable.")]
    ProtocolPaused = 3,

    /// On-chain code 7004. Distribution shares did not sum to 10_000 bps.
    #[msg("Share basis-point sum is not exactly 10_000.")]
    InvalidShareSplit = 4,

    /// On-chain code 7005. `protocol_share_bps` exceeds the Charter ceiling.
    #[msg("Protocol share exceeds Charter ceiling (PROTOCOL_SHARE_BPS_CEILING).")]
    ProtocolShareExceedsCeiling = 5,

    /// On-chain code 7006. Charter invariant: `lp_holder_pool_vault` is unsweepable.
    #[msg("Charter violation: lp_holder_pool_vault is unsweepable.")]
    LpHolderPoolUnsweepable = 6,

    /// On-chain code 7007. Slippage on the Jupiter swap leg exceeded the maximum.
    #[msg("Slippage exceeded configured maximum.")]
    SlippageExceeded = 7,

    /// On-chain code 7008. Transaction priority fee exceeds the Charter ceiling.
    #[msg("Priority fee exceeds Charter ceiling.")]
    PriorityFeeExceedsCeiling = 8,

    /// On-chain code 7009. Arithmetic overflow during distribution math.
    #[msg("Arithmetic overflow during distribution.")]
    MathOverflow = 9,

    /// On-chain code 7010. Claim proof failed verification against snapshot root.
    #[msg("Claim proof failed verification against the snapshot Merkle root.")]
    InvalidClaimProof = 10,

    /// On-chain code 7011. Claim record already exists for this (pool, lp_holder).
    #[msg("Claim record already exists; proceeds were already withdrawn.")]
    ClaimAlreadyProcessed = 11,

    /// On-chain code 7012. Quote output below the Jupiter dust threshold.
    #[msg("Output below Jupiter dust threshold.")]
    BelowDustThreshold = 12,

    /// On-chain code 7013. Pre-flight check against the on-chain pool failed.
    #[msg("Pre-flight check against pool state failed.")]
    PreflightFailed = 13,

    /// On-chain code 7014. Timelock window has not yet elapsed.
    #[msg("Timelock window has not elapsed.")]
    TimelockNotElapsed = 14,

    // ----- m5 additions (CPI execution path) -----
    /// AMM remove_liquidity CPI returned an error or zero output.
    #[msg("AMM redemption CPI failed.")]
    AmmRedemptionFailed = 15,

    /// Jupiter v6 swap CPI returned an error or zero output.
    #[msg("Jupiter v6 swap CPI failed.")]
    JupiterSwapFailed = 16,

    /// AMM CPI adapter is registered but not implemented (CLMM / Orca / PumpSwap
    /// pre-mainnet stubs). Pool owner does not match the Raydium V4 program.
    /// See docs/PRE_MAINNET_CHECKLIST.md for the live list.
    #[msg("AmmCpiUnimplemented: AMM CPI adapter is a pre-mainnet stub.")]
    AmmCpiUnimplemented = 17,

    /// Snapshot `lp_total_supply_at_snapshot` does not match the on-chain
    /// LP mint supply at salvage time. The salvor's snapshot is stale or
    /// the LP supply moved between snapshot and submission.
    #[msg("Snapshot mismatch with on-chain LP token state.")]
    InvalidSnapshotData = 18,

    /// Pool base token is not WSOL. USDC/USDT base support is a v1.1
    /// deliverable that requires a token-account variant of
    /// `lp_holder_pool_vault` and protocol_treasury.
    #[msg("Unsupported base token: pool base must be WSOL (v1.0).")]
    UnsupportedBaseToken = 19,

    // ----- Phase 4 additions (D6 dust policy) -----
    /// `sweep_dust` found no retained memecoin: the vault memecoin ATA is
    /// empty (the conversion leg fully drained it) or the pool was fully
    /// converted. Nothing to recover.
    #[msg("No retained memecoin to sweep.")]
    DustNothingToSweep = 20,

    /// `sweep_dust` already ran for this pool: the receipt records the
    /// sweep timestamp and a second sweep would double-credit the treasury.
    #[msg("Dust for this pool was already swept.")]
    DustAlreadySwept = 21,

    /// On-chain code 7022. A no-op `emergency_pause` toggle (requested
    /// state equals current state) or a `ProtocolConfig` invariant violation
    /// (zero authority/snapshot_oracle or out-of-range `min_lp_burn_bps`).
    /// Mirrors GraveScanner `InvariantViolation` (6006).
    #[msg("InvariantViolation: operation violates a locked protocol invariant.")]
    InvariantViolation = 22,

    // ----- Roadmap v2.0 Phase 1 P1.3 additions (OD-3 Option A / DR-014) -----
    /// On-chain code 7023. No `ed25519_program` verify instruction immediately
    /// precedes `salvage_pool` (or the instructions/SlotHashes sysvar read failed).
    #[msg("Snapshot attestation missing: expected ed25519_program verify instruction immediately before salvage_pool.")]
    SnapshotAttestationMissing = 23,

    /// On-chain code 7024. The `ed25519_program` precompile offsets are
    /// malformed, non-canonical, invoked via a CPI wrapper (`ix.program_id !=
    /// crate::ID`), or do not bind byte-exactly to `params.snapshot_msg` at
    /// offset 128 (192 bytes).
    #[msg("Invalid snapshot attestation offsets or CPI-wrapper invocation.")]
    InvalidSnapshotAttestationOffsets = 24,

    /// On-chain code 7025. The public key covered by the runtime-verified
    /// Ed25519 signature does not equal `ProtocolConfig.snapshot_oracle` (or
    /// the configured oracle is zeroed).
    #[msg("Snapshot attestation oracle public key mismatch.")]
    SnapshotOracleMismatch = 25,

    /// On-chain code 7026. The attested snapshot message disagrees with the
    /// salvage context (wrong `GY_SNAP1` domain tag, mismatched
    /// amm/pool/lp_mint/merkle_root/supply, zero merkle root, or invalid
    /// `min_lp_burn_amount`).
    #[msg("Snapshot attestation message binding mismatch.")]
    SnapshotAttestationBindingMismatch = 26,

    /// On-chain code 7027. The snapshot attestation's `issued_slot` aged out
    /// of the `SlotHashes` sysvar (~512-slot freshness window).
    #[msg("Snapshot attestation is stale (issued_slot aged out of SlotHashes).")]
    SnapshotAttestationStale = 27,

    /// On-chain code 7028. The attested `slot_hash` does not match the chain's
    /// `SlotHashes` entry for `issued_slot`.
    #[msg("Snapshot attestation slot hash mismatch.")]
    SnapshotAttestationSlotHashMismatch = 28,

    /// On-chain code 7029. The snapshot attestation's `issued_slot` is zero
    /// or lies in the future relative to `Clock::slot`.
    #[msg("Snapshot attestation issued_slot is zero or in the future.")]
    SnapshotAttestationSlotInvalid = 29,

    /// On-chain code 7030. `params.salvor_lp_amount` is below the required
    /// minimum LP burn floor (`max(ceil(lp_supply * min_lp_burn_bps / 10_000),
    /// attested_min_lp_burn_amount)`). Closes 1-LP-unit griefing.
    #[msg("Insufficient LP burn: salvor_lp_amount is below the required minimum LP burn floor.")]
    InsufficientLpBurn = 30,

    // ----- P1.7 (OD-4 Option A / DR-015): treasury & governance codes (7031..=7033) -----
    /// On-chain code 7031. `withdraw_protocol_treasury` would drop
    /// `protocol_treasury` below the 0-byte rent-exempt minimum.
    #[msg("Insufficient treasury balance: withdrawal would violate rent-exempt minimum.")]
    InsufficientTreasuryBalance = 31,

    /// On-chain code 7032. `propose_authority` called while a
    /// `pending_authority` transfer is already active; cancel it first.
    #[msg("An authority transfer is already pending; cancel it before proposing another.")]
    AuthorityTransferPending = 32,

    /// On-chain code 7033. `accept_authority` or `cancel_authority_transfer`
    /// called when no authority transfer is pending.
    #[msg("No authority transfer is currently pending.")]
    NoPendingAuthorityTransfer = 33,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Locks down the on-chain error code numbering against accidental drift.
    ///
    /// `docs/error_codes.md` documents 7000..=7033 as the canonical GraveVault
    /// range. Without `#[error_code(offset = 7000)]`, Anchor would add the
    /// default 6000 offset on top of any explicit discriminant — silently
    /// shifting every code by +6000 and breaking downstream consumers.
    #[test]
    fn on_chain_codes_match_docs() {
        let cases: &[(GraveVaultError, u32)] = &[
            (GraveVaultError::Unauthorized, 7000),
            (GraveVaultError::InvalidEligibilityCert, 7001),
            (GraveVaultError::EligibilityCertExpired, 7002),
            (GraveVaultError::ProtocolPaused, 7003),
            (GraveVaultError::InvalidShareSplit, 7004),
            (GraveVaultError::ProtocolShareExceedsCeiling, 7005),
            (GraveVaultError::LpHolderPoolUnsweepable, 7006),
            (GraveVaultError::SlippageExceeded, 7007),
            (GraveVaultError::PriorityFeeExceedsCeiling, 7008),
            (GraveVaultError::MathOverflow, 7009),
            (GraveVaultError::InvalidClaimProof, 7010),
            (GraveVaultError::ClaimAlreadyProcessed, 7011),
            (GraveVaultError::BelowDustThreshold, 7012),
            (GraveVaultError::PreflightFailed, 7013),
            (GraveVaultError::TimelockNotElapsed, 7014),
            (GraveVaultError::AmmRedemptionFailed, 7015),
            (GraveVaultError::JupiterSwapFailed, 7016),
            (GraveVaultError::AmmCpiUnimplemented, 7017),
            (GraveVaultError::InvalidSnapshotData, 7018),
            (GraveVaultError::UnsupportedBaseToken, 7019),
            (GraveVaultError::DustNothingToSweep, 7020),
            (GraveVaultError::DustAlreadySwept, 7021),
            (GraveVaultError::InvariantViolation, 7022),
            (GraveVaultError::SnapshotAttestationMissing, 7023),
            (GraveVaultError::InvalidSnapshotAttestationOffsets, 7024),
            (GraveVaultError::SnapshotOracleMismatch, 7025),
            (GraveVaultError::SnapshotAttestationBindingMismatch, 7026),
            (GraveVaultError::SnapshotAttestationStale, 7027),
            (GraveVaultError::SnapshotAttestationSlotHashMismatch, 7028),
            (GraveVaultError::SnapshotAttestationSlotInvalid, 7029),
            (GraveVaultError::InsufficientLpBurn, 7030),
            (GraveVaultError::InsufficientTreasuryBalance, 7031),
            (GraveVaultError::AuthorityTransferPending, 7032),
            (GraveVaultError::NoPendingAuthorityTransfer, 7033),
        ];
        for (variant, expected) in cases {
            let actual: u32 = u32::from(*variant);
            assert_eq!(
                actual,
                *expected,
                "{} expected on-chain code {}, got {}",
                variant.name(),
                expected,
                actual,
            );
        }
    }
}
