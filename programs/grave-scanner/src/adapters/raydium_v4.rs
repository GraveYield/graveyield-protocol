// SPDX-License-Identifier: Apache-2.0
//
// Raydium V4 (legacy AMM v4) pool adapter — m4 implementation.
//
// Mainnet program ID: 675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8
//
// The Raydium V4 AMM pool account ("AmmInfo") is a 752-byte struct
// documented at:
//   https://github.com/raydium-io/raydium-amm/blob/master/program/src/state.rs
//
// Fields GraveScanner reads from AmmInfo:
//   - coin_vault, pc_vault             (Pubkey) — vault SPL token accounts
//                                                 (reserves live here, NOT on
//                                                 the pool account itself)
//   - coin_vault_mint, pc_vault_mint   (Pubkey) — pool token mint addresses
//                                                 (normalized by WSOL side:
//                                                 quote = WSOL, base = memecoin)
//   - lp_mint                          (Pubkey) — LP token mint
//
// The caller MUST pass `coin_vault`, `pc_vault`, and `lp_mint` accounts
// via `remaining_accounts` (any order — looked up by Pubkey). Reserve and
// LP-supply values are read from those SPL accounts.
//
// Raydium V4's AmmInfo does NOT store a last-swap-timestamp field, so
// Criterion 1 inactivity evidence cannot come from pool bytes at all: it
// is carried by the indexer-signed Ed25519 attestation verified in
// `crate::attestation` (ORACLE-002, Phase 1.2 — spec §5 / decision D8).

use anchor_lang::prelude::*;

use super::PoolData;
use crate::constants::WSOL_MINT;
use crate::errors::GraveScannerError;

/// Mainnet Raydium V4 program ID.
pub const PROGRAM_ID: Pubkey = pubkey!("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8");

/// SPL Token Program ID — both the vault SPL token accounts and the LP
/// mint are owned by this program. We verify ownership explicitly rather
/// than relying on `anchor_spl::Account<T>::try_from`, which tripped the
/// BPF compile under the historical 0.31.x / 0.32.x toolchain.
const SPL_TOKEN_PROGRAM_ID: Pubkey = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

/// Canonical AmmInfo account size on Raydium V4. Pool accounts that
/// don't match this size are rejected as the wrong shape.
pub const AMM_INFO_SIZE: usize = 752;

/// SPL Token Account size (the layout begins with mint + owner + amount).
const TOKEN_ACCOUNT_SIZE: usize = 165;
/// SPL Mint account size.
const MINT_ACCOUNT_SIZE: usize = 82;

/// Byte offsets into AmmInfo for the Pubkey fields we read. Verified
/// against the Raydium open-source AMM source-of-truth and the canonical
/// 752-byte layout: 16 u64 prefix (128) + Fees (64) + StateData (144)
/// + 9 Pubkeys (288) + 8 u64 padding (64) + amm_owner (32) + 2 u64 (16)
/// + 2 u64 padding (16) = 752.
mod offsets {
    // AmmInfo (Raydium V4 pool account).
    // StateData begins at offset 192 (16 u64 prefix = 128 + Fees = 64):
    // need_take_pnl_coin @ 192 (u64), need_take_pnl_pc @ 200 (u64).
    pub const NEED_TAKE_PNL_COIN: usize = 192;
    pub const NEED_TAKE_PNL_PC: usize = 200;
    pub const COIN_VAULT: usize = 336;
    pub const PC_VAULT: usize = 368;
    pub const COIN_VAULT_MINT: usize = 400;
    pub const PC_VAULT_MINT: usize = 432;
    pub const LP_MINT: usize = 464;

    // SPL Token Account layout. See
    // https://github.com/solana-program/token/blob/main/program/src/state.rs
    pub const TOKEN_ACCOUNT_MINT: usize = 0;
    pub const TOKEN_ACCOUNT_AMOUNT: usize = 64;
    pub const TOKEN_ACCOUNT_STATE: usize = 108;

    // SPL Mint layout: mint_authority option (4 + 32) precedes supply.
    pub const MINT_SUPPLY: usize = 36;
}

