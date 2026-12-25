// SPDX-License-Identifier: Apache-2.0
//
// GraveScanner timelocked parameter updates with Mainnet program-level floors
// (`GOV-001` / `GY-M1-SPEC-001` §9 / P1.7 / OD-4 Option A / DR-015).

use anchor_lang::prelude::*;

use crate::constants::{
    MAX_TIMELOCK_SECONDS, MIN_ANCHOR_STALENESS_SECONDS, MIN_CERT_TTL_SECONDS,
    MIN_INACTIVITY_SECONDS, MIN_LP_BURN_DUST_THRESHOLD, MIN_PRICE_COLLAPSE_BPS,
    MIN_TIMELOCK_SECONDS, MIN_TVL_LAMPORTS_FLOOR, PENDING_CONFIG_UPDATE_SEED, PROTOCOL_CONFIG_SEED,
};
use crate::errors::GraveScannerError;
use crate::state::{PendingConfigUpdate, ProtocolConfig};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub struct UpdateProtocolConfigParams {
    pub inactivity_seconds: Option<u64>,
    pub price_collapse_bps: Option<u16>,
    pub min_tvl_lamports: Option<u64>,
    pub anchor_staleness_seconds: Option<u64>,
    pub lp_burn_dust_threshold: Option<u64>,
    pub cert_ttl_seconds: Option<i64>,
    pub activity_oracle: Option<Pubkey>,
    pub launch_price_oracle: Option<Pubkey>,
    /// On-chain timelock window (`MIN_TIMELOCK_SECONDS..=MAX_TIMELOCK_SECONDS`).
    pub timelock_seconds: Option<i64>,
}

impl UpdateProtocolConfigParams {
    pub fn is_noop(&self) -> bool {
        self.inactivity_seconds.is_none()
            && self.price_collapse_bps.is_none()
            && self.min_tvl_lamports.is_none()
            && self.anchor_staleness_seconds.is_none()
            && self.lp_burn_dust_threshold.is_none()
            && self.cert_ttl_seconds.is_none()
            && self.activity_oracle.is_none()
            && self.launch_price_oracle.is_none()
            && self.timelock_seconds.is_none()
    }
}

#[derive(Accounts)]
pub struct QueueConfigUpdate<'info> {
    #[account(
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveScannerError::Unauthorized,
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
        has_one = authority @ GraveScannerError::Unauthorized,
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
        has_one = authority @ GraveScannerError::Unauthorized,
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

