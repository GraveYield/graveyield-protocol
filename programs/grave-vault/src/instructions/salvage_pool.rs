// SPDX-License-Identifier: Apache-2.0
//
// salvage_pool — the core settlement instruction.
//
//   Pre-flight (m3, unchanged):
//     1. Protocol not paused.
//     2. EligibilityCert is fresh, owned by GraveScanner, covers this pool.
//     3. Cert's criteria_bitmap equals ALL_CRITERIA_MASK (all six criteria).
//     4. Cert binds to params' amm_program_id + pool_address.
//     5. Pool account matches params.pool_address.
//     6. Lazy-init lp_holder_pool_vault (system-owned PDA, 0 data).
//
//   Execution (m5 -> Phase 3 -> Roadmap v2.0 P1.4 / P1.5):
//     7. Validate transient `vault_sol_holding_account` is system-owned and
//        zero-data (no 890,880 rent lockup; WSOL close funds it and the end
//        of the handler drains it cleanly back to 0 lamports, P1.4(c)).
//     8. Derive base orientation from the pool's ON-CHAIN AmmInfo mints
//        (coin_mint@400 / pc_mint@432): exactly one side must be WSOL,
//        else `UnsupportedBaseToken` (7019) BEFORE any CPI (CPI-010).
//        The submitted `lp_mint` and `memecoin_mint` are bound to the
//        pool's own bytes (PreflightFailed 7013 otherwise).
//     9. LP is burned IN PLACE in the salvor's account by the Raydium V4
//        withdraw CPI: the salvor signs the salvage transaction and acts
//        as the withdraw's `user_owner`; proceeds land in vault-owned
//        token accounts. `vault_authority` PDA-signs nothing on this leg.
//    10. Validate vault LP burn amount == params.salvor_lp_amount and
//        cross-check params.lp_total_supply_at_snapshot against the
//        on-chain lp_mint.supply (InvalidSnapshotData).
//    11. Snapshot pre-withdraw memecoin ATA balance and pre-withdraw pool
//        reserves, then dispatch to AMM-specific remove_liquidity CPI.
//        Returns (base_received, memecoin_received) via pre/post balance
//        snapshots. Requires base_received > 0.
//    12. Compute pool-implied WSOL value (P1.5):
//        `implied_wsol_out = memecoin_received * wsol_reserve / memecoin_reserve`,
//        using post-withdraw reserves when both are non-zero and falling back
//        cleanly to pre-withdraw reserves when a 100% LP burn empties a
//        vault (zero `MathOverflow`). Gate the Jupiter swap leg on
//        `implied_wsol_out >= jupiter_dust_threshold_lamports` (with
//        `memecoin_received == 0` and `u64::MAX` always skipping).
//    13. Route-account vetting (Phase 3 N1 + P1.4(b)): when the swap leg is
//        active, every Jupiter route account is checked against:
//          a. the 9 vault custody/state accounts (registry, receipt,
//             LP-holder vault, treasury, SOL holding, config, cert, salvor,
//             salvor LP ATA),
//          b. any account owned by `crate::ID` (foreign pools' state),
//          c. any SPL Token / Token-2022 token account whose `owner`,
//             `delegate`, or `close_authority` is `vault_authority`, OTHER
//             than this salvage's `vault_base_token_account` and
//             `vault_memecoin_token_account` (closes cross-pool dust theft),
//          d. presence of `vault_base_token_account` as destination.
//    14. Slippage ceiling (Phase 3 SLIP-001/B6 + P1.4(a) + VAULT-03): with
//        the swap leg active, enforce `min_quote_output_lamports >=
//        cp_reference_wsol_out * (1 - cap/10_000)` BEFORE the swap CPI
//        (SlippageExceeded 7007), where `cp_reference_wsol_out` uses the
//        constant-product formula `memecoin_received * wsol_reserve /
//        (memecoin_reserve + memecoin_received)` so AMM price impact on
//        large LP withdrawals does not produce an unachievable floor.
//        Execute Jupiter v6 swap CPI (`vault_authority` PDA-signs):
//          a. Assert `swap_result.output_amount >= min_quote_output_lamports`
//             using `jupiter_swap`'s exact pre/post delta (closes pre-funded
//             WSOL slippage bypass, P1.4(a)).
//          b. Assert post-swap custody invariants: `vault_authority` lost no
//             lamports / stayed system-owned 0-data; both vault ATAs retain
//             `owner == vault_authority` with no delegate/close_authority;
//             `vault_memecoin_token_account.amount >= pre_withdraw_memecoin`
//             (closes same-mint cross-pool dust theft, P1.4(b)).
//        Else: skip swap (D6). The retained memecoin stays in the vault
//        memecoin ATA, is recorded on `SalvageReceipt.dust_memecoin_lamports`
//        (net of any pre-existing same-mint dust), and is recovered
//        permissionlessly by `sweep_dust` (Phase 4).
//    15. Close vault_base_token_account (now holding the entire WSOL
//        recovery): destination = vault_sol_holding_account. Returns
//        WSOL + ATA rent as native SOL.
//    16. Compute 40/40/20 split via u128 math; rounding remainder routed
//        to protocol. Three canonical system_program::transfer calls out of
//        `vault_sol_holding_account`, followed by reclaiming the remaining
//        holding balance (ATA rent + any residual dust) back to `salvor` so
//        `vault_sol_holding_account` drains cleanly to 0 lamports (P1.4(c)).
//    17. Populate PoolRegistry (merkle_root, lp_total_supply_at_snapshot,
//        lp_holder_pool_total_lamports).
//    18. Populate SalvageReceipt (all four amounts + timestamps).
//    19. Emit PoolSalvaged + SalvageCompleted.
//
//   The handler is parametric over `'info` because the CPI helpers take
//   `RemoveLiquidityInput<'_, 'info>` with the slice and the
//   AccountInfo<'info>s sharing the same lifetime (avoids E0621 elided-
//   lifetime errors documented in the failure-pattern memory).

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke_signed;
use anchor_lang::solana_program::program_option::COption;
use anchor_lang::system_program::{self, CreateAccount};
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, CloseAccount, Mint, SyncNative, Token, TokenAccount};

use crate::attestation::{self, SnapshotAttestationRef, SNAPSHOT_ATTESTATION_MSG_LEN};
use crate::constants::*;
use crate::cpi::jupiter::{swap as jupiter_swap, JupiterSwapInput};
use crate::cpi::raydium_v4::ra_idx;
use crate::cpi::{dispatch_remove_liquidity, RemoveLiquidityInput};
use crate::errors::GraveVaultError;
use crate::state::{PoolRegistry, ProtocolConfig, SalvageReceipt};

use grave_scanner::state::EligibilityCert;

/// Bitmap mask for "all six derelict-pool criteria pass" on an EligibilityCert.
///
/// Must match `grave_scanner::criteria::ALL_CRITERIA_MASK`. Hardcoded here
/// rather than imported so a misnamed re-export on the Scanner side fails
/// at compile time rather than silently. Updating this constant requires
/// updating the Scanner-side mask in lock-step (see Combined Tech Doc §3.5).
pub const ALL_CRITERIA_MASK: u8 = 0b00111111; // 0x3F = 6 criteria

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct SalvagePoolParams {
    pub amm_program_id: Pubkey,
    pub pool_address: Pubkey,
    /// Off-chain LP-holder snapshot Merkle root (32 bytes). Cryptographically
    /// bound to `snapshot_msg` signed by `ProtocolConfig.snapshot_oracle`
    /// (P1.3 / OD-3 Option A / DR-014).
    pub lp_snapshot_merkle_root: [u8; 32],
    /// LP token total supply at snapshot. Bound to `snapshot_msg` AND
    /// cross-checked against on-chain `lp_mint.supply` at salvage time — must
    /// equal it (`InvalidSnapshotData` 7018 otherwise) since the snapshot is
    /// the basis for claim-side pro-rata math.
    pub lp_total_supply_at_snapshot: u64,
    /// Minimum WSOL output from the Jupiter swap leg (slippage floor on
    /// the memecoin → WSOL conversion only, NOT a total-recovery floor).
    /// Set by salvor based on Jupiter's quote ± slippage tolerance.
    pub min_quote_output_lamports: u64,

    // ---- m5 additions ----
    /// LP amount the salvor burns in place via the AMM withdraw CPI. Must be
    /// `>= max(ceil(lp_mint.supply * cfg.min_lp_burn_bps / 10_000),
    /// attested_min_lp_burn_amount)` (`InsufficientLpBurn` 7030 otherwise).
    pub salvor_lp_amount: u64,
    /// Oracle-signed LP-holder snapshot attestation (192 bytes, canonical
    /// `GY_SNAP1` layout in `crate::attestation`, P1.3 / OD-3 Option A / DR-014).
    /// Placed immediately BEFORE variable-length `jupiter_route_data` so its
    /// byte offset inside `salvage_pool` instruction data is pinned at the
    /// compile-time constant `SNAPSHOT_IX_MSG_OFFSET` (`128..320`).
    ///
    /// The transaction MUST carry an `ed25519_program` verify instruction
    /// immediately before `salvage_pool` covering exactly these 192 bytes with
    /// `ProtocolConfig.snapshot_oracle` as the public key.
    pub snapshot_msg: [u8; SNAPSHOT_ATTESTATION_MSG_LEN],
    /// Jupiter v6 route instruction data (encoded `route` or
    /// `shared_accounts_route` ix), pre-computed off-chain by the salvor's bot
    /// via Jupiter's quote API and forwarded verbatim to the Jupiter v6 program.
    /// Note (P1.4(b)): multi-hop routes MUST use `shared_accounts_route`
    /// (`useSharedAccounts=true`) so intermediate token accounts are owned by
    /// Jupiter's authority rather than `vault_authority` (foreign
    /// `vault_authority`-controlled token accounts are rejected with `7013`).
    pub jupiter_route_data: Vec<u8>,
    /// Optional per-tx slippage override (in bps). If `Some`, the effective
    /// slippage cap tightens to `min(override, config.max_slippage_bps,
    /// HARD_MAX_SLIPPAGE_BPS)`. A floor below the pool-implied conversion
    /// minus this cap reverts `SlippageExceeded` BEFORE the swap CPI
    /// (Phase 3, SLIP-001).
    pub max_slippage_bps_override: Option<u16>,
    /// Number of `route_accounts` for the Jupiter swap — first N accounts
    /// in `remaining_accounts` after the Raydium V4 portion. The Raydium
    /// V4 portion is the first `RAYDIUM_V4_WITHDRAW_REMAINING_ACCOUNTS_REQUIRED`
    /// (= 13); Jupiter accounts follow. Total = 13 + this value.
    pub jupiter_route_accounts_len: u8,
}