/// Identify which side of a Raydium V4 pool holds WSOL (P1.2, mirroring
/// `grave_vault::instructions::salvage_pool::derive_pool_orientation` /
/// CPI-010).
///
/// Returns:
///   - `Ok(true)`  when `coin_mint == WSOL_MINT` and `pc_mint != WSOL_MINT`
///     (inverted orientation, e.g. SOL/USDC).
///   - `Ok(false)` when `pc_mint == WSOL_MINT` and `coin_mint != WSOL_MINT`
///     (canonical orientation, e.g. RAY/WSOL).
///   - `Err(UnsupportedAmm)` (`6003`) when neither side is WSOL (e.g.
///     USDC/USDT — v1.1 scope) or both sides are WSOL.
pub(crate) fn derive_wsol_side(coin_mint: &Pubkey, pc_mint: &Pubkey) -> Result<bool> {
    if *coin_mint == WSOL_MINT && *pc_mint != WSOL_MINT {
        Ok(true)
    } else if *pc_mint == WSOL_MINT && *coin_mint != WSOL_MINT {
        Ok(false)
    } else {
        err!(GraveScannerError::UnsupportedAmm)
    }
}

/// Parse a Raydium V4 AMM pool account into `PoolData`.
///
/// Caller must include the pool's `coin_vault`, `pc_vault`, and
/// `lp_mint` accounts in `remaining_accounts` (any order — looked up by
/// Pubkey). Reserves and LP supply are read from those SPL accounts.
///
/// Defense in depth:
///   1. Pool size MUST equal 752 (`AMM_INFO_SIZE`), else PoolDataParseError.
///   2. Exactly one of `coin_vault_mint` / `pc_vault_mint` MUST equal
///      `WSOL_MINT`, else `UnsupportedAmm` (`6003`, P1.2 / mirrors
///      GraveVault CPI-010). `PoolData` is normalized so `quote` is ALWAYS
///      WSOL (lamports for C3 `min_tvl_lamports`, numerator for C2
///      `WSOL / memecoin` price) and `base` is ALWAYS the non-WSOL memecoin.
///   3. coin_vault / pc_vault / lp_mint accounts MUST be owned by the SPL
///      Token Program, else PoolDataParseError. (This replaces the implicit
///      owner check that `anchor_spl::Account<T>::try_from` provided.)
///   4. The actual `mint` field inside each vault SPL Token Account MUST
///      equal the AmmInfo's claimed `coin_vault_mint` / `pc_vault_mint`.
///
/// Note: this adapter avoids `anchor_spl::token::{Mint, TokenAccount}`
/// deserialization AND the `find_account_by_key` helper. Everything is inlined
/// so no cross-function lifetime constraint forces `'info` threading on the
/// calling handler. (Historical: Anchor 0.31.x / 0.32.x rejected generic-
/// lifetime `#[program]` handlers at BPF compile time; 1.2.2 compiles
/// GraveVault's `salvage_pool<'info>` — the inlined shape is retained.)
pub fn parse(
    pool_account_info: &AccountInfo,
    remaining_accounts: &[AccountInfo],
) -> Result<PoolData> {
    let (
        need_take_pnl_coin,
        need_take_pnl_pc,
        coin_vault,
        pc_vault,
        coin_vault_mint,
        pc_vault_mint,
        lp_mint,
    ) = {
        let data = pool_account_info
            .try_borrow_data()
            .map_err(|_| GraveScannerError::PoolDataParseError)?;
        require!(
            data.len() == AMM_INFO_SIZE,
            GraveScannerError::PoolDataParseError
        );
        (
            read_u64_le(&data, offsets::NEED_TAKE_PNL_COIN)?,
            read_u64_le(&data, offsets::NEED_TAKE_PNL_PC)?,
            read_pubkey(&data, offsets::COIN_VAULT)?,
            read_pubkey(&data, offsets::PC_VAULT)?,
            read_pubkey(&data, offsets::COIN_VAULT_MINT)?,
            read_pubkey(&data, offsets::PC_VAULT_MINT)?,
            read_pubkey(&data, offsets::LP_MINT)?,
        )
    };

    // Fail-fast WSOL orientation check (P1.2, mirroring GraveVault CPI-010):
    // rejects non-WSOL and both-WSOL pools with UnsupportedAmm (6003) before
    // reading vault accounts.
    let wsol_is_coin = derive_wsol_side(&coin_vault_mint, &pc_vault_mint)?;

    // Inline account lookup — no helper function = no return-by-reference
    // = no lifetime parameter to thread through the call stack.
    let find = |key: &Pubkey| -> Result<&AccountInfo<'_>> {
        remaining_accounts
            .iter()
            .find(|i| i.key == key)
            .ok_or_else(|| GraveScannerError::PoolDataParseError.into())
    };
    let coin_vault_info = find(&coin_vault)?;
    let pc_vault_info = find(&pc_vault)?;
    let lp_mint_info = find(&lp_mint)?;

    // Explicit owner-validation.
    require_keys_eq!(
        *coin_vault_info.owner,
        SPL_TOKEN_PROGRAM_ID,
        GraveScannerError::PoolDataParseError
    );
    require_keys_eq!(
        *pc_vault_info.owner,
        SPL_TOKEN_PROGRAM_ID,
        GraveScannerError::PoolDataParseError
    );
    require_keys_eq!(
        *lp_mint_info.owner,
        SPL_TOKEN_PROGRAM_ID,
        GraveScannerError::PoolDataParseError
    );

    // Inline SPL account-data reads — each borrow is scoped to its block,
    // never crosses a function boundary.
    let (coin_actual_mint, coin_amount) = {
        let data = coin_vault_info
            .try_borrow_data()
            .map_err(|_| GraveScannerError::PoolDataParseError)?;
        require!(
            data.len() >= TOKEN_ACCOUNT_SIZE,
            GraveScannerError::PoolDataParseError
        );
        // SCAN-04: SPL AccountState::Initialized == 1 (reject Uninitialized/Frozen).
        require!(
            data[offsets::TOKEN_ACCOUNT_STATE] == 1,
            GraveScannerError::PoolDataParseError
        );
        (
            read_pubkey(&data, offsets::TOKEN_ACCOUNT_MINT)?,
            read_u64_le(&data, offsets::TOKEN_ACCOUNT_AMOUNT)?,
        )
    };
    let (pc_actual_mint, pc_amount) = {
        let data = pc_vault_info
            .try_borrow_data()
            .map_err(|_| GraveScannerError::PoolDataParseError)?;
        require!(
            data.len() >= TOKEN_ACCOUNT_SIZE,
            GraveScannerError::PoolDataParseError
        );
        // SCAN-04: SPL AccountState::Initialized == 1 (reject Uninitialized/Frozen).
        require!(
            data[offsets::TOKEN_ACCOUNT_STATE] == 1,
            GraveScannerError::PoolDataParseError
        );
        (
            read_pubkey(&data, offsets::TOKEN_ACCOUNT_MINT)?,
            read_u64_le(&data, offsets::TOKEN_ACCOUNT_AMOUNT)?,
        )
    };
    let lp_supply = {
        let data = lp_mint_info
            .try_borrow_data()
            .map_err(|_| GraveScannerError::PoolDataParseError)?;
        require!(
            data.len() >= MINT_ACCOUNT_SIZE,
            GraveScannerError::PoolDataParseError
        );
        read_u64_le(&data, offsets::MINT_SUPPLY)?
    };

    require_keys_eq!(
        coin_actual_mint,
        coin_vault_mint,
        GraveScannerError::PoolDataParseError
    );
    require_keys_eq!(
        pc_actual_mint,
        pc_vault_mint,
        GraveScannerError::PoolDataParseError
    );

    // SCAN-02: deduct unsettled protocol/fee PnL owed out of the vaults
    // (mirrors Raydium V4 withdraw accounting; open_orders balances are
    // intentionally excluded as negligible/out-of-scope for derelict pools).
    let coin_effective = coin_amount
        .checked_sub(need_take_pnl_coin)
        .ok_or(GraveScannerError::PoolDataParseError)?;
    let pc_effective = pc_amount
        .checked_sub(need_take_pnl_pc)
        .ok_or(GraveScannerError::PoolDataParseError)?;

    // Normalize orientation so `quote` is ALWAYS WSOL (lamports for C3
    // `min_tvl_lamports`) and `base` is ALWAYS the non-WSOL memecoin (so
    // `current_price_q64x64() = quote_reserve / base_reserve = WSOL / memecoin`
    // is directionally identical on both `coin=WSOL` and `pc=WSOL` pools).
    let (base_mint, base_reserve, quote_mint, quote_reserve) = if wsol_is_coin {
        (pc_vault_mint, pc_effective, coin_vault_mint, coin_effective)
    } else {
        (coin_vault_mint, coin_effective, pc_vault_mint, pc_effective)
    };

    Ok(PoolData {
        base_reserve,
        quote_reserve,
        lp_supply,
        base_mint,
        quote_mint,
        lp_mint,
    })
}