/// Atomic validate-then-apply enforcing all Mainnet program-level threshold
/// floors and bounds before mutating any field of `cfg`.
pub(crate) fn apply_config_update(
    cfg: &mut ProtocolConfig,
    params: &UpdateProtocolConfigParams,
) -> Result<()> {
    if let Some(v) = params.inactivity_seconds {
        require!(
            v >= MIN_INACTIVITY_SECONDS,
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.price_collapse_bps {
        require!(
            (MIN_PRICE_COLLAPSE_BPS..=10_000).contains(&v),
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.min_tvl_lamports {
        require!(
            v >= MIN_TVL_LAMPORTS_FLOOR,
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.anchor_staleness_seconds {
        require!(
            v >= MIN_ANCHOR_STALENESS_SECONDS,
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.lp_burn_dust_threshold {
        require!(
            v >= MIN_LP_BURN_DUST_THRESHOLD,
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.cert_ttl_seconds {
        require!(
            v >= MIN_CERT_TTL_SECONDS,
            GraveScannerError::CertTtlBelowMinimum
        );
    }
    if let Some(v) = params.activity_oracle {
        require!(
            v != Pubkey::default(),
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.launch_price_oracle {
        require!(
            v != Pubkey::default(),
            GraveScannerError::InvariantViolation
        );
    }
    if let Some(v) = params.timelock_seconds {
        require!(
            (MIN_TIMELOCK_SECONDS..=MAX_TIMELOCK_SECONDS).contains(&v),
            GraveScannerError::InvariantViolation
        );
    }

    // All checks passed — apply atomically.
    if let Some(v) = params.inactivity_seconds {
        cfg.inactivity_seconds = v;
    }
    if let Some(v) = params.price_collapse_bps {
        cfg.price_collapse_bps = v;
    }
    if let Some(v) = params.min_tvl_lamports {
        cfg.min_tvl_lamports = v;
    }
    if let Some(v) = params.anchor_staleness_seconds {
        cfg.anchor_staleness_seconds = v;
    }
    if let Some(v) = params.lp_burn_dust_threshold {
        cfg.lp_burn_dust_threshold = v;
    }
    if let Some(v) = params.cert_ttl_seconds {
        cfg.cert_ttl_seconds = v;
    }
    if let Some(v) = params.activity_oracle {
        cfg.activity_oracle = v;
    }
    if let Some(v) = params.launch_price_oracle {
        cfg.launch_price_oracle = v;
    }
    if let Some(v) = params.timelock_seconds {
        cfg.timelock_seconds = v;
    }

    Ok(())
}

pub fn queue_config_update(
    ctx: Context<QueueConfigUpdate>,
    params: UpdateProtocolConfigParams,
) -> Result<()> {
    require!(!params.is_noop(), GraveScannerError::InvariantViolation);
    let cfg = &ctx.accounts.protocol_config;
    let mut preview = (*cfg).clone();
    apply_config_update(&mut preview, &params)?;

    let now = Clock::get()?.unix_timestamp;
    let delay = cfg.timelock_seconds.max(MIN_TIMELOCK_SECONDS);
    let eta = now
        .checked_add(delay)
        .ok_or(GraveScannerError::MathOverflow)?;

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

    require_keys_eq!(
        pending.proposer,
        cfg.authority,
        GraveScannerError::Unauthorized
    );

    let now = Clock::get()?.unix_timestamp;
    require!(now >= pending.eta, GraveScannerError::TimelockNotElapsed);

    apply_config_update(cfg, &pending.params)?;

    emit!(ConfigUpdateExecuted {
        authority: cfg.authority,
        executed_at: now,
    });

    Ok(())
}

pub fn cancel_config_update(ctx: Context<CancelConfigUpdate>) -> Result<()> {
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
    use crate::constants::{DEFAULT_ANCHOR_STALENESS_SECONDS, DEFAULT_PRICE_COLLAPSE_BPS};
    use anchor_lang::error::Error as AnchorError;

    fn code_of(err: &AnchorError) -> u32 {
        match err {
            AnchorError::AnchorError(ae) => ae.error_code_number,
            other => panic!("expected an Anchor custom error, got {other:?}"),
        }
    }

    fn base_config() -> ProtocolConfig {
        ProtocolConfig {
            authority: Pubkey::new_unique(),
            pending_authority: Pubkey::default(),
            pending_authority_eta: 0,
            inactivity_seconds: MIN_INACTIVITY_SECONDS,
            price_collapse_bps: MIN_PRICE_COLLAPSE_BPS,
            min_tvl_lamports: MIN_TVL_LAMPORTS_FLOOR,
            anchor_staleness_seconds: DEFAULT_ANCHOR_STALENESS_SECONDS,
            lp_burn_dust_threshold: MIN_LP_BURN_DUST_THRESHOLD,
            cert_ttl_seconds: 3_600,
            paused: false,
            activity_oracle: Pubkey::new_unique(),
            launch_price_oracle: Pubkey::new_unique(),
            bump: 255,
            timelock_seconds: MIN_TIMELOCK_SECONDS,
            _reserved: [0u8; 56],
        }
    }

    fn empty_params() -> UpdateProtocolConfigParams {
        UpdateProtocolConfigParams {
            inactivity_seconds: None,
            price_collapse_bps: None,
            min_tvl_lamports: None,
            anchor_staleness_seconds: None,
            lp_burn_dust_threshold: None,
            cert_ttl_seconds: None,
            activity_oracle: None,
            launch_price_oracle: None,
            timelock_seconds: None,
        }
    }

    fn assert_unchanged(cfg: &ProtocolConfig, before: &ProtocolConfig) {
        assert_eq!(cfg.authority, before.authority);
        assert_eq!(cfg.pending_authority, before.pending_authority);
        assert_eq!(cfg.pending_authority_eta, before.pending_authority_eta);
        assert_eq!(cfg.inactivity_seconds, before.inactivity_seconds);
        assert_eq!(cfg.price_collapse_bps, before.price_collapse_bps);
        assert_eq!(cfg.min_tvl_lamports, before.min_tvl_lamports);
        assert_eq!(
            cfg.anchor_staleness_seconds,
            before.anchor_staleness_seconds
        );
        assert_eq!(cfg.lp_burn_dust_threshold, before.lp_burn_dust_threshold);
        assert_eq!(cfg.cert_ttl_seconds, before.cert_ttl_seconds);
        assert_eq!(cfg.paused, before.paused);
        assert_eq!(cfg.activity_oracle, before.activity_oracle);
        assert_eq!(cfg.launch_price_oracle, before.launch_price_oracle);
        assert_eq!(cfg.bump, before.bump);
        assert_eq!(cfg.timelock_seconds, before.timelock_seconds);
        assert_eq!(cfg._reserved, before._reserved);
    }

    #[test]
    fn p1_7_mainnet_floors_and_atomicity_enforced() {
        let mut cfg = base_config();
        let before = cfg.clone();

        let bad_cases = vec![
            {
                let mut p = empty_params();
                p.inactivity_seconds = Some(MIN_INACTIVITY_SECONDS - 1);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.price_collapse_bps = Some(MIN_PRICE_COLLAPSE_BPS - 1);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.price_collapse_bps = Some(10_001);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.min_tvl_lamports = Some(MIN_TVL_LAMPORTS_FLOOR - 1);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.anchor_staleness_seconds = Some(MIN_ANCHOR_STALENESS_SECONDS - 1);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.lp_burn_dust_threshold = Some(MIN_LP_BURN_DUST_THRESHOLD - 1);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.cert_ttl_seconds = Some(MIN_CERT_TTL_SECONDS - 1);
                (p, 6019)
            },
            {
                let mut p = empty_params();
                p.activity_oracle = Some(Pubkey::default());
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.launch_price_oracle = Some(Pubkey::default());
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.timelock_seconds = Some(MIN_TIMELOCK_SECONDS - 1);
                (p, 6006)
            },
            {
                let mut p = empty_params();
                p.timelock_seconds = Some(MAX_TIMELOCK_SECONDS + 1);
                (p, 6006)
            },
            // Atomic validate-then-apply: earlier valid field MUST NOT mutate on later error.
            {
                let mut p = empty_params();
                p.inactivity_seconds = Some(MIN_INACTIVITY_SECONDS + 100);
                p.cert_ttl_seconds = Some(599);
                (p, 6019)
            },
        ];

        for (p, want) in bad_cases {
            let err = apply_config_update(&mut cfg, &p).expect_err("invalid update must fail");
            assert_eq!(code_of(&err), want);
            assert_unchanged(&cfg, &before);
        }

        // Valid boundary update applies cleanly.
        let activity = Pubkey::new_unique();
        let launch_price = Pubkey::new_unique();
        let ok = UpdateProtocolConfigParams {
            inactivity_seconds: Some(MIN_INACTIVITY_SECONDS + 1),
            price_collapse_bps: Some(DEFAULT_PRICE_COLLAPSE_BPS),
            min_tvl_lamports: Some(MIN_TVL_LAMPORTS_FLOOR),
            anchor_staleness_seconds: Some(MIN_ANCHOR_STALENESS_SECONDS),
            lp_burn_dust_threshold: Some(MIN_LP_BURN_DUST_THRESHOLD),
            cert_ttl_seconds: Some(MIN_CERT_TTL_SECONDS),
            activity_oracle: Some(activity),
            launch_price_oracle: Some(launch_price),
            timelock_seconds: Some(MAX_TIMELOCK_SECONDS),
        };
        apply_config_update(&mut cfg, &ok).expect("valid boundaries must apply");
        assert_eq!(cfg.inactivity_seconds, MIN_INACTIVITY_SECONDS + 1);
        assert_eq!(cfg.price_collapse_bps, DEFAULT_PRICE_COLLAPSE_BPS);
        assert_eq!(cfg.min_tvl_lamports, MIN_TVL_LAMPORTS_FLOOR);
        assert_eq!(cfg.anchor_staleness_seconds, MIN_ANCHOR_STALENESS_SECONDS);
        assert_eq!(cfg.lp_burn_dust_threshold, MIN_LP_BURN_DUST_THRESHOLD);
        assert_eq!(cfg.cert_ttl_seconds, MIN_CERT_TTL_SECONDS);
        assert_eq!(cfg.activity_oracle, activity);
        assert_eq!(cfg.launch_price_oracle, launch_price);
        assert_eq!(cfg.timelock_seconds, MAX_TIMELOCK_SECONDS);
    }

    #[test]
    fn on_chain_codes_match_docs() {
        assert_eq!(u32::from(GraveScannerError::InvariantViolation), 6006);
        assert_eq!(u32::from(GraveScannerError::CertTtlBelowMinimum), 6019);
        assert_eq!(u32::from(GraveScannerError::TimelockNotElapsed), 6035);
    }
}
