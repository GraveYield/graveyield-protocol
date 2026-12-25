// SPDX-License-Identifier: Apache-2.0
//
// GraveVault 2-step authority transfer with on-chain 72h timelock
// (`GOV-001` / P1.7 / OD-4 Option A / DR-015):
//
//   propose_authority(new_authority)
//     -> waits cfg.timelock_seconds.max(MIN_TIMELOCK_SECONDS) (>= 72h)
//     -> accept_authority()  [signed by `pending_authority`]
//   cancel_authority_transfer() [signed by current `authority`]

use anchor_lang::prelude::*;

use crate::constants::{MIN_TIMELOCK_SECONDS, PROTOCOL_CONFIG_SEED};
use crate::errors::GraveVaultError;
use crate::state::ProtocolConfig;

#[derive(Accounts)]
pub struct ProposeAuthority<'info> {
    #[account(
        mut,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct AcceptAuthority<'info> {
    #[account(
        mut,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    pub pending_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CancelAuthorityTransfer<'info> {
    #[account(
        mut,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    pub authority: Signer<'info>,
}

pub(crate) fn apply_propose_authority(
    cfg: &mut ProtocolConfig,
    new_authority: Pubkey,
    now_ts: i64,
) -> Result<i64> {
    require!(
        new_authority != Pubkey::default() && new_authority != cfg.authority,
        GraveVaultError::InvariantViolation
    );
    require!(
        cfg.pending_authority == Pubkey::default(),
        GraveVaultError::AuthorityTransferPending
    );
    let delay = cfg.timelock_seconds.max(MIN_TIMELOCK_SECONDS);
    let eta = now_ts
        .checked_add(delay)
        .ok_or(GraveVaultError::MathOverflow)?;
    cfg.pending_authority = new_authority;
    cfg.pending_authority_eta = eta;
    Ok(eta)
}

pub(crate) fn apply_accept_authority(
    cfg: &mut ProtocolConfig,
    signer: &Pubkey,
    now_ts: i64,
) -> Result<Pubkey> {
    require!(
        cfg.pending_authority != Pubkey::default(),
        GraveVaultError::NoPendingAuthorityTransfer
    );
    require_keys_eq!(
        *signer,
        cfg.pending_authority,
        GraveVaultError::Unauthorized
    );
    require!(
        now_ts >= cfg.pending_authority_eta,
        GraveVaultError::TimelockNotElapsed
    );
    let prev = cfg.authority;
    cfg.authority = cfg.pending_authority;
    cfg.pending_authority = Pubkey::default();
    cfg.pending_authority_eta = 0;
    Ok(prev)
}

pub(crate) fn apply_cancel_authority_transfer(cfg: &mut ProtocolConfig) -> Result<Pubkey> {
    require!(
        cfg.pending_authority != Pubkey::default(),
        GraveVaultError::NoPendingAuthorityTransfer
    );
    let cancelled = cfg.pending_authority;
    cfg.pending_authority = Pubkey::default();
    cfg.pending_authority_eta = 0;
    Ok(cancelled)
}

pub fn propose_authority(ctx: Context<ProposeAuthority>, new_authority: Pubkey) -> Result<()> {
    let cfg = &mut ctx.accounts.protocol_config;
    let now = Clock::get()?.unix_timestamp;
    let eta = apply_propose_authority(cfg, new_authority, now)?;
    emit!(AuthorityTransferProposed {
        current_authority: cfg.authority,
        pending_authority: new_authority,
        eta,
    });
    Ok(())
}

pub fn accept_authority(ctx: Context<AcceptAuthority>) -> Result<()> {
    let cfg = &mut ctx.accounts.protocol_config;
    let now = Clock::get()?.unix_timestamp;
    let signer = ctx.accounts.pending_authority.key();
    let previous_authority = apply_accept_authority(cfg, &signer, now)?;
    emit!(AuthorityTransferAccepted {
        previous_authority,
        new_authority: cfg.authority,
    });
    Ok(())
}

pub fn cancel_authority_transfer(ctx: Context<CancelAuthorityTransfer>) -> Result<()> {
    let cfg = &mut ctx.accounts.protocol_config;
    let cancelled_pending_authority = apply_cancel_authority_transfer(cfg)?;
    emit!(AuthorityTransferCancelled {
        authority: cfg.authority,
        cancelled_pending_authority,
    });
    Ok(())
}

#[event]
pub struct AuthorityTransferProposed {
    pub current_authority: Pubkey,
    pub pending_authority: Pubkey,
    pub eta: i64,
}

#[event]
pub struct AuthorityTransferAccepted {
    pub previous_authority: Pubkey,
    pub new_authority: Pubkey,
}

#[event]
pub struct AuthorityTransferCancelled {
    pub authority: Pubkey,
    pub cancelled_pending_authority: Pubkey,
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

    #[test]
    fn two_step_authority_lifecycle_and_guards() {
        let mut cfg = base_cfg();
        let old = cfg.authority;
        let next = Pubkey::new_unique();
        let stranger = Pubkey::new_unique();

        // None pending -> 7033.
        assert_eq!(
            apply_accept_authority(&mut cfg, &next, 1_000).unwrap_err(),
            GraveVaultError::NoPendingAuthorityTransfer.into()
        );
        assert_eq!(
            apply_cancel_authority_transfer(&mut cfg).unwrap_err(),
            GraveVaultError::NoPendingAuthorityTransfer.into()
        );

        // Zero / self -> 7022.
        assert_eq!(
            apply_propose_authority(&mut cfg, Pubkey::default(), 1_000).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        assert_eq!(
            apply_propose_authority(&mut cfg, old, 1_000).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );

        // Defensive floor: even a legacy config with timelock_seconds < 72h waits 72h.
        cfg.timelock_seconds = 0;
        let eta = apply_propose_authority(&mut cfg, next, 1_000).unwrap();
        assert_eq!(eta, 1_000 + MIN_TIMELOCK_SECONDS);
        assert_eq!(cfg.pending_authority, next);

        // Duplicate propose -> 7032.
        assert_eq!(
            apply_propose_authority(&mut cfg, stranger, 1_001).unwrap_err(),
            GraveVaultError::AuthorityTransferPending.into()
        );

        // Wrong signer -> 7000.
        assert_eq!(
            apply_accept_authority(&mut cfg, &stranger, eta).unwrap_err(),
            GraveVaultError::Unauthorized.into()
        );

        // Early accept -> 7014.
        assert_eq!(
            apply_accept_authority(&mut cfg, &next, eta - 1).unwrap_err(),
            GraveVaultError::TimelockNotElapsed.into()
        );

        // Cancel and re-propose.
        assert_eq!(apply_cancel_authority_transfer(&mut cfg).unwrap(), next);
        assert_eq!(cfg.pending_authority, Pubkey::default());
        assert_eq!(cfg.pending_authority_eta, 0);

        let eta2 = apply_propose_authority(&mut cfg, next, 2_000).unwrap();
        let prev = apply_accept_authority(&mut cfg, &next, eta2).unwrap();
        assert_eq!(prev, old);
        assert_eq!(cfg.authority, next);
        assert_eq!(cfg.pending_authority, Pubkey::default());
        assert_eq!(cfg.pending_authority_eta, 0);
    }
}