fn read_pubkey(data: &[u8], offset: usize) -> Result<Pubkey> {
    require!(
        data.len() >= offset + 32,
        GraveScannerError::PoolDataParseError
    );
    let mut buf = [0u8; 32];
    buf.copy_from_slice(&data[offset..offset + 32]);
    Ok(Pubkey::new_from_array(buf))
}

fn read_u64_le(data: &[u8], offset: usize) -> Result<u64> {
    require!(
        data.len() >= offset + 8,
        GraveScannerError::PoolDataParseError
    );
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&data[offset..offset + 8]);
    Ok(u64::from_le_bytes(buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a synthetic AmmInfo byte fixture with known Pubkeys at the
    /// documented offsets. The remaining bytes are zeroed — sufficient
    /// for layout/offset roundtrip testing without solana-test-validator.
    fn build_synthetic_amm_info(
        coin_vault: &Pubkey,
        pc_vault: &Pubkey,
        coin_vault_mint: &Pubkey,
        pc_vault_mint: &Pubkey,
        lp_mint: &Pubkey,
    ) -> Vec<u8> {
        let mut buf = vec![0u8; AMM_INFO_SIZE];
        buf[offsets::COIN_VAULT..offsets::COIN_VAULT + 32].copy_from_slice(coin_vault.as_ref());
        buf[offsets::PC_VAULT..offsets::PC_VAULT + 32].copy_from_slice(pc_vault.as_ref());
        buf[offsets::COIN_VAULT_MINT..offsets::COIN_VAULT_MINT + 32]
            .copy_from_slice(coin_vault_mint.as_ref());
        buf[offsets::PC_VAULT_MINT..offsets::PC_VAULT_MINT + 32]
            .copy_from_slice(pc_vault_mint.as_ref());
        buf[offsets::LP_MINT..offsets::LP_MINT + 32].copy_from_slice(lp_mint.as_ref());
        buf
    }

    #[test]
    fn amm_info_size_matches_raydium_v4_canonical_752() {
        assert_eq!(AMM_INFO_SIZE, 752);
    }

    #[test]
    fn read_pubkey_extracts_value_at_offset() {
        let key = Pubkey::new_unique();
        let mut data = vec![0u8; 200];
        data[100..132].copy_from_slice(key.as_ref());
        assert_eq!(read_pubkey(&data, 100).unwrap(), key);
    }

    #[test]
    fn read_pubkey_rejects_out_of_bounds_read() {
        let data = vec![0u8; 10];
        assert!(read_pubkey(&data, 5).is_err());
    }

    #[test]
    fn synthetic_fixture_roundtrips_all_five_pubkey_fields() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_vault_mint = Pubkey::new_unique();
        let pc_vault_mint = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let buf = build_synthetic_amm_info(
            &coin_vault,
            &pc_vault,
            &coin_vault_mint,
            &pc_vault_mint,
            &lp_mint,
        );

        assert_eq!(buf.len(), AMM_INFO_SIZE);
        assert_eq!(read_pubkey(&buf, offsets::COIN_VAULT).unwrap(), coin_vault);
        assert_eq!(read_pubkey(&buf, offsets::PC_VAULT).unwrap(), pc_vault);
        assert_eq!(
            read_pubkey(&buf, offsets::COIN_VAULT_MINT).unwrap(),
            coin_vault_mint
        );
        assert_eq!(
            read_pubkey(&buf, offsets::PC_VAULT_MINT).unwrap(),
            pc_vault_mint
        );
        assert_eq!(read_pubkey(&buf, offsets::LP_MINT).unwrap(), lp_mint);
    }
}

