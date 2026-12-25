// SPDX-License-Identifier: Apache-2.0
//
// GraveVault timelocked parameter updates (`GOV-001` / P1.7 / OD-4 Option A /
// DR-015). Replaces the former immediate `update_protocol_config` entrypoint
// so every sensitive config change must wait `cfg.timelock_seconds.max(72h)`:
//
//   queue_config_update(params)  -> validates fail-fast & creates PendingConfigUpdate PDA
//   execute_config_update()      -> enforces proposer == authority & now >= eta, applies atomically, closes PDA
//   cancel_config_update()       -> authority closes PendingConfigUpdate PDA (works even after authority transfer)
//
// `emergency_pause` remains intentionally immediate.

use anchor_lang::prelude::*;

use crate::constants::{
    BPS_DENOMINATOR, HARD_MAX_SLIPPAGE_BPS, MAX_TIMELOCK_SECONDS, MIN_LP_BURN_BPS_FLOOR,
    MIN_TIMELOCK_SECONDS, PENDING_CONFIG_UPDATE_SEED, PROTOCOL_CONFIG_SEED,
    PROTOCOL_SHARE_BPS_CEILING,
};
use crate::errors::GraveVaultError;
use crate::state::{PendingConfigUpdate, ProtocolConfig};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub struct UpdateProtocolConfigParams {
    pub lp_holder_share_bps: Option<u16>,
    pub salvor_share_bps: Option<u16>,
    pub protocol_share_bps: Option<u16>,
    pub max_priority_fee_ceiling_lamports: Option<u64>,
    pub max_slippage_bps: Option<u16>,
    pub jupiter_dust_threshold_lamports: Option<u64>,
    pub timelock_seconds: Option<i64>,
    /// Rotate the P1.3 snapshot oracle key whose Ed25519 signatures authorize
    /// `salvage_pool` LP-holder Merkle roots. Rejects `Pubkey::default()`.
    pub snapshot_oracle: Option<Pubkey>,
    /// Minimum LP burn floor in basis points (`MIN_LP_BURN_BPS_FLOOR..=10_000`).
    /// Rejects `0` or `> 10_000` with `InvariantViolation` (7022).
    pub min_lp_burn_bps: Option<u16>,
}

impl UpdateProtocolConfigParams {
    pub fn is_noop(&self) -> bool {
        self.lp_holder_share_bps.is_none()
            && self.salvor_share_bps.is_none()
            && self.protocol_share_bps.is_none()
            && self.max_priority_fee_ceiling_lamports.is_none()
            && self.max_slippage_bps.is_none()
            && self.jupiter_dust_threshold_lamports.is_none()
            && self.timelock_seconds.is_none()
            && self.snapshot_oracle.is_none()
            && self.min_lp_burn_bps.is_none()
    }
}

#[derive(Accounts)]
pub struct QueueConfigUpdate<'info> {
    #[account(
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + PendingConfigUpdate::INIT_SPACE,
        seeds = [PENDING_CONFIG_UPDATE_SEED],
        bump,
    )]
    pub pending_config_update: Account<'info, PendingConfigUpdate>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ExecuteConfigUpdate<'info> {
    #[account(
        mut,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(
        mut,
        close = authority,
        seeds = [PENDING_CONFIG_UPDATE_SEED],
        bump = pending_config_update.bump,
    )]
    pub pending_config_update: Account<'info, PendingConfigUpdate>,

    #[account(mut)]
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CancelConfigUpdate<'info> {
    #[account(
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(
        mut,
        close = authority,
        seeds = [PENDING_CONFIG_UPDATE_SEED],
        bump = pending_config_update.bump,
    )]
    pub pending_config_update: Account<'info, PendingConfigUpdate>,

    #[account(mut)]
    pub authority: Signer<'info>,
}