#[derive(Accounts)]
#[instruction(params: SalvagePoolParams)]
pub struct SalvagePool<'info> {
    #[account(seeds = [ProtocolConfig::SEED], bump = protocol_config.bump)]
    pub protocol_config: Box<Account<'info, ProtocolConfig>>,

    /// EligibilityCert PDA from the GraveScanner program.
    #[account(
        seeds = [
            ELIGIBILITY_CERT_SEED,
            params.amm_program_id.as_ref(),
            params.pool_address.as_ref(),
        ],
        seeds::program = grave_scanner::ID,
        bump = eligibility_cert.bump,
    )]
    pub eligibility_cert: Box<Account<'info, EligibilityCert>>,

    /// Per-pool registry; init-on-PDA is the canonical double-salvage defense.
    #[account(
        init,
        payer = salvor,
        space = 8 + PoolRegistry::INIT_SPACE,
        seeds = [POOL_REGISTRY_SEED, params.pool_address.as_ref()],
        bump,
    )]
    pub pool_registry: Box<Account<'info, PoolRegistry>>,

    /// Per-pool immutable receipt; second canonical defense layer.
    #[account(
        init,
        payer = salvor,
        space = 8 + SalvageReceipt::INIT_SPACE,
        seeds = [SALVAGE_RECEIPT_SEED, params.pool_address.as_ref()],
        bump,
    )]
    pub salvage_receipt: Box<Account<'info, SalvageReceipt>>,

    /// CHECK: LP-holder share vault — native-SOL system account, system-owned,
    /// 0-data. Lazy-init via system_program::create_account on first salvage.
    /// Charter invariant: this account is UNSWEEPABLE by any admin key, ever;
    /// only `claim_lp_proceeds` may debit it against a valid Merkle proof.
    #[account(
        mut,
        seeds = [LP_HOLDER_POOL_SEED, params.pool_address.as_ref()],
        bump,
    )]
    pub lp_holder_pool_vault: UncheckedAccount<'info>,

    /// CHECK: protocol treasury PDA receives the protocol share.
    #[account(mut, seeds = [PROTOCOL_TREASURY_SEED], bump)]
    pub protocol_treasury: UncheckedAccount<'info>,

    /// The salvor performing the salvage. Pays rent, signs the LP transfer,
    /// and receives the salvor share.
    #[account(mut)]
    pub salvor: Signer<'info>,

    /// CHECK: AMM-specific pool account. Validated against `params.pool_address`.
    /// CPI dispatch by `pool.owner.key()` (Raydium V4 vs honest-stub adapters).
    /// MUST be writable: the Raydium V4 withdraw CPI mutates the AmmInfo
    /// (`lp_amount` decrement + `recent_epoch` refresh) — a readonly outer
    /// account would make the CPI fail with PrivilegeEscalationAttempt.
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,

    /// CHECK: The AMM program account (`pool.owner`). Threaded into the
    /// remove-liquidity CPI's account list: the runtime requires the callee
    /// program to be among the caller's accounts, otherwise the CPI fails
    /// with `MissingAccount`. Validated executable + equal to `pool.owner`
    /// in the handler.
    pub amm_program: UncheckedAccount<'info>,

    /// CHECK: Jupiter v6 program, address-pinned. Threaded into the swap
    /// CPI's account list (same runtime rule as `amm_program`).
    #[account(address = JUPITER_V6_PROGRAM_ID)]
    pub jupiter_program: UncheckedAccount<'info>,

    // -------------------- m5 additions --------------------
    /// CHECK: Singleton vault authority PDA. Owns the vault's WSOL and
    /// memecoin ATAs and PDA-signs the Jupiter swap CPI and WSOL ATA close
    /// (the Raydium V4 withdraw is signed by `salvor`, and the distribution
    /// transfers are signed by `vault_sol_holding_account`). No data; pure
    /// signer authority.
    #[account(mut, seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,

    /// CHECK: Per-pool transient native SOL holding account. Receives the
    /// WSOL→SOL unwrap + WSOL ATA rent on `close_account`, fans out the three
    /// 40/40/20 distribution transfers, and sweeps the remaining rent back to
    /// `salvor` so this PDA drains cleanly to 0 lamports (P1.4(c)).
    #[account(
        mut,
        seeds = [VAULT_SOL_HOLDING_SEED, params.pool_address.as_ref()],
        bump,
    )]
    pub vault_sol_holding_account: UncheckedAccount<'info>,

    /// Salvor's source LP token account. Salvor signs the transfer into
    /// `vault_lp_token_account` for atomic deposit-and-burn.
    #[account(
        mut,
        token::mint = lp_mint,
        token::authority = salvor,
    )]
    pub salvor_lp_token_account: Box<Account<'info, TokenAccount>>,

    /// Vault's WSOL token account. Receives the WSOL portion of Raydium V4
    /// withdraw + the Jupiter swap output. Closed at end of handler to
    /// unwrap to native SOL.
    #[account(
        init_if_needed,
        payer = salvor,
        associated_token::mint = wsol_mint,
        associated_token::authority = vault_authority,
    )]
    pub vault_base_token_account: Box<Account<'info, TokenAccount>>,

    /// Vault's memecoin token account. Receives the memecoin portion of
    /// Raydium V4 withdraw; spent by the Jupiter swap.
    #[account(
        init_if_needed,
        payer = salvor,
        associated_token::mint = memecoin_mint,
        associated_token::authority = vault_authority,
    )]
    pub vault_memecoin_token_account: Box<Account<'info, TokenAccount>>,

    /// LP token mint. Anchor validates the vault_lp_token_account's mint
    /// against this. Salvor passes the pool's actual LP mint. MUST be
    /// writable: the Raydium V4 withdraw burns LP (mint supply decreases)
    /// inside the CPI.
    #[account(mut)]
    pub lp_mint: Box<Account<'info, Mint>>,

    /// Memecoin (non-base) mint. Salvor passes the pool's non-WSOL mint.
    pub memecoin_mint: Box<Account<'info, Mint>>,

    /// Wrapped SOL mint. Anchor's `address` constraint pins this to the
    /// fixed network constant — a salvor cannot supply a fake WSOL mint
    /// to spoof base-token detection.
    #[account(address = WSOL_MINT)]
    pub wsol_mint: Box<Account<'info, Mint>>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,

    // -------------------- P1.3 additions (OD-3 Option A) --------------------
    /// CHECK: instructions sysvar, address-constrained. Used to locate the
    /// immediately-preceding `ed25519_program` verify instruction and this
    /// top-level `salvage_pool` instruction for snapshot attestation binding.
    #[account(address = solana_sdk_ids::sysvar::instructions::id())]
    pub instruction_sysvar: UncheckedAccount<'info>,

    /// CHECK: slot hashes sysvar, address-constrained. Anchors the snapshot
    /// attestation's `issued_slot` to a real recent slot (~512-slot freshness).
    #[account(address = solana_sdk_ids::sysvar::slot_hashes::id())]
    pub slot_hashes: UncheckedAccount<'info>,
}

