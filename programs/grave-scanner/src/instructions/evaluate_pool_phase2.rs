// SPDX-License-Identifier: Apache-2.0
//
// Phase 2 of evaluate_pool. Re-verifies all six criteria after the
// multi-epoch confirmation gap and issues an `EligibilityCert` (TTL =
// `ProtocolConfig.cert_ttl_seconds`, governance-configurable, default 1h,
// floored at MIN_CERT_TTL_SECONDS=600s). GraveVault consumes the cert to
// authorise `salvage_pool`.
//
// Cert lifecycle (spec D10, Phase 1.4): the cert PDA is created with
// `init_if_needed` and the handler re-issues IN PLACE when the existing
// cert is expired. One gate covers every state: a fresh (zeroed) PDA has
// `expires_at == 0` (reissuable), an expired cert is reissuable, a live
// cert reverts `CertStillValid` (6034) — so two live certs for one pool
// are structurally impossible (single PDA + this gate). Reissuance runs
// the FULL verification stack below — fresh C1 attestation, six criteria,
// locker evidence, mint-pair check, bitmap equality. There is no
// shortcut path to a cert.
//
// Failed salvage needs no special handling: `salvage_pool` reverts
// atomically (cert untouched — retry within the TTL works), the vault's
// init-once PoolRegistry/SalvageReceipt PDAs permanently settle a
// salvaged pool, and a drained pool fails re-certification at Criterion
// 3 (min TVL) regardless.
//
// Phase 2 also enforces that the bitmap matches the originating
// EligibilityAnchor — a Phase 1 pass cannot be downgraded silently.

use anchor_lang::prelude::*;

use crate::adapters::{self, PoolData};
use crate::attestation::{self, ATTESTATION_MSG_LEN};
use crate::constants::{ELIGIBILITY_ANCHOR_SEED, ELIGIBILITY_CERT_SEED, LAUNCH_PRICE_SEED};
use crate::criteria::{self, CriteriaInputs, CriteriaThresholds, Phase};
use crate::errors::GraveScannerError;
use crate::state::{EligibilityAnchor, EligibilityCert, LaunchPrice, ProtocolConfig};

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct EvaluatePoolPhase2Params {
    pub amm_program_id: Pubkey,
    pub pool_address: Pubkey,
    /// Indexer-signed Criterion 1 attestation — same canonical 112-byte
    /// format as Phase 1 (see `evaluate_pool_phase1.rs` / spec §5 D8).
    /// Must be issued fresh for Phase 2: the multi-epoch confirmation gap
    /// guarantees the Phase 1 attestation's slot has aged out of
    /// SlotHashes, so only a newly signed attestation can pass.
    pub msg: [u8; ATTESTATION_MSG_LEN],
}