pub(crate) fn apply_update(
    cfg: &mut ProtocolConfig,
    params: &UpdateProtocolConfigParams,
) -> Result<()> {
    let next_lp = params
        .lp_holder_share_bps
        .unwrap_or(cfg.lp_holder_share_bps);
    let next_salvor = params.salvor_share_bps.unwrap_or(cfg.salvor_share_bps);
    let next_protocol = params.protocol_share_bps.unwrap_or(cfg.protocol_share_bps);

    if params.protocol_share_bps.is_some() {
        require!(
            next_protocol <= PROTOCOL_SHARE_BPS_CEILING,
            GraveVaultError::ProtocolShareExceedsCeiling
        );
    }
    let total = (next_lp as u32) + (next_salvor as u32) + (next_protocol as u32);
    require!(total == 10_000, GraveVaultError::InvalidShareSplit);

    if let Some(v) = params.max_slippage_bps {
        require!(
            (1..=HARD_MAX_SLIPPAGE_BPS).contains(&v),
            GraveVaultError::SlippageExceeded
        );
    }
    if let Some(v) = params.timelock_seconds {
        require!(
            (MIN_TIMELOCK_SECONDS..=MAX_TIMELOCK_SECONDS).contains(&v),
            GraveVaultError::InvariantViolation
        );
    }
    if let Some(v) = params.snapshot_oracle {
        require!(v != Pubkey::default(), GraveVaultError::InvariantViolation);
    }
    if let Some(v) = params.min_lp_burn_bps {
        require!(
            v >= MIN_LP_BURN_BPS_FLOOR && v <= BPS_DENOMINATOR as u16,
            GraveVaultError::InvariantViolation
        );
    }

    // All checks passed — apply atomically.
    cfg.lp_holder_share_bps = next_lp;
    cfg.salvor_share_bps = next_salvor;
    cfg.protocol_share_bps = next_protocol;
    if let Some(v) = params.max_priority_fee_ceiling_lamports {
        cfg.max_priority_fee_ceiling_lamports = v;
    }
    if let Some(v) = params.max_slippage_bps {
        cfg.max_slippage_bps = v;
    }
    if let Some(v) = params.jupiter_dust_threshold_lamports {
        cfg.jupiter_dust_threshold_lamports = v;
    }
    if let Some(v) = params.timelock_seconds {
        cfg.timelock_seconds = v;
    }
    if let Some(v) = params.snapshot_oracle {
        cfg.snapshot_oracle = v;
    }
    if let Some(v) = params.min_lp_burn_bps {
        cfg.min_lp_burn_bps = v;
    }

    Ok(())
}

pub fn queue_config_update(
    ctx: Context<QueueConfigUpdate>,
    params: UpdateProtocolConfigParams,
) -> Result<()> {
    require!(!params.is_noop(), GraveVaultError::InvariantViolation);
    let cfg = &ctx.accounts.protocol_config;
    let mut preview = (*cfg).clone();
    apply_update(&mut preview, &params)?;

    let now = Clock::get()?.unix_timestamp;
    let delay = cfg.timelock_seconds.max(MIN_TIMELOCK_SECONDS);
    let eta = now
        .checked_add(delay)
        .ok_or(GraveVaultError::MathOverflow)?;

    let pending = &mut ctx.accounts.pending_config_update;
    pending.proposer = ctx.accounts.authority.key();
    pending.queued_at = now;
    pending.eta = eta;
    pending.params = params;
    pending.bump = ctx.bumps.pending_config_update;

    emit!(ConfigUpdateQueued {
        proposer: pending.proposer,
        queued_at: now,
        eta,
    });

    Ok(())
}

pub fn execute_config_update(ctx: Context<ExecuteConfigUpdate>) -> Result<()> {
    let cfg = &mut ctx.accounts.protocol_config;
    let pending = &ctx.accounts.pending_config_update;

    // Prevent stale proposals queued by a previous authority from executing
    // after a 2-step authority transfer.
    require_keys_eq!(
        pending.proposer,
        cfg.authority,
        GraveVaultError::Unauthorized
    );

    let now = Clock::get()?.unix_timestamp;
    require!(now >= pending.eta, GraveVaultError::TimelockNotElapsed);

    apply_update(cfg, &pending.params)?;

    emit!(ConfigUpdateExecuted {
        authority: cfg.authority,
        executed_at: now,
    });

    Ok(())
}

pub fn cancel_config_update(ctx: Context<CancelConfigUpdate>) -> Result<()> {
    // Deliberately does NOT check `pending.proposer == cfg.authority` so a
    // new authority can clean up a stale queued proposal after handover.
    let now = Clock::get()?.unix_timestamp;
    emit!(ConfigUpdateCancelled {
        authority: ctx.accounts.authority.key(),
        cancelled_at: now,
    });
    Ok(())
}