pub fn handler<'info>(
    ctx: Context<'info, SalvagePool<'info>>,
    params: SalvagePoolParams,
) -> Result<()> {
    let cfg = &ctx.accounts.protocol_config;
    let clock = Clock::get()?;

    // ============================================================
    // m3 pre-flight (unchanged)
    // ============================================================

    require!(!cfg.emergency_paused, GraveVaultError::ProtocolPaused);

    let cert = &ctx.accounts.eligibility_cert;
    require!(
        !cert.is_expired(clock.unix_timestamp),
        GraveVaultError::EligibilityCertExpired
    );
    require!(
        cert.criteria_bitmap == ALL_CRITERIA_MASK,
        GraveVaultError::InvalidEligibilityCert
    );
    require_keys_eq!(
        cert.amm_program_id,
        params.amm_program_id,
        GraveVaultError::InvalidEligibilityCert
    );
    require_keys_eq!(
        cert.pool_address,
        params.pool_address,
        GraveVaultError::InvalidEligibilityCert
    );
    require_keys_eq!(
        ctx.accounts.pool.key(),
        params.pool_address,
        GraveVaultError::PreflightFailed
    );
    // The AMM program account must be the pool's owner and executable: the
    // remove-liquidity CPI invokes it, and the runtime requires the callee
    // program to be among the caller's accounts (MissingAccount otherwise).
    require!(
        ctx.accounts.amm_program.executable,
        GraveVaultError::PreflightFailed
    );
    require_keys_eq!(
        *ctx.accounts.amm_program.key,
        *ctx.accounts.pool.owner,
        GraveVaultError::PreflightFailed
    );

    // ============================================================
    // m5 -> Phase 3: base-token orientation + pool mint binding
    // ============================================================

    // Orientation is DERIVED from the pool's on-chain AmmInfo mints, never
    // trusted from the submission (CPI-010): coin_mint@400 and pc_mint@432
    // of the 752-byte AmmInfo — offsets proven by the GraveScanner adapter
    // and byte-verified against mainnet fixtures. Exactly one side must be
    // the address-pinned WSOL mint; anything else reverts
    // UnsupportedBaseToken (7019) BEFORE any CPI. The submitted accounts
    // are then bound to the pool's own bytes so a mis-declared memecoin or
    // LP mint cannot desynchronise the vault's token accounts from the
    // pool the cert names (the SPL token program does NOT check
    // mint-consistency on Raydium's plain transfers). Non-V4 pools skip
    // the AmmInfo parse — `dispatch_remove_liquidity` reverts them with
    // AmmCpiUnimplemented (7017) before these values are consumed.
    let is_raydium_v4_pool = *ctx.accounts.pool.owner == RAYDIUM_V4_PROGRAM_ID;
    let (base_is_coin_side, pool_memecoin_mint, pool_lp_mint) = if is_raydium_v4_pool {
        derive_pool_orientation(&ctx.accounts.pool.to_account_info())?
    } else {
        (
            true,
            ctx.accounts.memecoin_mint.key(),
            ctx.accounts.lp_mint.key(),
        )
    };
    require_keys_eq!(
        ctx.accounts.memecoin_mint.key(),
        pool_memecoin_mint,
        GraveVaultError::PreflightFailed
    );
    require_keys_eq!(
        ctx.accounts.lp_mint.key(),
        pool_lp_mint,
        GraveVaultError::PreflightFailed
    );

    // ============================================================
    // P1.3 (OD-3 Option A / DR-014): Oracle-attested snapshot root,
    // live LP supply pin, and minimum LP burn floor (fail-fast
    // before any CPI or system_program account creation).
    // ============================================================

    let lp_mint_key = ctx.accounts.lp_mint.key();
    let attested_min_lp_burn = attestation::verify_snapshot_attestation(
        &ctx.accounts.instruction_sysvar,
        &ctx.accounts.slot_hashes,
        SnapshotAttestationRef {
            msg: &params.snapshot_msg,
            amm_program_id: &params.amm_program_id,
            pool_address: &params.pool_address,
            lp_mint: &lp_mint_key,
            lp_snapshot_merkle_root: &params.lp_snapshot_merkle_root,
            lp_total_supply_at_snapshot: params.lp_total_supply_at_snapshot,
            oracle: &cfg.snapshot_oracle,
        },
        clock.slot,
    )?;

    // Snapshot sanity: lp_total_supply_at_snapshot must match the live
    // mint supply at salvage time. Even with a fresh oracle attestation,
    // if LP supply moved between snapshot issuance and tx inclusion,
    // pro-rata claim math would drift — fail closed with 7018.
    require!(
        ctx.accounts.lp_mint.supply == params.lp_total_supply_at_snapshot,
        GraveVaultError::InvalidSnapshotData
    );

    // ============================================================
    // m5 → Phase 2.1 + P1.3: LP burn amount validation (non-zero
    // preflight + protocol/attested minimum LP burn floor).
    // ============================================================

    require!(
        params.salvor_lp_amount > 0,
        GraveVaultError::PreflightFailed
    );
    let protocol_min_lp_burn =
        min_lp_burn_required(ctx.accounts.lp_mint.supply, cfg.min_lp_burn_bps)?;
    let effective_min_lp_burn = protocol_min_lp_burn.max(attested_min_lp_burn);
    require!(
        params.salvor_lp_amount >= effective_min_lp_burn,
        GraveVaultError::InsufficientLpBurn
    );

    // ============================================================
    // m3 + m5 + P1.4(c): lazy-init lp_holder_pool_vault + validate
    // transient vault_sol_holding_account
    // ============================================================

    lazy_init_system_pda(
        &ctx.accounts.lp_holder_pool_vault,
        &ctx.accounts.salvor,
        &ctx.accounts.system_program,
        LP_HOLDER_POOL_SEED,
        params.pool_address.as_ref(),
        ctx.bumps.lp_holder_pool_vault,
    )?;
    // P1.4(c): `vault_sol_holding_account` is strictly transient within this
    // single transaction — WSOL `close_account` funds it directly and the end
    // of this handler drains it cleanly back to 0 lamports (reclaiming the
    // WSOL ATA rent back to `salvor` without stranding 890,880 + 2,039,280
    // lamports per salvage).
    require_keys_eq!(
        *ctx.accounts.vault_sol_holding_account.owner,
        system_program::ID,
        GraveVaultError::PreflightFailed
    );
    require!(
        ctx.accounts.vault_sol_holding_account.data_is_empty(),
        GraveVaultError::PreflightFailed
    );

    // ============================================================
    // m5: AMM remove_liquidity dispatch (Raydium V4 real; others stub)
    // ============================================================

    // Split remaining_accounts: first 13 are Raydium V4 internals; the
    // rest (count = params.jupiter_route_accounts_len) are Jupiter route
    // accounts. Anchor's `Context` carries remaining_accounts as `&[]`
    // bound to ctx's outer lifetime.
    let raydium_len = RAYDIUM_V4_WITHDRAW_REMAINING_ACCOUNTS_REQUIRED;
    let jupiter_len = params.jupiter_route_accounts_len as usize;
    require!(
        ctx.remaining_accounts.len() == raydium_len + jupiter_len,
        GraveVaultError::PreflightFailed
    );

    let (raydium_remaining, jupiter_remaining) = ctx.remaining_accounts.split_at(raydium_len);

    // P1.4(b): snapshot any pre-existing memecoin balance on the singleton
    // vault ATA (e.g. unswept dust from another salvaged pool sharing the
    // same memecoin mint) so Jupiter cannot spend it and this pool's receipt
    // records only its own retained dust.
    let pre_withdraw_memecoin = ctx.accounts.vault_memecoin_token_account.amount;

    // P1.5: snapshot pre-withdraw pool reserves (best-effort before CPI so
    // non-V4 / scrambled-account preflight errors stay unchanged) as the
    // pro-rata price fallback if a 100% LP burn drains a vault to zero.
    let pre_withdraw_reserves = if is_raydium_v4_pool {
        read_pool_reserves(
            &raydium_remaining[ra_idx::AMM_COIN_VAULT],
            &raydium_remaining[ra_idx::AMM_PC_VAULT],
            base_is_coin_side,
        )
        .ok()
    } else {
        None
    };

    let removal = {
        let input = RemoveLiquidityInput {
            pool: &ctx.accounts.pool.to_account_info(),
            amm_program: &ctx.accounts.amm_program.to_account_info(),
            user_lp_token_account: &ctx.accounts.salvor_lp_token_account.to_account_info(),
            user_owner: &ctx.accounts.salvor.to_account_info(),
            vault_base_token_account: &ctx.accounts.vault_base_token_account.to_account_info(),
            vault_memecoin_token_account: &ctx
                .accounts
                .vault_memecoin_token_account
                .to_account_info(),
            lp_mint: &ctx.accounts.lp_mint.to_account_info(),
            token_program: &ctx.accounts.token_program.to_account_info(),
            lp_amount: params.salvor_lp_amount,
            base_is_coin_side,
            vault_authority_bump: ctx.bumps.vault_authority,
            remaining_accounts: raydium_remaining,
        };
        dispatch_remove_liquidity(input)?
    };

    // P1.4(a) (HIGH-01): fold any pre-existing unsynced native SOL lamports
    // on the singleton WSOL ATA into `vault_base_token_account.amount` AFTER
    // Raydium V4 withdraw (keeping `removal.base_received` pure) and BEFORE
    // `jupiter_swap` / `total_recovered_wsol`. This prevents a `sync_native`
    // call inside a Jupiter route from materializing pre-seeded SOL as fake
    // swap output AND ensures stray native SOL distributes 40/40/20 instead
    // of leaking 100% to `salvor` via `holding_reclaim`.
    sync_native_wsol(
        &ctx.accounts.token_program,
        &ctx.accounts.vault_base_token_account,
    )?;

    // ============================================================
    // m5 + P1.5: Pool-implied WSOL valuation & dust threshold gate
    // ============================================================

    // Read post-withdraw pool reserves and derive the pool-implied WSOL value
    // (lamports) of `removal.memecoin_received`. When a 100% LP withdrawal
    // empties a pool vault to 0, `compute_implied_wsol_out` falls back cleanly
    // to `pre_withdraw_reserves` instead of reverting with `MathOverflow`.
    let post_withdraw_reserves = read_pool_reserves(
        &raydium_remaining[ra_idx::AMM_COIN_VAULT],
        &raydium_remaining[ra_idx::AMM_PC_VAULT],
        base_is_coin_side,
    )?;
    let implied_wsol_out = compute_implied_wsol_out(
        removal.memecoin_received,
        post_withdraw_reserves,
        pre_withdraw_reserves,
    )?;

    // ============================================================
    // m5 + P1.4(a)/(b): Jupiter v6 swap (memecoin → WSOL)
    // ============================================================

    let swap_output: u64 = if should_run_jupiter_swap(
        removal.memecoin_received,
        implied_wsol_out,
        cfg.jupiter_dust_threshold_lamports,
    ) {
        // Phase 3 (N1) + P1.4(b): structural route-account vetting.
        let forbidden_keys = [
            ctx.accounts.pool_registry.key(),
            ctx.accounts.salvage_receipt.key(),
            ctx.accounts.lp_holder_pool_vault.key(),
            ctx.accounts.protocol_treasury.key(),
            ctx.accounts.vault_sol_holding_account.key(),
            ctx.accounts.protocol_config.key(),
            ctx.accounts.eligibility_cert.key(),
            ctx.accounts.salvor.key(),
            ctx.accounts.salvor_lp_token_account.key(),
        ];
        vet_jupiter_route_accounts(
            jupiter_remaining,
            &forbidden_keys,
            &ctx.accounts.vault_authority.key(),
            &ctx.accounts.vault_base_token_account.key(),
            &ctx.accounts.vault_memecoin_token_account.key(),
        )?;

        // ----------------------------------------------------------
        // Phase 3 (SLIP-001/B6 + VAULT-03): protocol slippage ceiling.
        //
        // The floor a salvor submits must not be more permissive than the
        // protocol allows RELATIVE to the constant-product zero-fee swap
        // output (`cp_reference_wsol_out = memecoin_received * wsol_reserve
        // / (memecoin_reserve + memecoin_received)`). Using constant-product
        // rather than linear spot price accounts for intrinsic AMM price
        // impact on larger LP withdrawals so single-venue derelict pools
        // remain salvageable without loosening `max_slippage_bps`.
        // cap = min(config.max_slippage_bps, HARD_MAX_SLIPPAGE_BPS),
        // tightened by the per-tx override when provided. A floor below
        // `cp_reference_wsol_out * (1 - cap/10_000)` reverts BEFORE the
        // swap CPI — a losing route can never even execute.
        // ----------------------------------------------------------
        let effective_cap_bps =
            effective_slippage_cap_bps(cfg.max_slippage_bps, params.max_slippage_bps_override);
        let cp_reference_wsol_out = compute_constant_product_wsol_out(
            removal.memecoin_received,
            post_withdraw_reserves,
            pre_withdraw_reserves,
        )?;
        let min_floor = cp_reference_wsol_out
            .checked_mul((BPS_DENOMINATOR as u128).saturating_sub(effective_cap_bps as u128))
            .ok_or(error!(GraveVaultError::MathOverflow))?
            .checked_div(BPS_DENOMINATOR as u128)
            .ok_or(error!(GraveVaultError::MathOverflow))?;
        require!(
            (params.min_quote_output_lamports as u128) >= min_floor,
            GraveVaultError::SlippageExceeded
        );

        let pre_vault_authority_lamports = ctx.accounts.vault_authority.lamports();
        let swap_result = {
            let input = JupiterSwapInput {
                jupiter_program: &ctx.accounts.jupiter_program.to_account_info(),
                vault_authority: &ctx.accounts.vault_authority.to_account_info(),
                destination_token_account: &ctx.accounts.vault_base_token_account.to_account_info(),
                route_accounts: jupiter_remaining,
                route_data: params.jupiter_route_data.clone(),
                vault_authority_bump: ctx.bumps.vault_authority,
            };
            jupiter_swap(input)?
        };

        // P1.4(a): enforce the slippage floor strictly against `jupiter_swap`'s
        // pre/post balance delta (`swap_result.output_amount`), never against
        // total ATA balance minus `removal.base_received` — pre-funded WSOL in
        // the singleton WSOL ATA can no longer satisfy `min_quote_output_lamports`.
        require!(
            swap_result.output_amount >= params.min_quote_output_lamports,
            GraveVaultError::SlippageExceeded
        );

        // P1.4(b): post-swap custody invariants on `vault_authority` and both
        // singleton vault ATAs (prevents SOL drain/reassignment of signer PDA,
        // re-init under a fake mint, planted delegates/close_authorities, or
        // spending another pool's unswept dust in the same memecoin mint).
        require!(
            ctx.accounts.vault_authority.lamports() >= pre_vault_authority_lamports,
            GraveVaultError::PreflightFailed
        );
        require_keys_eq!(
            *ctx.accounts.vault_authority.owner,
            system_program::ID,
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts.vault_authority.data_is_empty(),
            GraveVaultError::PreflightFailed
        );
        ctx.accounts.vault_base_token_account.reload()?;
        require_keys_eq!(
            ctx.accounts.vault_base_token_account.mint,
            WSOL_MINT,
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts.vault_base_token_account.is_native.is_some(),
            GraveVaultError::PreflightFailed
        );
        require_keys_eq!(
            ctx.accounts.vault_base_token_account.owner,
            ctx.accounts.vault_authority.key(),
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts.vault_base_token_account.delegate.is_none(),
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts
                .vault_base_token_account
                .close_authority
                .is_none(),
            GraveVaultError::PreflightFailed
        );
        ctx.accounts.vault_memecoin_token_account.reload()?;
        require_keys_eq!(
            ctx.accounts.vault_memecoin_token_account.mint,
            ctx.accounts.memecoin_mint.key(),
            GraveVaultError::PreflightFailed
        );
        require_keys_eq!(
            ctx.accounts.vault_memecoin_token_account.owner,
            ctx.accounts.vault_authority.key(),
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts.vault_memecoin_token_account.delegate.is_none(),
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts
                .vault_memecoin_token_account
                .close_authority
                .is_none(),
            GraveVaultError::PreflightFailed
        );
        require!(
            ctx.accounts.vault_memecoin_token_account.amount >= pre_withdraw_memecoin,
            GraveVaultError::PreflightFailed
        );

        // Fold any unsynced native SOL deposited into `vault_base_token_account`
        // during the swap CPI into `amount` so it distributes 40/40/20 rather
        // than leaking to `salvor` via `holding_reclaim`.
        sync_native_wsol(
            &ctx.accounts.token_program,
            &ctx.accounts.vault_base_token_account,
        )?;

        swap_result.output_amount
    } else {
        // Dust below threshold (D6 + P1.5) — emit log so the indexer can flag
        // it without reverting. Retained memecoin stays in the vault token
        // account, is recorded on `SalvageReceipt.dust_memecoin_lamports` (net
        // of any pre-existing same-mint dust), and is recovered permissionlessly
        // via `sweep_dust` (Phase 4).
        msg!(
            "salvage_pool: memecoin {} (implied {} lamports) below dust threshold {}; skipping Jupiter swap (recoverable via sweep_dust)",
            removal.memecoin_received,
            implied_wsol_out,
            cfg.jupiter_dust_threshold_lamports
        );
        0
    };

    // ============================================================
    // m5: unwrap WSOL → native SOL into vault_sol_holding_account
    // ============================================================

    // Refresh vault_base balance to get final WSOL holding (Raydium leg
    // + Jupiter leg, if any, plus any unsolicited pre-existing WSOL or
    // unsynced native SOL folded via `sync_native_wsol` so stray value
    // distributes via 40/40/20 rather than leaking via rent reclaim).
    let expected_min_wsol = removal
        .base_received
        .checked_add(swap_output)
        .ok_or(error!(GraveVaultError::MathOverflow))?;
    ctx.accounts.vault_base_token_account.reload()?;
    let total_recovered_wsol = ctx.accounts.vault_base_token_account.amount;
    require!(
        total_recovered_wsol >= expected_min_wsol,
        GraveVaultError::MathOverflow
    );
    require!(
        total_recovered_wsol > 0,
        GraveVaultError::AmmRedemptionFailed
    );

    {
        let bump = [ctx.bumps.vault_authority];
        let seeds: &[&[u8]] = &[VAULT_AUTHORITY_SEED, &bump];
        let signer_seeds: &[&[&[u8]]] = &[seeds];
        let close_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            CloseAccount {
                account: ctx.accounts.vault_base_token_account.to_account_info(),
                destination: ctx.accounts.vault_sol_holding_account.to_account_info(),
                authority: ctx.accounts.vault_authority.to_account_info(),
            },
            signer_seeds,
        );
        token::close_account(close_ctx)?;
    }

    // ============================================================
    // m5 + P1.4(c): 40/40/20 distribution + holding rent reclaim
    // ============================================================

    // Validate share split sums to BPS_DENOMINATOR (defense in depth —
    // update_protocol_config should already enforce this, but cheap to
    // re-check here so a corrupted ProtocolConfig doesn't leak value).
    let share_sum = cfg
        .lp_holder_share_bps
        .checked_add(cfg.salvor_share_bps)
        .and_then(|s| s.checked_add(cfg.protocol_share_bps))
        .ok_or(error!(GraveVaultError::MathOverflow))?;
    require!(
        share_sum as u64 == BPS_DENOMINATOR,
        GraveVaultError::InvalidShareSplit
    );
    require!(
        cfg.protocol_share_bps <= PROTOCOL_SHARE_BPS_CEILING,
        GraveVaultError::ProtocolShareExceedsCeiling
    );

    let total = total_recovered_wsol;
    let (salvor_share, lp_holder_share, protocol_share) =
        split_proceeds(total, cfg.salvor_share_bps, cfg.lp_holder_share_bps)?;

    // Three canonical settlement transfers out of `vault_sol_holding_account`
    // (exact 40/40/20 proceeds matching `SalvageReceipt`), followed by
    // reclaiming the remaining holding lamports (the closed WSOL ATA rent +
    // any stray lamports) back to `salvor` so `vault_sol_holding_account`
    // drains cleanly to 0 lamports (P1.4(c)).
    transfer_from_vault_sol_holding(
        &ctx.accounts.vault_sol_holding_account,
        &ctx.accounts.salvor.to_account_info(),
        &ctx.accounts.system_program,
        salvor_share,
        ctx.bumps.vault_sol_holding_account,
        params.pool_address.as_ref(),
    )?;
    transfer_from_vault_sol_holding(
        &ctx.accounts.vault_sol_holding_account,
        &ctx.accounts.lp_holder_pool_vault.to_account_info(),
        &ctx.accounts.system_program,
        lp_holder_share,
        ctx.bumps.vault_sol_holding_account,
        params.pool_address.as_ref(),
    )?;
    transfer_from_vault_sol_holding(
        &ctx.accounts.vault_sol_holding_account,
        &ctx.accounts.protocol_treasury.to_account_info(),
        &ctx.accounts.system_program,
        protocol_share,
        ctx.bumps.vault_sol_holding_account,
        params.pool_address.as_ref(),
    )?;
    let holding_reclaim = ctx.accounts.vault_sol_holding_account.lamports();
    transfer_from_vault_sol_holding(
        &ctx.accounts.vault_sol_holding_account,
        &ctx.accounts.salvor.to_account_info(),
        &ctx.accounts.system_program,
        holding_reclaim,
        ctx.bumps.vault_sol_holding_account,
        params.pool_address.as_ref(),
    )?;
    require!(
        ctx.accounts.vault_sol_holding_account.lamports() == 0,
        GraveVaultError::MathOverflow
    );

    // ============================================================
    // m5: populate PoolRegistry + SalvageReceipt + emit events
    // ============================================================

    let registry = &mut ctx.accounts.pool_registry;
    registry.amm_program_id = params.amm_program_id;
    registry.pool_address = params.pool_address;
    registry.salvor = ctx.accounts.salvor.key();
    registry.lp_snapshot_merkle_root = params.lp_snapshot_merkle_root;
    registry.lp_total_supply_at_snapshot = params.lp_total_supply_at_snapshot;
    registry.lp_holder_pool_total_lamports = lp_holder_share;
    registry.lp_holder_pool_claimed_lamports = 0;
    registry.salvaged_at_slot = clock.slot;
    registry.salvaged_at_ts = clock.unix_timestamp;
    registry.bump = ctx.bumps.pool_registry;
    registry._reserved = [0u8; 64];

    let receipt = &mut ctx.accounts.salvage_receipt;
    receipt.pool_address = params.pool_address;
    receipt.salvor = ctx.accounts.salvor.key();
    receipt.lp_holder_amount_lamports = lp_holder_share;
    receipt.salvor_amount_lamports = salvor_share;
    receipt.protocol_amount_lamports = protocol_share;
    receipt.total_proceeds_lamports = total;
    receipt.issued_at_slot = clock.slot;
    receipt.issued_at_ts = clock.unix_timestamp;
    // Phase 4 (D6) + P1.4(b): the receipt identifies the memecoin side and
    // records how much memecoin THIS salvage retained (net of any pre-existing
    // unswept dust from another pool sharing the same mint). The retained
    // amount is outside the 40/40/20 settlement; `sweep_dust` recovers it to
    // the treasury ATA and stamps `dust_swept_at_ts` (0 = not yet swept).
    ctx.accounts.vault_memecoin_token_account.reload()?;
    receipt.memecoin_mint = ctx.accounts.memecoin_mint.key();
    receipt.dust_memecoin_lamports = ctx
        .accounts
        .vault_memecoin_token_account
        .amount
        .saturating_sub(pre_withdraw_memecoin);
    receipt.dust_swept_at_ts = 0;
    receipt.bump = ctx.bumps.salvage_receipt;
    receipt._reserved = [0u8; 32];

    emit!(PoolSalvaged {
        amm_program_id: params.amm_program_id,
        pool_address: params.pool_address,
        salvor: ctx.accounts.salvor.key(),
        lp_holder_amount: lp_holder_share,
        salvor_amount: salvor_share,
        protocol_amount: protocol_share,
    });
    emit!(SalvageCompleted {
        pool_address: params.pool_address,
        salvor: ctx.accounts.salvor.key(),
        total_proceeds_lamports: total,
    });

    Ok(())
}

