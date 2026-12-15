// SPDX-License-Identifier: Apache-2.0

use anchor_lang::prelude::*;

use crate::constants::{
    DEFAULT_ANCHOR_STALENESS_SECONDS, DEFAULT_CERT_TTL_SECONDS, DEFAULT_INACTIVITY_SECONDS,
    DEFAULT_LP_BURN_DUST_THRESHOLD, DEFAULT_MIN_TVL_LAMPORTS, DEFAULT_PRICE_COLLAPSE_BPS,
    MIN_ANCHOR_STALENESS_SECONDS, MIN_CERT_TTL_SECONDS, PROTOCOL_CONFIG_SEED,
};
use crate::errors::GraveScannerError;
use crate::state::ProtocolConfig;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeParams {
    pub authority: Pubkey,
    /// Use 0 to accept defaults from `constants.rs`.
    pub inactivity_seconds: u64,
    pub price_collapse_bps: u16,
    pub min_tvl_lamports: u64,
    pub anchor_staleness_seconds: u64,
    pub lp_burn_dust_threshold: u64,
    /// EligibilityCert TTL in seconds. 0 = default to `DEFAULT_CERT_TTL_SECONDS`
    /// (3600). Values below `MIN_CERT_TTL_SECONDS` (600) are rejected with
    /// `CertTtlBelowMinimum`.
    pub cert_ttl_seconds: i64,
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
}

pub fn handler(ctx: Context<Initialize>, params: InitializeParams) -> Result<()> {
    let cfg = &mut ctx.accounts.protocol_config;

    cfg.authority = params.authority;
    cfg.pending_authority = Pubkey::default();
    cfg.pending_authority_eta = 0;
    // The activity oracle starts as the initial authority (the operator's
    // governance key runs the activity indexer until a dedicated oracle
    // key is rotated in via `update_protocol_config`). See spec D8.
    cfg.activity_oracle = params.authority;
    // Same launch: the launch-price oracle key is separated from the
    // activity key so the init-once C2 baseline is not signed by the hot
    // activity key. Rotatable independently — see spec D9.
    cfg.launch_price_oracle = params.authority;

    cfg.inactivity_seconds = if params.inactivity_seconds == 0 {
        DEFAULT_INACTIVITY_SECONDS
    } else {
        params.inactivity_seconds
    };
    cfg.price_collapse_bps = if params.price_collapse_bps == 0 {
        DEFAULT_PRICE_COLLAPSE_BPS
    } else {
        require!(
            params.price_collapse_bps <= 10_000,
            GraveScannerError::InvariantViolation
        );
        params.price_collapse_bps
    };
    cfg.min_tvl_lamports = if params.min_tvl_lamports == 0 {
        DEFAULT_MIN_TVL_LAMPORTS
    } else {
        params.min_tvl_lamports
    };
    cfg.anchor_staleness_seconds = if params.anchor_staleness_seconds == 0 {
        DEFAULT_ANCHOR_STALENESS_SECONDS
    } else {
        // Same hardcoded floor as `update_protocol_config`: an explicit
        // staleness window below MIN_ANCHOR_STALENESS_SECONDS (3 epochs /
        // 6 days) would arm the permissionless sweep inside the Phase 2
        // confirmation gap. 0 keeps its "use the default" meaning.
        require!(
            params.anchor_staleness_seconds >= MIN_ANCHOR_STALENESS_SECONDS,
            GraveScannerError::InvariantViolation
        );
        params.anchor_staleness_seconds
    };
    cfg.lp_burn_dust_threshold = if params.lp_burn_dust_threshold == 0 {
        DEFAULT_LP_BURN_DUST_THRESHOLD
    } else {
        params.lp_burn_dust_threshold
    };

    let cert_ttl = if params.cert_ttl_seconds == 0 {
        DEFAULT_CERT_TTL_SECONDS
    } else {
        params.cert_ttl_seconds
    };
    require!(
        cert_ttl >= MIN_CERT_TTL_SECONDS,
        GraveScannerError::CertTtlBelowMinimum
    );
    cfg.cert_ttl_seconds = cert_ttl;

    cfg.paused = false;
    cfg.bump = ctx.bumps.protocol_config;
    cfg._reserved = [0u8; 64];

    Ok(())
}