#[event]
pub struct ConfigUpdateQueued {
    pub proposer: Pubkey,
    pub queued_at: i64,
    pub eta: i64,
}

#[event]
pub struct ConfigUpdateExecuted {
    pub authority: Pubkey,
    pub executed_at: i64,
}

#[event]
pub struct ConfigUpdateCancelled {
    pub authority: Pubkey,
    pub cancelled_at: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_cfg() -> ProtocolConfig {
        ProtocolConfig {
            authority: Pubkey::new_unique(),
            pending_authority: Pubkey::default(),
            pending_authority_eta: 0,
            lp_holder_share_bps: 4_000,
            salvor_share_bps: 4_000,
            protocol_share_bps: 2_000,
            max_priority_fee_ceiling_lamports: 1_000_000_000,
            max_slippage_bps: 300,
            jupiter_dust_threshold_lamports: 666_666,
            timelock_seconds: MIN_TIMELOCK_SECONDS,
            emergency_paused: false,
            bump: 255,
            snapshot_oracle: Pubkey::new_unique(),
            min_lp_burn_bps: 100,
            _reserved: [0u8; 62],
        }
    }

    fn empty_params() -> UpdateProtocolConfigParams {
        UpdateProtocolConfigParams {
            lp_holder_share_bps: None,
            salvor_share_bps: None,
            protocol_share_bps: None,
            max_priority_fee_ceiling_lamports: None,
            max_slippage_bps: None,
            jupiter_dust_threshold_lamports: None,
            timelock_seconds: None,
            snapshot_oracle: None,
            min_lp_burn_bps: None,
        }
    }

    #[test]
    fn p1_3_snapshot_oracle_rotation_and_zero_rejection() {
        let mut cfg = base_cfg();
        let next = Pubkey::new_unique();
        let mut p = empty_params();
        p.snapshot_oracle = Some(next);
        apply_update(&mut cfg, &p).unwrap();
        assert_eq!(cfg.snapshot_oracle, next);

        p.snapshot_oracle = Some(Pubkey::default());
        assert_eq!(
            apply_update(&mut cfg, &p).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        assert_eq!(cfg.snapshot_oracle, next);
    }

    #[test]
    fn p1_3_min_lp_burn_bps_bounds_enforced() {
        let mut cfg = base_cfg();
        let mut p = empty_params();
        p.min_lp_burn_bps = Some(0);
        assert_eq!(
            apply_update(&mut cfg, &p).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        p.min_lp_burn_bps = Some(10_001);
        assert_eq!(
            apply_update(&mut cfg, &p).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        assert_eq!(cfg.min_lp_burn_bps, 100);

        for valid in [1u16, 100, 10_000] {
            p.min_lp_burn_bps = Some(valid);
            apply_update(&mut cfg, &p).unwrap();
            assert_eq!(cfg.min_lp_burn_bps, valid);
        }
    }

    #[test]
    fn p1_7_slippage_and_timelock_bounds_enforced() {
        let mut cfg = base_cfg();
        let mut p = empty_params();
        assert!(p.is_noop());

        p.max_slippage_bps = Some(0);
        assert!(!p.is_noop());
        assert_eq!(
            apply_update(&mut cfg, &p).unwrap_err(),
            GraveVaultError::SlippageExceeded.into()
        );
        p.max_slippage_bps = Some(HARD_MAX_SLIPPAGE_BPS + 1);
        assert_eq!(
            apply_update(&mut cfg, &p).unwrap_err(),
            GraveVaultError::SlippageExceeded.into()
        );
        p.max_slippage_bps = Some(HARD_MAX_SLIPPAGE_BPS);
        apply_update(&mut cfg, &p).unwrap();
        assert_eq!(cfg.max_slippage_bps, HARD_MAX_SLIPPAGE_BPS);

        let mut p2 = empty_params();
        p2.timelock_seconds = Some(MIN_TIMELOCK_SECONDS - 1);
        assert_eq!(
            apply_update(&mut cfg, &p2).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        p2.timelock_seconds = Some(MAX_TIMELOCK_SECONDS + 1);
        assert_eq!(
            apply_update(&mut cfg, &p2).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        p2.timelock_seconds = Some(MAX_TIMELOCK_SECONDS);
        apply_update(&mut cfg, &p2).unwrap();
        assert_eq!(cfg.timelock_seconds, MAX_TIMELOCK_SECONDS);
    }
}