// =====================================================================
// Helpers
// =====================================================================

/// SPL Token / Token-2022 base `TokenAccount` packed size (bytes).
const SPL_TOKEN_ACCOUNT_BASE_LEN: usize = 165;
/// SPL Token / Token-2022 `Multisig` packed size (bytes). Token-2022 forbids
/// extended `Account`s from having this exact length (`Multisig::LEN`), so
/// excluding it prevents a 1/256 false positive at byte offset 165.
const TOKEN_2022_MULTISIG_LEN: usize = 355;
/// Token-2022 `AccountType::Account` discriminant at byte offset 165 when
/// TLV extensions follow the 165-byte base layout.
const TOKEN_2022_ACCOUNT_TYPE_ACCOUNT: u8 = 2;

/// Permissionless SPL Token `sync_native` CPI on the vault's WSOL ATA so any
/// unsynced native SOL lamports fold into `TokenAccount.amount`.
fn sync_native_wsol<'info>(
    token_program: &Program<'info, Token>,
    wsol_account: &Account<'info, TokenAccount>,
) -> Result<()> {
    token::sync_native(CpiContext::new(
        token_program.key(),
        SyncNative {
            account: wsol_account.to_account_info(),
        },
    ))
}

/// Read a token account's `amount` field by deserialising the raw account
/// data (same approach as the CPI adapters — avoids an `Account<..>`
/// wrapper on accounts that arrive via `remaining_accounts`).
fn read_token_amount(info: &AccountInfo) -> Result<u64> {
    let data = info.try_borrow_data()?;
    let acct = TokenAccount::try_deserialize(&mut &data[..])
        .map_err(|_| error!(GraveVaultError::PreflightFailed))?;
    Ok(acct.amount)
}

/// Read `(wsol_reserve, memecoin_reserve)` from a Raydium V4 pool's coin and
/// pc vault accounts according to the derived base orientation.
fn read_pool_reserves(
    coin_vault: &AccountInfo,
    pc_vault: &AccountInfo,
    base_is_coin_side: bool,
) -> Result<(u64, u64)> {
    let coin_amount = read_token_amount(coin_vault)?;
    let pc_amount = read_token_amount(pc_vault)?;
    Ok(if base_is_coin_side {
        (coin_amount, pc_amount)
    } else {
        (pc_amount, coin_amount)
    })
}

/// Compute the pool-implied WSOL value (in lamports) of `memecoin_received`
/// using post-withdraw reserves when both sides are non-zero, falling back
/// cleanly to pre-withdraw reserves when a 100% LP burn drains a pool vault
/// to zero (P1.5 — prevents `MathOverflow` on 100% withdrawals and guards
/// against asymmetric zero-WSOL rounding).
///
/// Returns `Ok(0)` when `memecoin_received == 0` or when no non-zero
/// memecoin reserve is available.
pub(crate) fn compute_implied_wsol_out(
    memecoin_received: u64,
    post_reserves: (u64, u64),
    pre_reserves: Option<(u64, u64)>,
) -> Result<u128> {
    if memecoin_received == 0 {
        return Ok(0);
    }
    let (wsol_reserve, memecoin_reserve) = if post_reserves.0 > 0 && post_reserves.1 > 0 {
        post_reserves
    } else if let Some((pre_wsol, pre_mem)) = pre_reserves {
        if pre_mem > 0 {
            (pre_wsol, pre_mem)
        } else {
            return Ok(0);
        }
    } else {
        return Ok(0);
    };
    (memecoin_received as u128)
        .checked_mul(wsol_reserve as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))?
        .checked_div(memecoin_reserve as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))
}

/// Compute the constant-product zero-fee WSOL swap output (in lamports) for
/// selling `memecoin_received` into the pool's reserves (VAULT-03 / SLIP-001):
/// `floor(memecoin_received * wsol_reserve / (memecoin_reserve + memecoin_received))`.
///
/// Uses post-withdraw reserves when both sides are non-zero, falling back to
/// pre-withdraw reserves when a 100% LP burn drains a pool vault to zero.
/// Always `<= compute_implied_wsol_out(...)` and cannot overflow `u128` or
/// divide by zero across all `u64` inputs.
pub(crate) fn compute_constant_product_wsol_out(
    memecoin_received: u64,
    post_reserves: (u64, u64),
    pre_reserves: Option<(u64, u64)>,
) -> Result<u128> {
    if memecoin_received == 0 {
        return Ok(0);
    }
    let (wsol_reserve, memecoin_reserve) = if post_reserves.0 > 0 && post_reserves.1 > 0 {
        post_reserves
    } else if let Some((pre_wsol, pre_mem)) = pre_reserves {
        if pre_mem > 0 {
            (pre_wsol, pre_mem)
        } else {
            return Ok(0);
        }
    } else {
        return Ok(0);
    };
    let denom = (memecoin_reserve as u128)
        .checked_add(memecoin_received as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))?;
    (memecoin_received as u128)
        .checked_mul(wsol_reserve as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))?
        .checked_div(denom)
        .ok_or(error!(GraveVaultError::MathOverflow))
}

