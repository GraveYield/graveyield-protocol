// SPDX-License-Identifier: Apache-2.0
//
// initialize — permissionless one-time PDA creation (`init` constraint; the
// first successful caller supplies the authority public key). Called once
// per program deployment; a second call reverts at the `init` constraint.
//
// Zero-means-default convention: every numeric param field uses `0` as
// the "accept the constant from `constants.rs`" sentinel. This lets the first
// caller initialize with all-zeros to take the canonical 40/40/20
// split and the documented operational defaults, or override individual
// fields without re-stating the rest.
//
// Charter invariants validated at write time (and re-validated by
// `update_protocol_config` on every subsequent change):
//   * `protocol_share_bps` ≤ `PROTOCOL_SHARE_BPS_CEILING` (2_000 = 20%).
//     Governance can lower but cannot raise — raising requires a
//     program upgrade, not a config update.
//   * Share split (`lp_holder + salvor + protocol`) must sum to exactly
//     10_000 bps. A split that doesn't sum is rejected with
//     `InvalidShareSplit` (7004).
//
// Parameter and oracle updates are gated by the on-chain 72h timelock (DR-015)
// (Squads transaction-buffer scheduling for the intended Mainnet posture),
// not on-chain enforcement (spec D2 deferral). `pending_authority` /
// `pending_authority_eta` / `timelock_seconds` enforce 2-step authority & timelock
// in v1.0 — no instruction reads them — see `update_protocol_config.rs`'s
// PRE-MAINNET-TODO(GOV).

use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::GraveVaultError;
use crate::state::ProtocolConfig;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeParams {
    pub authority: Pubkey,
    /// All bps fields use 0 to mean "accept defaults from constants.rs".
    pub lp_holder_share_bps: u16,
    pub salvor_share_bps: u16,
    pub protocol_share_bps: u16,
    pub max_priority_fee_ceiling_lamports: u64,
    pub max_slippage_bps: u16,
    pub jupiter_dust_threshold_lamports: u64,
    pub timelock_seconds: i64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + ProtocolConfig::INIT_SPACE,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,

    /// P1.7 (`OBS-04`): pre-seeded with the 0-byte rent-exempt minimum so
    /// small first salvages never revert with `InsufficientFundsForRent`.
    #[account(
        mut,
        seeds = [PROTOCOL_TREASURY_SEED],
        bump,
    )]
    pub protocol_treasury: SystemAccount<'info>,
}

pub fn handler(ctx: Context<Initialize>, params: InitializeParams) -> Result<()> {
    require!(
        params.authority != Pubkey::default(),
        GraveVaultError::InvariantViolation
    );

    let cfg = &mut ctx.accounts.protocol_config;

    cfg.authority = params.authority;
    cfg.pending_authority = Pubkey::default();
    cfg.pending_authority_eta = 0;

    cfg.lp_holder_share_bps = if params.lp_holder_share_bps == 0 {
        DEFAULT_LP_HOLDER_SHARE_BPS
    } else {
        params.lp_holder_share_bps
    };
    cfg.salvor_share_bps = if params.salvor_share_bps == 0 {
        DEFAULT_SALVOR_SHARE_BPS
    } else {
        params.salvor_share_bps
    };
    cfg.protocol_share_bps = if params.protocol_share_bps == 0 {
        DEFAULT_PROTOCOL_SHARE_BPS
    } else {
        params.protocol_share_bps
    };

    // Charter ceiling check.
    require!(
        cfg.protocol_share_bps <= PROTOCOL_SHARE_BPS_CEILING,
        GraveVaultError::ProtocolShareExceedsCeiling
    );

    // Splits must sum to exactly 10_000.
    let total = (cfg.lp_holder_share_bps as u32)
        + (cfg.salvor_share_bps as u32)
        + (cfg.protocol_share_bps as u32);
    require!(total == 10_000, GraveVaultError::InvalidShareSplit);

    cfg.max_priority_fee_ceiling_lamports = if params.max_priority_fee_ceiling_lamports == 0 {
        DEFAULT_MAX_PRIORITY_FEE_CEILING_LAMPORTS
    } else {
        params.max_priority_fee_ceiling_lamports
    };
    cfg.max_slippage_bps = if params.max_slippage_bps == 0 {
        DEFAULT_MAX_SLIPPAGE_BPS
    } else {
        params.max_slippage_bps
    };
    require!(
        cfg.max_slippage_bps <= HARD_MAX_SLIPPAGE_BPS,
        GraveVaultError::SlippageExceeded
    );
    cfg.jupiter_dust_threshold_lamports = if params.jupiter_dust_threshold_lamports == 0 {
        DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS
    } else {
        params.jupiter_dust_threshold_lamports
    };
    cfg.timelock_seconds = if params.timelock_seconds == 0 {
        DEFAULT_TIMELOCK_SECONDS
    } else {
        params.timelock_seconds
    };
    require!(
        cfg.timelock_seconds >= MIN_TIMELOCK_SECONDS
            && cfg.timelock_seconds <= MAX_TIMELOCK_SECONDS,
        GraveVaultError::InvariantViolation
    );

    cfg.emergency_paused = false;
    cfg.bump = ctx.bumps.protocol_config;
    // P1.3: default snapshot_oracle to initial authority (mirrors GraveScanner
    // oracle bootstrap; rotatable via timelocked config update) and set the
    // canonical 1.00% minimum LP burn floor.
    cfg.snapshot_oracle = params.authority;
    cfg.min_lp_burn_bps = DEFAULT_MIN_LP_BURN_BPS;
    cfg._reserved = [0u8; 62];

    // P1.7 (`OBS-04`): pre-seed `protocol_treasury` with the 0-byte rent-exempt
    // minimum (top up deficit only, safe even if pre-dusted by a third party).
    let rent_min = Rent::get()?.minimum_balance(0);
    let current = ctx.accounts.protocol_treasury.lamports();
    if current < rent_min {
        let deficit = rent_min
            .checked_sub(current)
            .ok_or(GraveVaultError::MathOverflow)?;
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.payer.to_account_info(),
                    to: ctx.accounts.protocol_treasury.to_account_info(),
                },
            ),
            deficit,
        )?;
    }

    Ok(())
}