// =====================================================================
// Phase 12 adversary tests (host-only) — malicious LP/vault account
// shapes against the Raydium V4 parser (ADV-LP-* in docs/ADVERSARY.md).
// The parser is the trust boundary between arbitrary chain bytes and
// the eligibility evaluator: every malformed shape must revert 6009
// (`PoolDataParseError`) and every non-WSOL / both-WSOL pair must revert
// 6003 (`UnsupportedAmm`) before any number reaches the criteria.
// =====================================================================
#[cfg(test)]
mod adversary_tests {
    use super::*;

    fn synth_pool(
        coin_vault: &Pubkey,
        pc_vault: &Pubkey,
        coin_mint: &Pubkey,
        pc_mint: &Pubkey,
        lp_mint: &Pubkey,
    ) -> Vec<u8> {
        let mut buf = vec![0u8; AMM_INFO_SIZE];
        buf[offsets::COIN_VAULT..offsets::COIN_VAULT + 32].copy_from_slice(coin_vault.as_ref());
        buf[offsets::PC_VAULT..offsets::PC_VAULT + 32].copy_from_slice(pc_vault.as_ref());
        buf[offsets::COIN_VAULT_MINT..offsets::COIN_VAULT_MINT + 32]
            .copy_from_slice(coin_mint.as_ref());
        buf[offsets::PC_VAULT_MINT..offsets::PC_VAULT_MINT + 32].copy_from_slice(pc_mint.as_ref());
        buf[offsets::LP_MINT..offsets::LP_MINT + 32].copy_from_slice(lp_mint.as_ref());
        buf
    }