/// Decide whether to execute the Jupiter conversion leg (P1.5):
///   - `memecoin_received == 0` -> never swap,
///   - `dust_threshold_lamports == u64::MAX` -> explicit skip-conversion sentinel,
///   - otherwise run swap iff `implied_wsol_out >= dust_threshold_lamports`.
pub(crate) fn should_run_jupiter_swap(
    memecoin_received: u64,
    implied_wsol_out: u128,
    dust_threshold_lamports: u64,
) -> bool {
    if memecoin_received == 0 || dust_threshold_lamports == u64::MAX {
        return false;
    }
    implied_wsol_out >= dust_threshold_lamports as u128
}

/// Structural vetting of opaque Jupiter route accounts (Phase 3 N1 + P1.4(b)):
///   1. No route account may match any of the 9 explicit vault/settlement keys.
///   2. No route account may be owned by `crate::ID` (foreign pools' state).
///   3. No SPL Token or Token-2022 token account controlled by `vault_authority`
///      (`owner`, `delegate`, or `close_authority`) may appear EXCEPT this
///      salvage's `vault_base_key` and `vault_memecoin_key` (closes cross-pool
///      ATA dust theft via `vault_authority` CPI signer privilege). Operational
///      requirement: multi-hop Jupiter v6 swaps must use `shared_accounts_route`
///      (`useSharedAccounts=true`) so intermediate token accounts are owned by
///      Jupiter's authority rather than `vault_authority`.
///   4. `vault_base_key` MUST be present so the route can credit the vault's
///      WSOL destination.
pub(crate) fn vet_jupiter_route_accounts(
    jupiter_remaining: &[AccountInfo],
    forbidden_keys: &[Pubkey],
    vault_authority_key: &Pubkey,
    vault_base_key: &Pubkey,
    vault_memecoin_key: &Pubkey,
) -> Result<()> {
    let mut has_vault_base = false;
    for route_acct in jupiter_remaining {
        let key = *route_acct.key;
        for forbidden_key in forbidden_keys {
            require_keys_neq!(key, *forbidden_key, GraveVaultError::PreflightFailed);
        }
        require_keys_neq!(
            *route_acct.owner,
            crate::ID,
            GraveVaultError::PreflightFailed
        );

        if key == *vault_base_key {
            has_vault_base = true;
            continue;
        }
        if key == *vault_memecoin_key {
            continue;
        }

        let is_spl_token = *route_acct.owner == anchor_spl::token::ID;
        let is_token_2022 = *route_acct.owner == TOKEN_2022_PROGRAM_ID;
        if is_spl_token || is_token_2022 {
            let data = route_acct.try_borrow_data()?;
            let is_token_account = if is_spl_token {
                data.len() == SPL_TOKEN_ACCOUNT_BASE_LEN
            } else {
                data.len() == SPL_TOKEN_ACCOUNT_BASE_LEN
                    || (data.len() > SPL_TOKEN_ACCOUNT_BASE_LEN
                        && data.len() != TOKEN_2022_MULTISIG_LEN
                        && data[SPL_TOKEN_ACCOUNT_BASE_LEN] == TOKEN_2022_ACCOUNT_TYPE_ACCOUNT)
            };
            if is_token_account {
                let acct = TokenAccount::try_deserialize(&mut &data[..SPL_TOKEN_ACCOUNT_BASE_LEN])
                    .map_err(|_| error!(GraveVaultError::PreflightFailed))?;
                require_keys_neq!(
                    acct.owner,
                    *vault_authority_key,
                    GraveVaultError::PreflightFailed
                );
                require!(
                    acct.delegate != COption::Some(*vault_authority_key),
                    GraveVaultError::PreflightFailed
                );
                require!(
                    acct.close_authority != COption::Some(*vault_authority_key),
                    GraveVaultError::PreflightFailed
                );
            }
        }
    }
    require!(has_vault_base, GraveVaultError::PreflightFailed);
    Ok(())
}

/// Derive the pool's base orientation and mints from the pool's OWN bytes
/// (CPI-010): the 752-byte Raydium V4 AmmInfo carries coin_mint@400,
/// pc_mint@432 and lp_mint@464. Exactly one side must be WSOL — pools
/// without a WSOL side (USDC/USDT-style, a v1.1 deliverable) revert
/// `UnsupportedBaseToken` (7019) here, BEFORE any CPI, instead of failing
/// inside the Raydium withdraw as `AmmRedemptionFailed`.
///
/// Returns `(base_is_coin_side, memecoin_mint, lp_mint)` so the caller can
/// bind the submitted accounts to the pool's own bytes. Only valid for
/// Raydium V4 pools — the caller gates on `pool.owner` and lets
/// `dispatch_remove_liquidity` reject other AMMs with
/// `AmmCpiUnimplemented`.
fn derive_pool_orientation(pool: &AccountInfo) -> Result<(bool, Pubkey, Pubkey)> {
    let data = pool.try_borrow_data()?;
    require!(
        data.len() == RAYDIUM_V4_AMM_INFO_SIZE,
        GraveVaultError::PreflightFailed
    );
    let read_mint = |off: usize| {
        Pubkey::new_from_array(
            data[off..off + 32]
                .try_into()
                .expect("32-byte slice at a proven offset"),
        )
    };
    let coin_mint = read_mint(RAYDIUM_V4_OFF_COIN_MINT);
    let pc_mint = read_mint(RAYDIUM_V4_OFF_PC_MINT);
    let lp_mint = read_mint(RAYDIUM_V4_OFF_LP_MINT);
    let base_is_coin_side = if coin_mint == WSOL_MINT && pc_mint != WSOL_MINT {
        true
    } else if pc_mint == WSOL_MINT && coin_mint != WSOL_MINT {
        false
    } else {
        return Err(error!(GraveVaultError::UnsupportedBaseToken));
    };
    let memecoin_mint = if base_is_coin_side {
        pc_mint
    } else {
        coin_mint
    };
    Ok((base_is_coin_side, memecoin_mint, lp_mint))
}

/// Minimum LP tokens a salvor must burn for a pool of live supply `lp_supply`
/// under governance-configured `min_lp_burn_bps` (`MIN_LP_BURN_BPS_FLOOR..=
/// 10_000`, P1.3 / OD-3 Option A / DR-014).
///
/// Uses ceiling division `ceil(lp_supply * min_lp_burn_bps / 10_000)` clamped
/// to `>= 1` so rounding can never drop the floor to zero or allow burning
/// strictly less than `min_lp_burn_bps` of supply.
pub(crate) fn min_lp_burn_required(lp_supply: u64, min_lp_burn_bps: u16) -> Result<u64> {
    require!(lp_supply > 0, GraveVaultError::InvalidSnapshotData);
    require!(
        min_lp_burn_bps >= MIN_LP_BURN_BPS_FLOOR && min_lp_burn_bps <= BPS_DENOMINATOR as u16,
        GraveVaultError::InvariantViolation
    );
    let required = (lp_supply as u128)
        .checked_mul(min_lp_burn_bps as u128)
        .ok_or(GraveVaultError::MathOverflow)?
        .checked_add((BPS_DENOMINATOR - 1) as u128)
        .ok_or(GraveVaultError::MathOverflow)?
        / (BPS_DENOMINATOR as u128);
    u64::try_from(required.max(1)).map_err(|_| GraveVaultError::MathOverflow.into())
}

/// Effective on-chain slippage cap in bps (SLIP-001): the protocol config
/// value clamped by the Charter hard ceiling, further tightened by the
/// per-tx override when provided. `0` is a legitimate result — it means
/// the submitted floor must cover the full pool-implied conversion.
fn effective_slippage_cap_bps(config_bps: u16, override_bps: Option<u16>) -> u16 {
    let cap = config_bps.min(HARD_MAX_SLIPPAGE_BPS);
    match override_bps {
        Some(o) => cap.min(o),
        None => cap,
    }
}

