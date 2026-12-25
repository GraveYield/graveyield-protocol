// SPDX-License-Identifier: Apache-2.0
//
// update_protocol_config — governance-authority-gated (`has_one = authority`
// signer check), immediate. Enforces on-chain:
//
//   * `protocol_share_bps` cannot be raised above PROTOCOL_SHARE_BPS_CEILING.
//   * Splits (LP / salvor / protocol) must sum to exactly 10_000.
//
// The 72h timelock is a governance/process commitment (Squads scheduling),
// not on-chain enforcement; this handler only validates values on apply.
//
// PRE-MAINNET-TODO(GOV): pending_authority, pending_authority_eta, and
// timelock_seconds are write-only reserved state — no instruction reads them
// and TimelockNotElapsed is never raised | reverts: none | verify: either wire
// an on-chain timelock or explicitly document these fields as reserved before
// mainnet (PROTOCOL_SPEC.md D2)

use anchor_lang::prelude::*;

use crate::constants::{BPS_DENOMINATOR, MIN_LP_BURN_BPS_FLOOR, PROTOCOL_SHARE_BPS_CEILING};
use crate::errors::GraveVaultError;
use crate::state::ProtocolConfig;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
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

#[derive(Accounts)]
pub struct UpdateProtocolConfig<'info> {
    #[account(
        mut,
        seeds = [ProtocolConfig::SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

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
        require!(v <= 10_000, GraveVaultError::SlippageExceeded);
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

pub fn handler(
    ctx: Context<UpdateProtocolConfig>,
    params: UpdateProtocolConfigParams,
) -> Result<()> {
    apply_update(&mut ctx.accounts.protocol_config, &params)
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
            timelock_seconds: 72 * 60 * 60,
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
}