    fn token_account(mint: &Pubkey, amount: u64) -> Vec<u8> {
        let mut buf = vec![0u8; TOKEN_ACCOUNT_SIZE];
        buf[0..32].copy_from_slice(mint.as_ref());
        buf[offsets::TOKEN_ACCOUNT_AMOUNT..offsets::TOKEN_ACCOUNT_AMOUNT + 8]
            .copy_from_slice(&amount.to_le_bytes());
        buf[offsets::TOKEN_ACCOUNT_STATE] = 1; // SPL AccountState::Initialized
        buf
    }

    fn mint_account(supply: u64) -> Vec<u8> {
        let mut buf = vec![0u8; MINT_ACCOUNT_SIZE];
        buf[offsets::MINT_SUPPLY..offsets::MINT_SUPPLY + 8].copy_from_slice(&supply.to_le_bytes());
        buf
    }

    /// Leak-backed AccountInfo (test-only 'static plumbing).
    fn info(key: Pubkey, owner: &Pubkey, data: Vec<u8>) -> AccountInfo<'static> {
        let data = Box::leak(data.into_boxed_slice());
        let key = Box::leak(Box::new(key));
        let owner = Box::leak(Box::new(*owner));
        let lamports = Box::leak(Box::new(1_000_000u64));
        // AccountInfo::new (7 args) — the rent_epoch field was dropped in
        // the agave split-crate era (solana-account-info 3.x).
        AccountInfo::new(key, false, false, lamports, data, owner, false)
    }

    /// A fully honest fixture (canonical `pc == WSOL`) — proves the negatives
    /// below are the parser refusing MALICE, not a broken fixture.
    #[test]
    fn adv_lp00_honest_fixture_parses() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_mint = Pubkey::new_unique();
        let pc_mint = WSOL_MINT;
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
        );
        let remaining = [
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&coin_mint, 1_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&pc_mint, 2_000),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let parsed = parse(&pool, &remaining).unwrap();
        assert_eq!(parsed.base_mint, coin_mint);
        assert_eq!(parsed.quote_mint, WSOL_MINT);
        assert_eq!(parsed.base_reserve, 1_000);
        assert_eq!(parsed.quote_reserve, 2_000);
        assert_eq!(parsed.lp_supply, 10_000);
    }

    /// ADV-LP-01: a required vault/mint account missing from
    /// remaining_accounts is refused — the parser never invents state.
    #[test]
    fn adv_lp01_missing_remaining_accounts_refused() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_mint = Pubkey::new_unique();
        let pc_mint = WSOL_MINT;
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
        );
        let err = parse(&pool, &[]).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// ADV-LP-02: a vault account NOT owned by the SPL Token program
    /// (attacker-owned lookalike) is refused before any read.
    #[test]
    fn adv_lp02_foreign_vault_owner_refused() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_mint = Pubkey::new_unique();
        let pc_mint = WSOL_MINT;
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
        );
        let attacker_program = Pubkey::new_unique();
        let remaining = [
            info(
                coin_vault,
                &attacker_program,
                token_account(&coin_mint, 1_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&pc_mint, 2_000),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let err = parse(&pool, &remaining).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// ADV-LP-03: the mint embedded INSIDE the vault token account must
    /// equal the mint the pool account claims — a swapped/forged vault
    /// cannot re-label the pool's base or quote token.
    #[test]
    fn adv_lp03_vault_mint_crosscheck_refused() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_mint = Pubkey::new_unique();
        let pc_mint = WSOL_MINT;
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
        );
        let forged_mint = Pubkey::new_unique();
        let remaining = [
            // Vault claims to hold coin_mint, but its embedded mint is
            // an attacker mint — the reserves it reports are not the
            // pool's reserves.
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&forged_mint, 1_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&pc_mint, 2_000),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let err = parse(&pool, &remaining).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// ADV-LP-04: the LP mint owned by the wrong program is refused —
    /// supply cannot be read from attacker bytes.
    #[test]
    fn adv_lp04_foreign_lp_mint_owner_refused() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_mint = Pubkey::new_unique();
        let pc_mint = WSOL_MINT;
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
        );
        let attacker_program = Pubkey::new_unique();
        let remaining = [
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&coin_mint, 1_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&pc_mint, 2_000),
            ),
            info(lp_mint, &attacker_program, mint_account(10_000)),
        ];
        let err = parse(&pool, &remaining).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// ADV-LP-05: wrong pool size (751 bytes) is refused — the layout
    /// contract is exact, not "at least".
    #[test]
    fn adv_lp05_wrong_pool_size_refused() {
        let short = info(Pubkey::new_unique(), &PROGRAM_ID, vec![0u8; 751]);
        let err = parse(&short, &[]).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// P1.2: inverted pool (`coin == WSOL`, e.g. SOL/USDC) normalizes
    /// `quote = (WSOL, coin_amount)` and `base = (memecoin, pc_amount)`.
    #[test]
    fn p1_2_inverted_coin_wsol_orients_quote_to_wsol_and_base_to_memecoin() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let memecoin = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let wsol_lamports = 750_000_000u64; // 0.75 SOL
        let memecoin_raw = 10_000_000u64;
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &WSOL_MINT, &memecoin, &lp_mint),
        );
        let remaining = [
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&WSOL_MINT, wsol_lamports),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&memecoin, memecoin_raw),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(50_000)),
        ];
        let parsed = parse(&pool, &remaining).unwrap();
        assert_eq!(parsed.base_mint, memecoin);
        assert_eq!(parsed.base_reserve, memecoin_raw);
        assert_eq!(parsed.quote_mint, WSOL_MINT);
        assert_eq!(parsed.quote_reserve, wsol_lamports);
        assert_eq!(parsed.lp_supply, 50_000);
        assert_eq!(
            parsed.current_price_q64x64().unwrap(),
            ((wsol_lamports as u128) << 64) / (memecoin_raw as u128)
        );
    }

    /// P1.2: a non-WSOL pair (e.g. USDC/USDT) is rejected fail-fast with
    /// `UnsupportedAmm` (6003), mirroring GraveVault CPI-010 (7019).
    #[test]
    fn p1_2_non_wsol_pair_reverts_unsupported_amm_6003() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let usdc = Pubkey::new_unique();
        let usdt = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &usdc, &usdt, &lp_mint),
        );
        let remaining = [
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&usdc, 1_000_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&usdt, 1_000_000),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let err = parse(&pool, &remaining).unwrap_err();
        assert_eq!(err, GraveScannerError::UnsupportedAmm.into());
    }

    /// P1.2: a degenerate both-WSOL pool is rejected with `UnsupportedAmm` (6003).
    #[test]
    fn p1_2_both_wsol_pair_reverts_unsupported_amm_6003() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &WSOL_MINT, &WSOL_MINT, &lp_mint),
        );
        let err = parse(&pool, &[]).unwrap_err();
        assert_eq!(err, GraveScannerError::UnsupportedAmm.into());
    }

    /// P1.2: vault-mint cross-check (ADV-LP-03) still triggers on an inverted
    /// `coin == WSOL` pool if the PC vault's embedded mint is forged.
    #[test]
    fn p1_2_vault_mint_crosscheck_refused_on_inverted_wsol_pool() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let memecoin = Pubkey::new_unique();
        let forged = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let pool = info(
            Pubkey::new_unique(),
            &PROGRAM_ID,
            synth_pool(&coin_vault, &pc_vault, &WSOL_MINT, &memecoin, &lp_mint),
        );
        let remaining = [
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&WSOL_MINT, 1_000_000_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&forged, 1_000_000),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let err = parse(&pool, &remaining).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// P1.2: proves identical C2 price-collapse direction and C3 WSOL-lamport
    /// TVL gating across mirrored `pc == WSOL` and `coin == WSOL` pools:
    ///   - 99.5% memecoin collapse passes C2 on BOTH orientations;
    ///   - 100x memecoin PUMP fails C2 (`drop_bps == 0`) on BOTH orientations
    ///     (closing the pre-P1.2 inverted-C2 false-positive bug);
    ///   - exact single-lamport C3 TVL floor gates on WSOL lamports (not
    ///     memecoin units) on BOTH orientations.
    #[test]
    fn p1_2_c2_price_collapse_and_c3_tvl_symmetric_across_both_orientations() {
        use crate::criteria::{self, CriteriaInputs, CriteriaThresholds, Phase};

        let parse_pair = |wsol_is_coin: bool, memecoin: Pubkey, wsol_amt: u64, meme_amt: u64| {
            let coin_vault = Pubkey::new_unique();
            let pc_vault = Pubkey::new_unique();
            let lp_mint = Pubkey::new_unique();
            let (coin_mint, pc_mint, coin_amt, pc_amt) = if wsol_is_coin {
                (WSOL_MINT, memecoin, wsol_amt, meme_amt)
            } else {
                (memecoin, WSOL_MINT, meme_amt, wsol_amt)
            };
            let pool = info(
                Pubkey::new_unique(),
                &PROGRAM_ID,
                synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
            );
            let remaining = [
                info(
                    coin_vault,
                    &SPL_TOKEN_PROGRAM_ID,
                    token_account(&coin_mint, coin_amt),
                ),
                info(
                    pc_vault,
                    &SPL_TOKEN_PROGRAM_ID,
                    token_account(&pc_mint, pc_amt),
                ),
                info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
            ];
            parse(&pool, &remaining).unwrap()
        };

        let memecoin = Pubkey::new_unique();
        // Launch state: 100 SOL / 1,000,000 memecoin raw units.
        let launch_canonical = parse_pair(false, memecoin, 100_000_000_000, 1_000_000);
        let launch_inverted = parse_pair(true, memecoin, 100_000_000_000, 1_000_000);
        let launch_price = launch_canonical.current_price_q64x64().unwrap();
        assert_eq!(
            launch_price,
            launch_inverted.current_price_q64x64().unwrap()
        );

        let thresholds = CriteriaThresholds {
            inactivity_seconds: 90 * 24 * 60 * 60,
            price_collapse_bps: 9_900,
            min_tvl_lamports: 500_000_000, // 0.5 SOL
            lp_burn_dust_threshold: 1_000,
        };
        let make_inputs = |pd: &PoolData| CriteriaInputs {
            last_swap_unix_ts: 1_000_000,
            current_unix_ts: 1_000_000 + 91 * 24 * 60 * 60,
            launch_price_q64x64: launch_price,
            current_price_q64x64: pd.current_price_q64x64().unwrap(),
            current_tvl_lamports: pd.quote_reserve,
            lp_supply: pd.lp_supply,
            lp_locked_amount: 0,
            current_epoch: 100,
            anchor_first_eligible_epoch: None,
        };

        // 1. 99.5% memecoin crash at exact C3 TVL floor (0.5 SOL / 1,000,000 meme):
        //    BOTH orientations produce identical PoolData and PASS Phase 1.
        for wsol_is_coin in [false, true] {
            let crashed = parse_pair(wsol_is_coin, memecoin, 500_000_000, 1_000_000);
            assert_eq!(crashed.base_mint, memecoin);
            assert_eq!(crashed.quote_mint, WSOL_MINT);
            assert_eq!(crashed.quote_reserve, 500_000_000);
            assert_eq!(
                criteria::compute_drop_bps(launch_price, crashed.current_price_q64x64().unwrap())
                    .unwrap(),
                9_950
            );
            assert_eq!(
                criteria::evaluate(&make_inputs(&crashed), &thresholds, Phase::One).unwrap(),
                criteria::ALL_CRITERIA_MASK
            );
        }

        // 2. 1 lamport below C3 TVL floor (499,999,999 lamports) even with
        //    10,000,000,000 raw memecoin tokens: BOTH orientations REVERT 6001.
        for wsol_is_coin in [false, true] {
            let sub_tvl = parse_pair(wsol_is_coin, memecoin, 499_999_999, 10_000_000_000);
            assert_eq!(
                criteria::evaluate(&make_inputs(&sub_tvl), &thresholds, Phase::One).unwrap_err(),
                GraveScannerError::PoolNotEligible.into()
            );
        }

        // 3. 100x memecoin PUMP (1,000 SOL / 100,000 meme -> 100x WSOL/meme):
        //    BOTH orientations report drop_bps == 0 and REVERT 6001.
        for wsol_is_coin in [false, true] {
            let pumped = parse_pair(wsol_is_coin, memecoin, 1_000_000_000_000, 100_000);
            assert_eq!(
                criteria::compute_drop_bps(launch_price, pumped.current_price_q64x64().unwrap())
                    .unwrap(),
                0
            );
            assert_eq!(
                criteria::evaluate(&make_inputs(&pumped), &thresholds, Phase::One).unwrap_err(),
                GraveScannerError::PoolNotEligible.into()
            );
        }
    }

    /// SCAN-02: need_take_pnl_coin and need_take_pnl_pc are deducted from raw
    /// vault balances, and underflow fails closed with PoolDataParseError.
    #[test]
    fn scan02_deducts_need_take_pnl_and_fails_closed_on_underflow() {
        let coin_vault = Pubkey::new_unique();
        let pc_vault = Pubkey::new_unique();
        let coin_mint = Pubkey::new_unique();
        let pc_mint = WSOL_MINT;
        let lp_mint = Pubkey::new_unique();
        let mut pool_bytes = synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint);
        pool_bytes[offsets::NEED_TAKE_PNL_COIN..offsets::NEED_TAKE_PNL_COIN + 8]
            .copy_from_slice(&250u64.to_le_bytes());
        pool_bytes[offsets::NEED_TAKE_PNL_PC..offsets::NEED_TAKE_PNL_PC + 8]
            .copy_from_slice(&50_000_000u64.to_le_bytes());

        let pool = info(Pubkey::new_unique(), &PROGRAM_ID, pool_bytes.clone());
        let rem = vec![
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&coin_mint, 1_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&pc_mint, 520_000_000),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let parsed = parse(&pool, &rem).unwrap();
        assert_eq!(parsed.base_reserve, 750);
        assert_eq!(parsed.quote_reserve, 470_000_000);

        // Underflow when need_take_pnl_pc > pc_vault.amount fails closed.
        let rem_underflow = vec![
            info(
                coin_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&coin_mint, 1_000),
            ),
            info(
                pc_vault,
                &SPL_TOKEN_PROGRAM_ID,
                token_account(&pc_mint, 49_999_999),
            ),
            info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
        ];
        let err = parse(&pool, &rem_underflow).unwrap_err();
        assert_eq!(err, GraveScannerError::PoolDataParseError.into());
    }

    /// SCAN-04: Uninitialized (0) and Frozen (2) SPL vault accounts are rejected.
    #[test]
    fn scan04_rejects_uninitialized_or_frozen_vault_token_account() {
        for bad_state in [0u8, 2u8, 3u8] {
            let coin_vault = Pubkey::new_unique();
            let pc_vault = Pubkey::new_unique();
            let coin_mint = Pubkey::new_unique();
            let pc_mint = WSOL_MINT;
            let lp_mint = Pubkey::new_unique();
            let pool = info(
                Pubkey::new_unique(),
                &PROGRAM_ID,
                synth_pool(&coin_vault, &pc_vault, &coin_mint, &pc_mint, &lp_mint),
            );
            let mut bad_pc = token_account(&pc_mint, 1_000_000_000);
            bad_pc[offsets::TOKEN_ACCOUNT_STATE] = bad_state;
            let rem = vec![
                info(
                    coin_vault,
                    &SPL_TOKEN_PROGRAM_ID,
                    token_account(&coin_mint, 1_000),
                ),
                info(pc_vault, &SPL_TOKEN_PROGRAM_ID, bad_pc),
                info(lp_mint, &SPL_TOKEN_PROGRAM_ID, mint_account(10_000)),
            ];
            let err = parse(&pool, &rem).unwrap_err();
            assert_eq!(err, GraveScannerError::PoolDataParseError.into());
        }
    }
}