/// D7 settlement split (normative). Returns
/// `(salvor_share, lp_holder_share, protocol_share)` where the first two
/// are `floor(total × bps / 10_000)` and the protocol share is the
/// REMAINDER — so the three transfers exactly exhaust `total` with no
/// rounding loss dropped from accounting, and rounding losses accrue to
/// the protocol share by construction.
///
/// Validated by the fork harness end-to-end (Phase 4,
/// `settlement_economics_fork.rs`) and by the unit tests below for the
/// rounding edges the real fixtures cannot reach.
pub(crate) fn split_proceeds(
    total: u64,
    salvor_share_bps: u16,
    lp_holder_share_bps: u16,
) -> Result<(u64, u64, u64)> {
    let salvor = (total as u128)
        .checked_mul(salvor_share_bps as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))? as u64;
    let lp = (total as u128)
        .checked_mul(lp_holder_share_bps as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(error!(GraveVaultError::MathOverflow))? as u64;
    let protocol = total
        .checked_sub(salvor)
        .and_then(|x| x.checked_sub(lp))
        .ok_or(error!(GraveVaultError::MathOverflow))?;
    Ok((salvor, lp, protocol))
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- effective_slippage_cap_bps (SLIP-001 wiring)

    #[test]
    fn cap_uses_config_value_within_hard_ceiling() {
        assert_eq!(effective_slippage_cap_bps(300, None), 300);
        assert_eq!(effective_slippage_cap_bps(50, None), 50);
    }

    #[test]
    fn cap_clamps_config_to_hard_ceiling() {
        // A config above the Charter hard ceiling (1_000 bps) is clamped.
        assert_eq!(effective_slippage_cap_bps(5_000, None), 1_000);
        assert_eq!(effective_slippage_cap_bps(u16::MAX, None), 1_000);
    }

    #[test]
    fn override_only_tightens() {
        assert_eq!(effective_slippage_cap_bps(300, Some(100)), 100);
        // A looser override cannot widen the cap.
        assert_eq!(effective_slippage_cap_bps(300, Some(900)), 300);
        // The hard ceiling still binds a loosened config + loose override.
        assert_eq!(effective_slippage_cap_bps(5_000, Some(2_000)), 1_000);
        // Zero override = strictest possible cap.
        assert_eq!(effective_slippage_cap_bps(300, Some(0)), 0);
    }

    // ---- split_proceeds (D7 settlement invariant)

    /// The protocol share is the remainder and always covers the floored
    /// protocol-bps amount: rounding losses accrue to it, never away.
    fn assert_d7(total: u64, salvor_bps: u16, lp_bps: u16) {
        let (s, l, p) = split_proceeds(total, salvor_bps, lp_bps).unwrap();
        assert_eq!(s, (total as u128 * salvor_bps as u128 / 10_000) as u64);
        assert_eq!(l, (total as u128 * lp_bps as u128 / 10_000) as u64);
        // Conservation: the three shares EXACTLY exhaust the total.
        assert_eq!(s + l + p, total, "D7 violated at total={total}");
        // The remainder never under-pays the floored protocol bps.
        let p_floor =
            (total as u128 * (10_000 - salvor_bps as u128 - lp_bps as u128) / 10_000) as u64;
        assert!(p >= p_floor, "protocol share below floor at total={total}");
    }

    #[test]
    fn split_defaults_40_40_20() {
        assert_d7(1_000_000_000, 4_000, 4_000);
        // Odd totals: floors bite, remainder lands on protocol.
        assert_d7(1, 4_000, 4_000);
        assert_d7(9_999, 4_000, 4_000);
        assert_d7(123_457, 4_000, 4_000);
    }

    #[test]
    fn split_sub_lamport_totals_round_entirely_to_protocol() {
        // total = 1: both 40% floors are 0, protocol absorbs the whole unit.
        let (s, l, p) = split_proceeds(1, 4_000, 4_000).unwrap();
        assert_eq!((s, l, p), (0, 0, 1));
        // total = 9999: 40% floors are 3999 each, protocol gets 2001
        // (its bps floor 1999 + the two lamports lost to rounding).
        let (s, l, p) = split_proceeds(9_999, 4_000, 4_000).unwrap();
        assert_eq!((s, l, p), (3_999, 3_999, 2_001));
    }

    #[test]
    fn split_asymmetric_shares_remainder_by_construction() {
        // The harness's custom-config shape: lp=4001, salvor=4000,
        // protocol=1999 (sum 10_000, protocol within the 20% ceiling).
        assert_d7(1_000_001, 4_000, 4_001);
        // Rounding edge: total = 10_001 → salvor floor 4000
        // (10001*4000/10000 = 4000.4), lp floor 4001
        // (10001*4001/10000 = 4001.4); both floors pay their full bps here
        // and protocol takes exactly its 1999-bps floor.
        let (s, l, p) = split_proceeds(10_001, 4_000, 4_001).unwrap();
        assert_eq!((s, l, p), (4_000, 4_001, 2_000));
    }

    #[test]
    fn split_extreme_shares_stay_exact() {
        // 100% / 0% / 0%-shaped configs must still conserve exactly.
        assert_d7(u64::MAX, 10_000, 0);
        assert_d7(u64::MAX, 0, 10_000);
        assert_d7(u64::MAX, 0, 0);
        // u64::MAX with the default split: u128 intermediates cannot
        // overflow (u64::MAX * 10_000 << u128::MAX) and the floors fit
        // back into u64 by construction.
        assert_d7(u64::MAX, 4_000, 4_000);
    }

    // ---- derive_pool_orientation (CPI-010)

    /// Build a synthetic 752-byte AmmInfo with the given mints at the
    /// proven offsets.
    fn amm_info_bytes(coin_mint: &Pubkey, pc_mint: &Pubkey, lp_mint: &Pubkey) -> Vec<u8> {
        let mut buf = vec![0u8; RAYDIUM_V4_AMM_INFO_SIZE];
        buf[RAYDIUM_V4_OFF_COIN_MINT..RAYDIUM_V4_OFF_COIN_MINT + 32]
            .copy_from_slice(coin_mint.as_ref());
        buf[RAYDIUM_V4_OFF_PC_MINT..RAYDIUM_V4_OFF_PC_MINT + 32].copy_from_slice(pc_mint.as_ref());
        buf[RAYDIUM_V4_OFF_LP_MINT..RAYDIUM_V4_OFF_LP_MINT + 32].copy_from_slice(lp_mint.as_ref());
        buf
    }

    fn to_account(bytes: Vec<u8>) -> AccountInfo<'static> {
        // Leak the backing storage: unit-test-only helper with 'static
        // lifetime plumbing.
        let bytes = Box::leak(bytes.into_boxed_slice());
        let key = Box::leak(Box::new(Pubkey::new_unique()));
        let owner = Box::leak(Box::new(RAYDIUM_V4_PROGRAM_ID));
        // AccountInfo::new (7 args) — rent_epoch dropped in agave 3.x.
        AccountInfo::new(
            key,
            false,
            false,
            Box::leak(Box::new(0u64)),
            bytes,
            owner,
            false,
        )
    }

    #[test]
    fn orientation_coin_wsol_derives_true() {
        let memecoin = Pubkey::new_unique();
        let lp = Pubkey::new_unique();
        let info = to_account(amm_info_bytes(&WSOL_MINT, &memecoin, &lp));
        let (base_is_coin, parsed_memecoin, parsed_lp) = derive_pool_orientation(&info).unwrap();
        assert!(base_is_coin);
        assert_eq!(parsed_memecoin, memecoin);
        assert_eq!(parsed_lp, lp);
    }

    #[test]
    fn orientation_pc_wsol_derives_false() {
        let memecoin = Pubkey::new_unique();
        let lp = Pubkey::new_unique();
        let info = to_account(amm_info_bytes(&memecoin, &WSOL_MINT, &lp));
        let (base_is_coin, parsed_memecoin, parsed_lp) = derive_pool_orientation(&info).unwrap();
        assert!(!base_is_coin);
        assert_eq!(parsed_memecoin, memecoin);
        assert_eq!(parsed_lp, lp);
    }

    #[test]
    fn orientation_without_wsol_side_fails_closed() {
        let a = Pubkey::new_unique();
        let b = Pubkey::new_unique();
        let lp = Pubkey::new_unique();
        let info = to_account(amm_info_bytes(&a, &b, &lp));
        let err = derive_pool_orientation(&info).unwrap_err();
        assert_eq!(err, GraveVaultError::UnsupportedBaseToken.into());
    }

    #[test]
    fn orientation_with_wsol_on_both_sides_fails_closed() {
        let lp = Pubkey::new_unique();
        let info = to_account(amm_info_bytes(&WSOL_MINT, &WSOL_MINT, &lp));
        let err = derive_pool_orientation(&info).unwrap_err();
        assert_eq!(err, GraveVaultError::UnsupportedBaseToken.into());
    }

    #[test]
    fn orientation_rejects_wrong_pool_size() {
        let info = to_account(vec![0u8; 100]);
        let err = derive_pool_orientation(&info).unwrap_err();
        assert_eq!(err, GraveVaultError::PreflightFailed.into());
    }

    // ---- P1.5: pool-implied WSOL dust valuation + 100%-withdraw fallback

    #[test]
    fn implied_wsol_normal_partial_withdraw() {
        // 100 SOL / 1_000_000_000 memecoin -> 1_000_000 memecoin = 0.1 SOL (100_000_000 lamports).
        let implied = compute_implied_wsol_out(
            1_000_000,
            (100_000_000_000, 1_000_000_000),
            Some((100_100_000_000, 1_001_000_000)),
        )
        .unwrap();
        assert_eq!(implied, 100_000_000);
        assert!(should_run_jupiter_swap(
            1_000_000,
            implied,
            DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS
        ));
    }

    #[test]
    fn dust_threshold_rejects_raw_unit_mismatch_both_directions() {
        // Direction 1: huge raw memecoin count (1_000_000_000 raw units) worth
        // only 100 lamports (< 666_666 default) -> MUST skip swap as dust.
        let low_val =
            compute_implied_wsol_out(1_000_000_000, (1_000, 10_000_000_000), None).unwrap();
        assert_eq!(low_val, 100);
        assert!(!should_run_jupiter_swap(
            1_000_000_000,
            low_val,
            DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS
        ));

        // Direction 2: tiny raw memecoin count (5 units) worth 5 SOL
        // (5_000_000_000 lamports >= 666_666 default) -> MUST run swap.
        let high_val = compute_implied_wsol_out(5, (100_000_000_000, 100), None).unwrap();
        assert_eq!(high_val, 5_000_000_000);
        assert!(should_run_jupiter_swap(
            5,
            high_val,
            DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS
        ));
    }

    #[test]
    fn dust_threshold_boundaries_and_sentinels() {
        // Exact boundary: implied == threshold runs swap; threshold - 1 skips.
        assert!(should_run_jupiter_swap(1, 666_666, 666_666));
        assert!(!should_run_jupiter_swap(1, 666_665, 666_666));
        // Zero memecoin never swaps even when threshold == 0.
        assert!(!should_run_jupiter_swap(0, 0, 0));
        assert!(!should_run_jupiter_swap(0, 1_000_000, 0));
        // u64::MAX sentinel always skips even if implied_wsol_out >= u64::MAX.
        assert!(!should_run_jupiter_swap(1, u64::MAX as u128, u64::MAX));
        assert!(!should_run_jupiter_swap(
            1,
            (u64::MAX as u128) + 1,
            u64::MAX
        ));
    }

    #[test]
    fn implied_wsol_handles_100_percent_withdraw_without_overflow() {
        // 100% withdrawal drains both post-withdraw vaults to (0, 0): falls back
        // to pre-withdraw reserves (10 SOL / 1_000_000 memecoin) cleanly.
        let implied =
            compute_implied_wsol_out(1_000_000, (0, 0), Some((10_000_000_000, 1_000_000))).unwrap();
        assert_eq!(implied, 10_000_000_000);

        // Asymmetric near-100% drain: WSOL drained to 0, 1 unit memecoin left ->
        // falls back to pre-withdraw reserves rather than collapsing implied to 0.
        let asym_wsol =
            compute_implied_wsol_out(999_999, (0, 1), Some((10_000_000_000, 1_000_000))).unwrap();
        assert_eq!(asym_wsol, 9_999_990_000);

        // Asymmetric near-100% drain: memecoin drained to 0, 1 lamport WSOL left ->
        // falls back to pre-withdraw reserves without divide-by-zero.
        let asym_mem =
            compute_implied_wsol_out(1_000_000, (1, 0), Some((10_000_000_000, 1_000_000))).unwrap();
        assert_eq!(asym_mem, 10_000_000_000);

        // Degenerate zero reserves with no pre-withdraw fallback -> Ok(0), no error.
        assert_eq!(compute_implied_wsol_out(100, (0, 0), None).unwrap(), 0);
        assert_eq!(
            compute_implied_wsol_out(100, (0, 0), Some((1_000, 0))).unwrap(),
            0
        );
        assert_eq!(compute_implied_wsol_out(0, (0, 0), None).unwrap(), 0);
    }

    #[test]
    fn vault03_constant_product_floor_accounts_for_amm_price_impact() {
        // 50% LP withdrawal from a 20 SOL / 2_000_000 memecoin pool:
        // post-withdraw reserves = (10 SOL, 1_000_000 memecoin), received = 1_000_000.
        // Spot valuation = 10 SOL, constant-product output = 10 SOL * 1M / (1M + 1M) = 5 SOL.
        let spot = compute_implied_wsol_out(
            1_000_000,
            (10_000_000_000, 1_000_000),
            Some((20_000_000_000, 2_000_000)),
        )
        .unwrap();
        let cp = compute_constant_product_wsol_out(
            1_000_000,
            (10_000_000_000, 1_000_000),
            Some((20_000_000_000, 2_000_000)),
        )
        .unwrap();
        assert_eq!(spot, 10_000_000_000);
        assert_eq!(cp, 5_000_000_000);

        // 10% LP withdrawal: post = (90 SOL, 900_000), received = 100_000 ->
        // spot = 10 SOL, cp = 9 SOL (accounts for 10% constant-product price impact).
        let cp_10pct = compute_constant_product_wsol_out(
            100_000,
            (90_000_000_000, 900_000),
            Some((100_000_000_000, 1_000_000)),
        )
        .unwrap();
        assert_eq!(cp_10pct, 9_000_000_000);

        // 100% withdrawal fallback to pre-withdraw reserves (no divide-by-zero).
        let cp_100pct =
            compute_constant_product_wsol_out(1_000_000, (0, 0), Some((10_000_000_000, 1_000_000)))
                .unwrap();
        assert_eq!(cp_100pct, 5_000_000_000);

        // Degenerate zero inputs return Ok(0).
        assert_eq!(
            compute_constant_product_wsol_out(0, (10, 10), None).unwrap(),
            0
        );
        assert_eq!(
            compute_constant_product_wsol_out(100, (0, 0), None).unwrap(),
            0
        );
    }

    // ---- P1.4(b): Jupiter route-account vetting

    fn leaked_account(key: Pubkey, owner: Pubkey, bytes: Vec<u8>) -> AccountInfo<'static> {
        let bytes = Box::leak(bytes.into_boxed_slice());
        let key = Box::leak(Box::new(key));
        let owner = Box::leak(Box::new(owner));
        AccountInfo::new(
            key,
            false,
            false,
            Box::leak(Box::new(0u64)),
            bytes,
            owner,
            false,
        )
    }

    fn spl_token_account_bytes(
        mint: &Pubkey,
        owner: &Pubkey,
        amount: u64,
        delegate: Option<&Pubkey>,
        close_authority: Option<&Pubkey>,
    ) -> Vec<u8> {
        let mut data = vec![0u8; SPL_TOKEN_ACCOUNT_BASE_LEN];
        data[0..32].copy_from_slice(mint.as_ref());
        data[32..64].copy_from_slice(owner.as_ref());
        data[64..72].copy_from_slice(&amount.to_le_bytes());
        if let Some(d) = delegate {
            data[72..76].copy_from_slice(&1u32.to_le_bytes());
            data[76..108].copy_from_slice(d.as_ref());
        }
        data[108] = 1; // AccountState::Initialized
        if let Some(c) = close_authority {
            data[129..133].copy_from_slice(&1u32.to_le_bytes());
            data[133..165].copy_from_slice(c.as_ref());
        }
        data
    }

    #[test]
    fn route_vetting_allows_legitimate_route_and_rejects_foreign_vault_accounts() {
        let vault_auth = Pubkey::new_unique();
        let vault_base = Pubkey::new_unique();
        let vault_mem = Pubkey::new_unique();
        let amm_auth = Pubkey::new_unique();
        let other_mint = Pubkey::new_unique();
        let forbidden = [Pubkey::new_unique(), Pubkey::new_unique()];

        let base_acct = leaked_account(
            vault_base,
            anchor_spl::token::ID,
            spl_token_account_bytes(&WSOL_MINT, &vault_auth, 0, None, None),
        );
        let mem_acct = leaked_account(
            vault_mem,
            anchor_spl::token::ID,
            spl_token_account_bytes(&other_mint, &vault_auth, 100, None, None),
        );
        let pool_vault = leaked_account(
            Pubkey::new_unique(),
            anchor_spl::token::ID,
            spl_token_account_bytes(&other_mint, &amm_auth, 9_999, None, None),
        );
        let wsol_mint_acct = leaked_account(WSOL_MINT, anchor_spl::token::ID, vec![0u8; 82]);
        let vault_auth_acct = leaked_account(vault_auth, system_program::ID, vec![]);
        // Token-2022 Mint with extensions (len > 165, byte[165] == 1 = Mint): allowed.
        let mut t22_mint_bytes = vec![0u8; 200];
        t22_mint_bytes[165] = 1;
        let t22_mint_acct =
            leaked_account(Pubkey::new_unique(), TOKEN_2022_PROGRAM_ID, t22_mint_bytes);

        let good_route = vec![
            vault_auth_acct.clone(),
            base_acct.clone(),
            mem_acct.clone(),
            pool_vault.clone(),
            wsol_mint_acct,
            t22_mint_acct,
        ];
        vet_jupiter_route_accounts(
            &good_route,
            &forbidden,
            &vault_auth,
            &vault_base,
            &vault_mem,
        )
        .expect("legitimate route must pass vetting");

        // Missing vault_base destination -> PreflightFailed.
        let no_base = vec![
            vault_auth_acct.clone(),
            mem_acct.clone(),
            pool_vault.clone(),
        ];
        assert_eq!(
            vet_jupiter_route_accounts(&no_base, &forbidden, &vault_auth, &vault_base, &vault_mem)
                .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Forbidden explicit key -> PreflightFailed.
        let with_forbidden = vec![
            base_acct.clone(),
            leaked_account(forbidden[0], system_program::ID, vec![]),
        ];
        assert_eq!(
            vet_jupiter_route_accounts(
                &with_forbidden,
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Foreign GraveVault-owned state account (e.g. another pool's PoolRegistry) -> PreflightFailed.
        let with_foreign_state = vec![
            base_acct.clone(),
            leaked_account(Pubkey::new_unique(), crate::ID, vec![0u8; 128]),
        ];
        assert_eq!(
            vet_jupiter_route_accounts(
                &with_foreign_state,
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Foreign classic SPL Token account owned by vault_authority -> PreflightFailed.
        let foreign_vault_ata = leaked_account(
            Pubkey::new_unique(),
            anchor_spl::token::ID,
            spl_token_account_bytes(&other_mint, &vault_auth, 500_000, None, None),
        );
        assert_eq!(
            vet_jupiter_route_accounts(
                &[base_acct.clone(), foreign_vault_ata],
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Foreign SPL Token account with vault_authority as delegate -> PreflightFailed.
        let delegated_ata = leaked_account(
            Pubkey::new_unique(),
            anchor_spl::token::ID,
            spl_token_account_bytes(&other_mint, &amm_auth, 500_000, Some(&vault_auth), None),
        );
        assert_eq!(
            vet_jupiter_route_accounts(
                &[base_acct.clone(), delegated_ata],
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Foreign SPL Token account with vault_authority as close_authority -> PreflightFailed.
        let close_auth_ata = leaked_account(
            Pubkey::new_unique(),
            anchor_spl::token::ID,
            spl_token_account_bytes(&other_mint, &amm_auth, 0, None, Some(&vault_auth)),
        );
        assert_eq!(
            vet_jupiter_route_accounts(
                &[base_acct.clone(), close_auth_ata],
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Foreign Token-2022 account WITH extensions (AccountType::Account = 2) owned by vault_authority -> PreflightFailed.
        let mut t22_acct_bytes =
            spl_token_account_bytes(&other_mint, &vault_auth, 500_000, None, None);
        t22_acct_bytes.push(TOKEN_2022_ACCOUNT_TYPE_ACCOUNT);
        t22_acct_bytes.extend_from_slice(&[0u8; 32]);
        let foreign_t22 =
            leaked_account(Pubkey::new_unique(), TOKEN_2022_PROGRAM_ID, t22_acct_bytes);
        assert_eq!(
            vet_jupiter_route_accounts(
                &[base_acct.clone(), foreign_t22],
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );

        // Token-2022 Multisig (355 bytes, even when byte[165] == 2) -> allowed
        // (Token-2022 forbids extended Accounts of length 355 = Multisig::LEN).
        let mut t22_multisig_bytes = vec![0u8; TOKEN_2022_MULTISIG_LEN];
        t22_multisig_bytes[SPL_TOKEN_ACCOUNT_BASE_LEN] = TOKEN_2022_ACCOUNT_TYPE_ACCOUNT;
        let t22_multisig = leaked_account(
            Pubkey::new_unique(),
            TOKEN_2022_PROGRAM_ID,
            t22_multisig_bytes,
        );
        vet_jupiter_route_accounts(
            &[base_acct.clone(), t22_multisig],
            &forbidden,
            &vault_auth,
            &vault_base,
            &vault_mem,
        )
        .expect("Token-2022 355-byte Multisig must not trigger false positive");

        // Uninitialized / malformed 165-byte SPL Token account -> fails closed (PreflightFailed).
        let uninit_spl = leaked_account(
            Pubkey::new_unique(),
            anchor_spl::token::ID,
            vec![0u8; SPL_TOKEN_ACCOUNT_BASE_LEN],
        );
        assert_eq!(
            vet_jupiter_route_accounts(
                &[base_acct, uninit_spl],
                &forbidden,
                &vault_auth,
                &vault_base,
                &vault_mem
            )
            .unwrap_err(),
            GraveVaultError::PreflightFailed.into()
        );
    }
}

/// Lazy-init a system-owned, zero-data PDA via `system_program::create_account`
/// (or top up its rent-exempt deficit via `system_program::transfer` if an
/// external actor pre-seeded dust lamports below `Rent::minimum_balance(0)`).
/// (Anchor refuses `init`/`init_if_needed` on `SystemAccount` — verified still
/// true under 1.2.2 — so this manual path is the replacement.)
fn lazy_init_system_pda<'info>(
    pda: &UncheckedAccount<'info>,
    payer: &Signer<'info>,
    system_program: &Program<'info, System>,
    seed_prefix: &[u8],
    seed_suffix: &[u8],
    bump: u8,
) -> Result<()> {
    require_keys_eq!(
        *pda.owner,
        system_program::ID,
        GraveVaultError::PreflightFailed
    );
    require!(pda.data_is_empty(), GraveVaultError::PreflightFailed);
    let rent = Rent::get()?.minimum_balance(0);
    let current = pda.lamports();
    if current >= rent {
        return Ok(());
    }
    if current == 0 {
        let bump_seed = [bump];
        let seeds: &[&[u8]] = &[seed_prefix, seed_suffix, &bump_seed];
        let signer_seeds: &[&[&[u8]]] = &[seeds];
        system_program::create_account(
            CpiContext::new_with_signer(
                system_program.key(),
                CreateAccount {
                    from: payer.to_account_info(),
                    to: pda.to_account_info(),
                },
                signer_seeds,
            ),
            rent,
            0,
            &system_program::ID,
        )
    } else {
        let deficit = rent
            .checked_sub(current)
            .ok_or(error!(GraveVaultError::MathOverflow))?;
        system_program::transfer(
            CpiContext::new(
                system_program.key(),
                system_program::Transfer {
                    from: payer.to_account_info(),
                    to: pda.to_account_info(),
                },
            ),
            deficit,
        )
    }
}

/// Transfer lamports from `vault_sol_holding_account` (a system-owned PDA
/// signed by its own `[VAULT_SOL_HOLDING_SEED, pool_address, bump]` seeds)
/// to `to` via `system_program::transfer`.
fn transfer_from_vault_sol_holding<'info>(
    source: &UncheckedAccount<'info>,
    to: &AccountInfo<'info>,
    system_program: &Program<'info, System>,
    amount: u64,
    bump: u8,
    pool_address_bytes: &[u8],
) -> Result<()> {
    if amount == 0 {
        return Ok(());
    }
    let ix = anchor_lang::solana_program::system_instruction::transfer(source.key, to.key, amount);
    let bump_seed = [bump];
    let seeds: &[&[u8]] = &[VAULT_SOL_HOLDING_SEED, pool_address_bytes, &bump_seed];
    invoke_signed(
        &ix,
        &[
            source.to_account_info(),
            to.clone(),
            system_program.to_account_info(),
        ],
        &[seeds],
    )
    .map_err(|_| error!(GraveVaultError::MathOverflow))
}

// =====================================================================
// Events
// =====================================================================

#[event]
pub struct PoolSalvaged {
    pub amm_program_id: Pubkey,
    pub pool_address: Pubkey,
    pub salvor: Pubkey,
    pub lp_holder_amount: u64,
    pub salvor_amount: u64,
    pub protocol_amount: u64,
}

#[event]
pub struct SalvageCompleted {
    pub pool_address: Pubkey,
    pub salvor: Pubkey,
    pub total_proceeds_lamports: u64,
}

// =====================================================================
// Phase 7 property tests (proptest, host-only): the settlement
// arithmetic's security invariants under random and boundary inputs.
// =====================================================================
#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    /// A valid share config: protocol ≤ PROTOCOL_SHARE_BPS_CEILING, the
    /// three shares sum to BPS_DENOMINATOR (generated without underflow:
    /// lp is drawn from the range left after protocol, salvor takes the
    /// remainder).
    fn share_strategy() -> impl Strategy<Value = (u16, u16, u16)> {
        (0u16..=PROTOCOL_SHARE_BPS_CEILING, 0u16..10_000)
            .prop_filter("lp must fit under 10_000 - protocol", |(protocol, lp)| {
                *lp <= 10_000 - *protocol
            })
            .prop_map(|(protocol, lp)| {
                let salvor = 10_000 - protocol - lp;
                (protocol, salvor, lp)
            })
    }

    proptest! {
        // ------------------------------------------------------------
        // D7 conservation: for EVERY valid config and EVERY total —
        // including 0, 1, and u64::MAX — the three shares exhaust the
        // total exactly, the floored shares equal floor(total·bps/10⁴),
        // and the protocol share absorbs every rounding remainder.
        // ------------------------------------------------------------
        #[test]
        fn d7_conservation_exhausts_total_exactly(
            (protocol_bps, salvor_bps, lp_bps) in share_strategy(),
            total in prop::num::u64::ANY,
        ) {
            let (salvor, lp, protocol) =
                split_proceeds(total, salvor_bps, lp_bps).expect("valid config cannot overflow");
            prop_assert_eq!(salvor as u128 + lp as u128 + protocol as u128, total as u128);
            prop_assert_eq!(salvor, ((total as u128 * salvor_bps as u128) / 10_000) as u64);
            prop_assert_eq!(lp, ((total as u128 * lp_bps as u128) / 10_000) as u64);
            prop_assert!(protocol >= ((total as u128 * protocol_bps as u128) / 10_000) as u64,
                "protocol share must never receive less than its own floor");
        }

        // ------------------------------------------------------------
        // Boundary totals: total = 0 pays nothing to anyone; total = 1
        // routes the indivisible lamport to the protocol share (both
        // floors round to zero); u64::MAX cannot overflow the u128
        // intermediates and still conserves.
        // ------------------------------------------------------------
        #[test]
        fn boundary_totals_conserve(
            (_, salvor_bps, lp_bps) in share_strategy(),
        ) {
            for total in [0u64, 1, 2, u64::MAX] {
                let (salvor, lp, protocol) =
                    split_proceeds(total, salvor_bps, lp_bps).expect("valid config cannot overflow");
                prop_assert_eq!(salvor as u128 + lp as u128 + protocol as u128, total as u128);
                if total <= 1 {
                    prop_assert_eq!(salvor, 0);
                    prop_assert_eq!(lp, 0);
                    prop_assert_eq!(protocol, total);
                }
            }
        }

        // ------------------------------------------------------------
        // Slippage cap: the effective cap is bounded by the hard ceiling
        // and by every component that participates; the per-tx override
        // can only TIGHTEN, never loosen.
        // ------------------------------------------------------------
        #[test]
        fn slippage_cap_bounded_and_override_only_tightens(
            config_bps in prop::num::u16::ANY,
            override_bps in prop::num::u16::ANY,
        ) {
            let cap = effective_slippage_cap_bps(config_bps, Some(override_bps));
            prop_assert!(cap <= HARD_MAX_SLIPPAGE_BPS);
            prop_assert!(cap <= config_bps.min(HARD_MAX_SLIPPAGE_BPS));
            prop_assert_eq!(cap, effective_slippage_cap_bps(config_bps, None).min(override_bps));
            prop_assert_eq!(effective_slippage_cap_bps(config_bps, None),
                            config_bps.min(HARD_MAX_SLIPPAGE_BPS));
        }

        // ------------------------------------------------------------
        // P1.5: pool-implied WSOL valuation is total across all u64
        // inputs (never overflows u128, never divides by zero), and
        // `should_run_jupiter_swap` strictly obeys the zero-memecoin
        // and u64::MAX skip invariants.
        // ------------------------------------------------------------
        #[test]
        fn implied_wsol_never_overflows_or_divides_by_zero(
            memecoin_received in prop::num::u64::ANY,
            post_wsol in prop::num::u64::ANY,
            post_mem in prop::num::u64::ANY,
            pre_wsol in prop::num::u64::ANY,
            pre_mem in prop::num::u64::ANY,
            has_pre in prop::bool::ANY,
            threshold in prop::num::u64::ANY,
        ) {
            let pre = if has_pre { Some((pre_wsol, pre_mem)) } else { None };
            let implied = compute_implied_wsol_out(memecoin_received, (post_wsol, post_mem), pre)
                .expect("u64 * u64 / u64 in u128 cannot overflow or divide by zero");
            let cp = compute_constant_product_wsol_out(memecoin_received, (post_wsol, post_mem), pre)
                .expect("constant-product u128 cannot overflow or divide by zero");
            prop_assert!(cp <= implied);
            if memecoin_received == 0 {
                prop_assert_eq!(implied, 0);
                prop_assert!(!should_run_jupiter_swap(memecoin_received, implied, threshold));
            }
            prop_assert!(!should_run_jupiter_swap(memecoin_received, implied, u64::MAX));
            if memecoin_received > 0 && threshold < u64::MAX {
                prop_assert_eq!(
                    should_run_jupiter_swap(memecoin_received, implied, threshold),
                    implied >= threshold as u128
                );
            }
        }
    }
}

// =====================================================================
// Phase 12 adversary tests (host-only) — settlement-math attacks
// (ADV-ST-* in docs/ADVERSARY.md): the pure math helpers must fail
// closed on shapes the handlers never feed them, and the orientation
// derivation must depend on NOTHING but the mint bytes.
// =====================================================================
#[cfg(test)]
mod adversary_tests {
    use super::*;

    /// Local copies of the base suite's fixture helpers (the sibling
    /// `mod tests` is a separate scope).
    fn amm_info_bytes(coin_mint: &Pubkey, pc_mint: &Pubkey, lp_mint: &Pubkey) -> Vec<u8> {
        let mut buf = vec![0u8; RAYDIUM_V4_AMM_INFO_SIZE];
        buf[RAYDIUM_V4_OFF_COIN_MINT..RAYDIUM_V4_OFF_COIN_MINT + 32]
            .copy_from_slice(coin_mint.as_ref());
        buf[RAYDIUM_V4_OFF_PC_MINT..RAYDIUM_V4_OFF_PC_MINT + 32].copy_from_slice(pc_mint.as_ref());
        buf[RAYDIUM_V4_OFF_LP_MINT..RAYDIUM_V4_OFF_LP_MINT + 32].copy_from_slice(lp_mint.as_ref());
        buf
    }

    fn to_account(bytes: Vec<u8>) -> AccountInfo<'static> {
        let bytes = Box::leak(bytes.into_boxed_slice());
        let key = Box::leak(Box::new(Pubkey::new_unique()));
        let owner = Box::leak(Box::new(RAYDIUM_V4_PROGRAM_ID));
        // AccountInfo::new (7 args) — rent_epoch dropped in agave 3.x.
        AccountInfo::new(
            key,
            false,
            false,
            Box::leak(Box::new(0u64)),
            bytes,
            owner,
            false,
        )
    }

    /// ADV-ST-01: the split helper is total for every VALID split, but
    /// a split whose floors exceed the total (invalid sum that a handler
    /// would have refused at 7004) fails CLOSED with MathOverflow — the
    /// math can never mint lamports out of a bad config.
    #[test]
    fn adv_st01_split_fails_closed_on_invalid_sum() {
        let err = split_proceeds(10_000, 9_999, 9_999).unwrap_err();
        assert_eq!(err, GraveVaultError::MathOverflow.into());
        // The boundary is exact: floors summing to exactly the total
        // still conserve (protocol = 0) — a valid 50/50 config at a
        // total the floors divide evenly.
        let (s, l, p) = split_proceeds(10_000, 5_000, 5_000).unwrap();
        assert_eq!((s, l, p), (5_000, 5_000, 0));
    }

    /// ADV-ST-02 (dust): a one-lamport settlement at the default split
    /// puts the ENTIRE lamport on the protocol side — no rounding loss
    /// can strand value between the three legs.
    #[test]
    fn adv_st02_single_lamport_conserves() {
        let (s, l, p) = split_proceeds(1, 4_000, 4_000).unwrap();
        assert_eq!((s + l + p), 1);
        assert_eq!((s, l), (0, 0));
    }

    /// ADV-DC-03 (token decimals edge cases): orientation depends ONLY
    /// on the three mint fields — mutating every other byte of the pool
    /// (fee ticks, "decimals-ish" fields, status bytes) cannot change
    /// how the pool orients or which mints bind.
    #[test]
    fn adv_dc03_orientation_ignores_non_mint_bytes() {
        let memecoin = Pubkey::new_unique();
        let lp = Pubkey::new_unique();
        let mut bytes = amm_info_bytes(&WSOL_MINT, &memecoin, &lp);
        let (base_coin, m, l) = derive_pool_orientation(&to_account(bytes.clone())).unwrap();
        assert!(base_coin);
        assert_eq!((m, l), (memecoin, lp));

        // Scramble every byte outside the three mint windows.
        for (i, b) in bytes.iter_mut().enumerate() {
            let in_mint_window = (RAYDIUM_V4_OFF_COIN_MINT..RAYDIUM_V4_OFF_COIN_MINT + 32)
                .contains(&i)
                || (RAYDIUM_V4_OFF_PC_MINT..RAYDIUM_V4_OFF_PC_MINT + 32).contains(&i)
                || (RAYDIUM_V4_OFF_LP_MINT..RAYDIUM_V4_OFF_LP_MINT + 32).contains(&i);
            if !in_mint_window {
                *b = b.wrapping_add(0x5A);
            }
        }
        let (base_coin2, m2, l2) = derive_pool_orientation(&to_account(bytes)).unwrap();
        assert_eq!((base_coin2, m2, l2), (base_coin, m, l));
    }

    #[test]
    fn p1_3_min_lp_burn_required_exact_ceiling_and_bounds() {
        // Zero supply -> InvalidSnapshotData (7018).
        assert_eq!(
            min_lp_burn_required(0, 100).unwrap_err(),
            GraveVaultError::InvalidSnapshotData.into()
        );
        // Zero or >10_000 bps -> InvariantViolation (7022).
        assert_eq!(
            min_lp_burn_required(10_000, 0).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        assert_eq!(
            min_lp_burn_required(10_000, 10_001).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );

        // Exact boundaries at 1.00% (100 bps) and 0.01% (1 bp).
        assert_eq!(min_lp_burn_required(1, 1).unwrap(), 1);
        assert_eq!(min_lp_burn_required(10_000, 100).unwrap(), 100);
        assert_eq!(min_lp_burn_required(10_001, 100).unwrap(), 101);
        assert_eq!(
            min_lp_burn_required(10_000_000_000, 100).unwrap(),
            100_000_000
        );
        assert_eq!(min_lp_burn_required(10_000_000_000, 1).unwrap(), 1_000_000);
        assert_eq!(min_lp_burn_required(u64::MAX, 10_000).unwrap(), u64::MAX);
    }

    proptest::proptest! {
        #[test]
        fn p1_3_min_lp_burn_required_is_exact_ceiling(
            lp_supply in 1u64..=u64::MAX,
            bps in 1u16..=10_000u16,
        ) {
            let req = min_lp_burn_required(lp_supply, bps).unwrap();
            assert!(req >= 1 && req <= lp_supply);
            let lhs = (req as u128) * (BPS_DENOMINATOR as u128);
            let rhs = (lp_supply as u128) * (bps as u128);
            assert!(lhs >= rhs);
            assert!(((req - 1) as u128) * (BPS_DENOMINATOR as u128) < rhs);
        }
    }
}
