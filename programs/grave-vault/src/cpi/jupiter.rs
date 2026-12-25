// SPDX-License-Identifier: Apache-2.0
//
// Jupiter v6 swap CPI helper.
//
// The salvor's bot pre-computes the route via Jupiter's quote API and passes
// the encoded `route` instruction data + the per-route accounts as inputs
// to `salvage_pool`. This helper builds the cross-program invocation with
// `vault_authority` as the signer (the vault owns the source memecoin) and
// returns the delta of the destination base-token account balance.
//
// Slippage is enforced by the caller: BEFORE this call the handler gates
// the submitted `min_quote_output_lamports` against the protocol slippage
// ceiling over the pool-implied conversion (Phase 3, SLIP-001), and AFTER
// it returns the swap-leg output is compared against the same floor
// (`SlippageExceeded`) — or the dust-threshold pre-check skipped the call
// entirely.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke_signed;
use anchor_spl::token::TokenAccount;

use crate::constants::{JUPITER_V6_PROGRAM_ID, VAULT_AUTHORITY_SEED};
use crate::errors::GraveVaultError;

/// Input to the Jupiter v6 swap CPI.
pub struct JupiterSwapInput<'a, 'info> {
    /// The Jupiter v6 program account. Included in the CPI's account list —
    /// the runtime requires the callee program to be among the caller's
    /// accounts.
    pub jupiter_program: &'a AccountInfo<'info>,
    pub vault_authority: &'a AccountInfo<'info>,
    /// The vault's destination token account for the swap output. We snapshot
    /// its balance pre/post to compute the actual output amount (independent
    /// of any quoted-output value passed in `route_data`).
    pub destination_token_account: &'a AccountInfo<'info>,
    /// Route accounts the salvor's quote produced. Forwarded verbatim to
    /// Jupiter v6. Salvor is responsible for ordering correctly.
    pub route_accounts: &'a [AccountInfo<'info>],
    /// Route instruction data (typically Jupiter v6 `route` discriminator +
    /// encoded plan). Forwarded verbatim.
    pub route_data: Vec<u8>,
    /// PDA bump for `vault_authority`.
    pub vault_authority_bump: u8,
}

/// Result of a Jupiter swap: actual lamports/tokens delivered to the
/// destination token account (post - pre balance).
#[derive(Clone, Copy, Debug, Default)]
pub struct JupiterSwapOutput {
    pub output_amount: u64,
}

pub fn swap<'a, 'info>(input: JupiterSwapInput<'a, 'info>) -> Result<JupiterSwapOutput> {
    // Empty route is an obvious caller bug — fail early rather than make
    // Jupiter return a less helpful error.
    require!(
        !input.route_data.is_empty(),
        GraveVaultError::JupiterSwapFailed
    );
    require_keys_eq!(
        *input.jupiter_program.key,
        JUPITER_V6_PROGRAM_ID,
        GraveVaultError::PreflightFailed
    );

    // Snapshot destination token account balance + lamports.
    let pre_lamports = input.destination_token_account.lamports();
    let pre_balance: u64 = {
        let data = input.destination_token_account.try_borrow_data()?;
        let acct = TokenAccount::try_deserialize(&mut &data[..])
            .map_err(|_| error!(GraveVaultError::JupiterSwapFailed))?;
        acct.amount
    };

    // Build CPI. Jupiter's route doesn't require the destination token
    // account to be in any specific position — it's part of `route_accounts`.
    // We just forward what the salvor's quote produced.
    let mut metas: Vec<AccountMeta> = Vec::with_capacity(input.route_accounts.len());
    for acct in input.route_accounts.iter() {
        metas.push(AccountMeta {
            pubkey: *acct.key,
            is_signer: acct.is_signer,
            is_writable: acct.is_writable,
        });
    }
    // Ensure vault_authority is marked signer in the meta list (it must be
    // because we sign for it). The salvor's quote may or may not have
    // flagged this; the actual signing happens via invoke_signed's seeds.
    for meta in metas.iter_mut() {
        if meta.pubkey == *input.vault_authority.key {
            meta.is_signer = true;
        }
    }

    let ix = Instruction {
        program_id: JUPITER_V6_PROGRAM_ID,
        accounts: metas,
        data: input.route_data,
    };

    // Build account list for invoke_signed — must include every account
    // referenced by the instruction's metas, plus the callee program itself
    // (the runtime resolves the CPI's program_id against the caller's list).
    let mut account_infos: Vec<AccountInfo<'info>> =
        Vec::with_capacity(input.route_accounts.len() + 1);
    account_infos.push(input.jupiter_program.clone());
    for acct in input.route_accounts.iter() {
        account_infos.push((*acct).clone());
    }

    let bump = [input.vault_authority_bump];
    let signer_seeds: &[&[u8]] = &[VAULT_AUTHORITY_SEED, &bump];
    invoke_signed(&ix, &account_infos, &[signer_seeds])
        .map_err(|_| error!(GraveVaultError::JupiterSwapFailed))?;

    // Snapshot post balance + lamports.
    let post_lamports = input.destination_token_account.lamports();
    let (post_balance, is_native): (u64, bool) = {
        let data = input.destination_token_account.try_borrow_data()?;
        let acct = TokenAccount::try_deserialize(&mut &data[..])
            .map_err(|_| error!(GraveVaultError::JupiterSwapFailed))?;
        (acct.amount, acct.is_native.is_some())
    };

    let token_delta = post_balance
        .checked_sub(pre_balance)
        .ok_or(error!(GraveVaultError::MathOverflow))?;

    // P1.4(a) defense-in-depth (HIGH-01): for native WSOL destinations,
    // real inflows increase BOTH `amount` and `lamports` by the exact swap
    // output. Bounding by `min(token_delta, lamport_delta)` prevents any
    // pre-existing unsynced native SOL lamports materialized via `sync_native`
    // inside the swap CPI from inflating `output_amount`.
    let output_amount = if is_native {
        let lamport_delta = post_lamports
            .checked_sub(pre_lamports)
            .ok_or(error!(GraveVaultError::MathOverflow))?;
        token_delta.min(lamport_delta)
    } else {
        token_delta
    };

    Ok(JupiterSwapOutput { output_amount })
}
