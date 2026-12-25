// SPDX-License-Identifier: Apache-2.0
//
// withdraw_protocol_treasury — governance-authority-gated withdrawal from the
// `protocol_treasury` PDA (P1.7 / OD-4 Option A / DR-015).
//
// Preserves the 0-byte rent-exempt minimum (`Rent::get()?.minimum_balance(0)`)
// so `protocol_treasury` remains rent-exempt after every withdrawal (OBS-04).
// Strictly isolated from `lp_holder_pool_vault`, which remains unsweepable by
// any authority key (Charter invariant #2).

use anchor_lang::prelude::*;
use anchor_lang::system_program;

use crate::constants::{PROTOCOL_CONFIG_SEED, PROTOCOL_TREASURY_SEED};
use crate::errors::GraveVaultError;
use crate::state::ProtocolConfig;

#[derive(Accounts)]
pub struct WithdrawProtocolTreasury<'info> {
    #[account(
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = protocol_config.bump,
        has_one = authority @ GraveVaultError::Unauthorized,
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(
        mut,
        seeds = [PROTOCOL_TREASURY_SEED],
        bump,
    )]
    pub protocol_treasury: SystemAccount<'info>,

    #[account(mut)]
    pub destination: SystemAccount<'info>,

    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub(crate) fn validate_treasury_withdrawal(
    treasury_lamports: u64,
    rent_min: u64,
    amount_lamports: u64,
    destination: &Pubkey,
    treasury_key: &Pubkey,
) -> Result<u64> {
    require!(amount_lamports > 0, GraveVaultError::InvariantViolation);
    require!(
        *destination != Pubkey::default() && *destination != *treasury_key,
        GraveVaultError::InvariantViolation
    );
    let max_withdrawable = treasury_lamports.saturating_sub(rent_min);
    require!(
        amount_lamports <= max_withdrawable,
        GraveVaultError::InsufficientTreasuryBalance
    );
    treasury_lamports
        .checked_sub(amount_lamports)
        .ok_or_else(|| GraveVaultError::MathOverflow.into())
}

pub fn handler(ctx: Context<WithdrawProtocolTreasury>, amount_lamports: u64) -> Result<()> {
    let rent_min = Rent::get()?.minimum_balance(0);
    let treasury_lamports = ctx.accounts.protocol_treasury.lamports();
    let treasury_key = ctx.accounts.protocol_treasury.key();
    let destination_key = ctx.accounts.destination.key();
    let remaining_lamports = validate_treasury_withdrawal(
        treasury_lamports,
        rent_min,
        amount_lamports,
        &destination_key,
        &treasury_key,
    )?;

    let signer_seeds: &[&[&[u8]]] = &[&[PROTOCOL_TREASURY_SEED, &[ctx.bumps.protocol_treasury]]];
    system_program::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.key(),
            system_program::Transfer {
                from: ctx.accounts.protocol_treasury.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
            },
            signer_seeds,
        ),
        amount_lamports,
    )?;

    emit!(ProtocolTreasuryWithdrawn {
        authority: ctx.accounts.authority.key(),
        destination: destination_key,
        amount_lamports,
        remaining_lamports,
    });

    Ok(())
}

#[event]
pub struct ProtocolTreasuryWithdrawn {
    pub authority: Pubkey,
    pub destination: Pubkey,
    pub amount_lamports: u64,
    pub remaining_lamports: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treasury_withdrawal_enforces_rent_floor_and_destination_bounds() {
        let rent = 890_880u64;
        let treasury = Pubkey::new_unique();
        let dest = Pubkey::new_unique();

        // Zero amount, default dest, self dest -> 7022.
        assert_eq!(
            validate_treasury_withdrawal(rent + 1_000, rent, 0, &dest, &treasury).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        assert_eq!(
            validate_treasury_withdrawal(rent + 1_000, rent, 1, &Pubkey::default(), &treasury)
                .unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );
        assert_eq!(
            validate_treasury_withdrawal(rent + 1_000, rent, 1, &treasury, &treasury).unwrap_err(),
            GraveVaultError::InvariantViolation.into()
        );

        // At floor or below floor -> 7031.
        assert_eq!(
            validate_treasury_withdrawal(0, rent, 1, &dest, &treasury).unwrap_err(),
            GraveVaultError::InsufficientTreasuryBalance.into()
        );
        assert_eq!(
            validate_treasury_withdrawal(rent, rent, 1, &dest, &treasury).unwrap_err(),
            GraveVaultError::InsufficientTreasuryBalance.into()
        );

        // 1 lamport above max_withdrawable -> 7031.
        assert_eq!(
            validate_treasury_withdrawal(rent + 500, rent, 501, &dest, &treasury).unwrap_err(),
            GraveVaultError::InsufficientTreasuryBalance.into()
        );

        // Exact max_withdrawable -> leaves exactly rent_min.
        let rem = validate_treasury_withdrawal(rent + 500, rent, 500, &dest, &treasury).unwrap();
        assert_eq!(rem, rent);
    }
}