#[derive(Accounts)]
#[instruction(params: EvaluatePoolPhase2Params)]
pub struct EvaluatePoolPhase2<'info> {
    #[account(seeds = [ProtocolConfig::SEED], bump = protocol_config.bump)]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(
        seeds = [
            ELIGIBILITY_ANCHOR_SEED,
            params.amm_program_id.as_ref(),
            params.pool_address.as_ref(),
        ],
        bump = eligibility_anchor.bump,
    )]
    pub eligibility_anchor: Account<'info, EligibilityAnchor>,

    // `init_if_needed` + the expiry gate in the handler implement the
    // D10 lifecycle: first issue on a fresh PDA, in-place reissue after
    // expiry, `CertStillValid` on a live cert. The handler writes every
    // field unconditionally, so no stale data survives a reissue.
    #[account(
        init_if_needed,
        payer = writer,
        space = 8 + EligibilityCert::INIT_SPACE,
        seeds = [
            ELIGIBILITY_CERT_SEED,
            params.amm_program_id.as_ref(),
            params.pool_address.as_ref(),
        ],
        bump,
    )]
    pub eligibility_cert: Account<'info, EligibilityCert>,

    #[account(
        seeds = [
            LAUNCH_PRICE_SEED,
            params.amm_program_id.as_ref(),
            params.pool_address.as_ref(),
        ],
        bump = launch_price.bump,
    )]
    pub launch_price: Account<'info, LaunchPrice>,

    /// CHECK: AMM-specific introspection (re-verification of all six
    /// criteria) is dispatched through the `adapters` module. Vault and
    /// lp_mint accounts are passed via `remaining_accounts`.
    pub pool: UncheckedAccount<'info>,

    /// CHECK: instructions sysvar, address-constrained. Used to locate
    /// the `ed25519_program` verify instruction and this instruction's
    /// own data for attestation offset validation (ORACLE-002).
    #[account(address = solana_sdk_ids::sysvar::instructions::id())]
    pub instruction_sysvar: UncheckedAccount<'info>,

    /// CHECK: slot hashes sysvar, address-constrained. Anchors the
    /// attestation's `issued_slot` to a real recent slot (freshness).
    #[account(address = solana_sdk_ids::sysvar::slot_hashes::id())]
    pub slot_hashes: UncheckedAccount<'info>,

    #[account(mut)]
    pub writer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<EvaluatePoolPhase2>, params: EvaluatePoolPhase2Params) -> Result<()> {
    let cfg = &ctx.accounts.protocol_config;
    require!(!cfg.paused, GraveScannerError::ProtocolPaused);

    let clock = Clock::get().map_err(|_| GraveScannerError::InvalidClock)?;
    let anchor_account = &ctx.accounts.eligibility_anchor;

    require!(
        !anchor_account.invalidated,
        GraveScannerError::AnchorInvalidated
    );

    // Criterion 1 evidence: fresh indexer-signed attestation (ORACLE-002,
    // Phase 1.2 / spec D8). The Phase 1 attestation cannot be replayed
    // here — its issued_slot has aged out of SlotHashes during the
    // multi-epoch confirmation gap.
    let attested_last_swap_ts = attestation::verify_last_swap_attestation(
        &ctx.accounts.instruction_sysvar,
        &ctx.accounts.slot_hashes,
        attestation::AttestationRef {
            msg: &params.msg,
            amm_program_id: &params.amm_program_id,
            pool_address: &params.pool_address,
            oracle: &cfg.activity_oracle,
        },
        clock.unix_timestamp,
        clock.slot,
    )?;

    require_keys_eq!(
        params.amm_program_id,
        *ctx.accounts.pool.owner,
        GraveScannerError::UnsupportedAmm
    );
    let pool_data: PoolData = adapters::extract_pool_data(
        &ctx.accounts.pool.to_account_info(),
        &params.pool_address,
        ctx.remaining_accounts,
    )?;

    // Criterion 2 integrity (ORACLE-001, Phase 1.3 / spec D9): the
    // recorded launch-price baseline must belong to the same token pair
    // as the live pool. A record made for a different pair can never
    // feed the C2 collapse math — fail closed here.
    require!(
        ctx.accounts.launch_price.base_mint == pool_data.base_mint
            && ctx.accounts.launch_price.quote_mint == pool_data.quote_mint,
        GraveScannerError::LaunchPriceMintMismatch
    );

    // Locker introspection. v1.0 supports the UNCX Raydium V4 locker
    // (LOCKER-001, Phase 1.1): the per-pool marker PDA gates the check —
    // absent on chain = no lock ever created (proven zero); present =
    // TokenLock evidence must be supplied and is strictly validated
    // (ownership + discriminator + PDA re-derivation + (pool, mint)
    // binding). See `adapters/locker.rs` for the evidence model.
    let lp_locked_amount = adapters::locker::locked_lp_amount(
        &pool_data.lp_mint,
        &params.pool_address,
        ctx.remaining_accounts,
    )?;

    let inputs = CriteriaInputs {
        last_swap_unix_ts: attested_last_swap_ts,
        current_unix_ts: clock.unix_timestamp,
        launch_price_q64x64: ctx.accounts.launch_price.launch_price_q64x64,
        current_price_q64x64: pool_data.current_price_q64x64()?,
        current_tvl_lamports: pool_data.quote_reserve,
        lp_supply: pool_data.lp_supply,
        lp_locked_amount,
        current_epoch: clock.epoch,
        anchor_first_eligible_epoch: Some(anchor_account.first_eligible_epoch),
    };
    let thresholds = CriteriaThresholds {
        inactivity_seconds: cfg.inactivity_seconds,
        price_collapse_bps: cfg.price_collapse_bps,
        min_tvl_lamports: cfg.min_tvl_lamports,
        lp_burn_dust_threshold: cfg.lp_burn_dust_threshold,
    };
    let bitmap = criteria::evaluate(&inputs, &thresholds, Phase::Two)?;

    // Phase 2 must reproduce the same bitmap that Phase 1 produced. A
    // mismatch signals that the criteria semantics drifted between phases
    // (parameter change, adapter upgrade, etc.) — refuse to certify.
    require!(
        bitmap == anchor_account.criteria_bitmap,
        GraveScannerError::CriteriaBitmapMismatch
    );

    // Lifecycle gate (spec D10): a live cert can never be overwritten.
    // A fresh PDA (expires_at == 0) and an expired cert both pass — the
    // account is then fully rewritten below.
    require!(
        ctx.accounts
            .eligibility_cert
            .is_expired(clock.unix_timestamp),
        GraveScannerError::CertStillValid
    );

    let cert = &mut ctx.accounts.eligibility_cert;
    cert.amm_program_id = params.amm_program_id;
    cert.pool_address = params.pool_address;
    cert.writer = ctx.accounts.writer.key();
    cert.anchor_epoch = anchor_account.first_eligible_epoch;
    cert.cert_epoch = clock.epoch;
    cert.issued_at = clock.unix_timestamp;
    // TTL is governance-configurable per ProtocolConfig (with a hardcoded
    // floor enforced in `update_protocol_config`). Reading here keeps cert
    // freshness in lockstep with the live config.
    cert.expires_at = clock
        .unix_timestamp
        .checked_add(cfg.cert_ttl_seconds)
        .ok_or(GraveScannerError::MathOverflow)?;
    cert.criteria_bitmap = bitmap;
    // 1 = first issue, N = Nth reissue (auditable repeated-Phase-2
    // counter; the zeroed fresh PDA starts at 0).
    cert.reissue_generation = cert
        .reissue_generation
        .checked_add(1)
        .ok_or(GraveScannerError::MathOverflow)?;
    cert.bump = ctx.bumps.eligibility_cert;
    cert._reserved = [0u8; 56];

    emit!(EligibilityCertIssued {
        amm_program_id: params.amm_program_id,
        pool_address: params.pool_address,
        writer: ctx.accounts.writer.key(),
        anchor_epoch: cert.anchor_epoch,
        cert_epoch: cert.cert_epoch,
        expires_at: cert.expires_at,
        criteria_bitmap: bitmap,
        generation: cert.reissue_generation,
    });

    Ok(())
}

#[event]
pub struct EligibilityCertIssued {
    pub amm_program_id: Pubkey,
    pub pool_address: Pubkey,
    pub writer: Pubkey,
    pub anchor_epoch: u64,
    pub cert_epoch: u64,
    pub expires_at: i64,
    pub criteria_bitmap: u8,
    /// 1 = first issue, N = Nth reissue (spec D10).
    pub generation: u64,
}
