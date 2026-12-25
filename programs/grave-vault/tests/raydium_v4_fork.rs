// SPDX-License-Identifier: Apache-2.0
//
// Phase 2.1 fork harness (roadmap Phase 2, checklist CPI-009).
//
// Executes the REAL GraveVault `salvage_pool` instruction against the REAL
// mainnet Raydium V4 / OpenBook / SPL-token bytecode inside an in-process
// Solana VM (`solana-program-test`), seeded with byte-for-byte mainnet state
// of the canonical Raydium SOL/USDC V4 pool (58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2):
//
//   AmmInfo, coin/pc vaults, LP mint, open orders, target orders, OpenBook
//   market + its vaults + bids/asks/event queue, and the four program ELFs.
//
// The harness forges exactly three things (documented shortcuts — the vault
// only ever reads them):
//   1. the EligibilityCert PDA (serialised with GraveScanner's own
//      `EligibilityCert::try_serialize`, so layout drift fails loudly),
//   2. the salvor's LP token account balance (real holders can't be asked),
//   3. the salvor's lamports.
//
// What this PROVES (the acceptance bar for CPI-009):
//   - the vault's 22-account withdraw ordering is accepted by the deployed
//     Raydium V4 bytecode (a real LP burn + real reserve transfers execute),
//   - the salvor signs as `user_owner` (their outer-transaction signature
//     propagates through the vault's CPI),
//   - LP supply decreases by exactly the burned amount,
//   - balance deltas land in the right vault accounts and settle 40/40/20,
//   - scrambled / malicious account submissions are rejected — by the vault's
//     pre-flight where the vault is the defence, and by the real Raydium V4
//     program where V4 is.
//
// NOTE (Phase 3): the Jupiter conversion pipeline is exercised by the
// SIBLING harness `tests/jupiter_conversion_fork.rs` (dust threshold at the
// protocol default, real V4 swapBaseIn through a test-only Jupiter stand-in
// at the pinned Jupiter v6 program id). This file keeps the dust threshold
// at u64::MAX so the conversion leg is skipped, exactly as shipped in
// Phase 2.1 — it remains the regression lock for the withdraw CPI.
//
// Fixtures are fetched once via `scripts/fetch_v4_fork_fixtures.mjs` (they
// are gitignored). Without them the tests SKIP with a message so CI stays
// green; with them they run for real. `grave_vault.so` must be copied into
// tests/fixtures after `cargo build-sbf` (see scripts/build_fork_harness.sh).

// solana-sdk 2.3 deprecated the monolithic `system_program` module and the
// 3.0 facade removed it entirely; the canonical address source in the
// agave split-crate era is `solana_sdk_ids::system_program` (same 3.1.x
// instance the rest of the graph uses).

use std::str::FromStr;

use anchor_lang::AccountSerialize;
use grave_scanner::state::EligibilityCert;
use grave_vault::constants::{
    RAYDIUM_V4_AMM_AUTHORITY, RAYDIUM_V4_PROGRAM_ID, VAULT_AUTHORITY_SEED, WSOL_MINT,
};
use serde_json::Value;
use solana_program_test::{BanksClient, BanksClientError, ProgramTest, ProgramTestContext};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction, InstructionError},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    rent::Rent,
    signature::Keypair,
    signer::Signer,
    transaction::{Transaction, TransactionError},
};
use solana_sdk_ids::{
    system_program,
    sysvar::{instructions as instructions_sysvar, slot_hashes as slot_hashes_sysvar},
};

// Shared fixture-loading + skip-integrity plumbing (see common/fork_support.rs
// for the Workflow A vs Workflow B contract).
#[macro_use]
#[path = "common/fork_support.rs"]
mod fork_support;
#[path = "common/snapshot_attestation_support.rs"]
mod snap_support;
use fork_support::{
    fixtures_dir, load_manifest, post_settlement_v4_pool_fixture, stale_v4_pnl_mark_status,
    synthetic_stale_v4_pool_fixture, PostSettlementDelta, SyntheticStaleDelta, V4StalePnlStatus,
};

// GraveVault / GraveScanner placeholder program IDs (KEYS-003; same values as
// Anchor.toml). The vault ID also comes from `declare_id!`.
fn vault_id() -> Pubkey {
    grave_vault::ID
}
fn scanner_id() -> Pubkey {
    Pubkey::from_str("EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL").unwrap()
}
fn spl_token_id() -> Pubkey {
    anchor_spl::token::ID
}
fn spl_ata_id() -> Pubkey {
    anchor_spl::associated_token::ID
}

// Error codes asserted by the negative tests (grave-vault errors.rs).
const ERR_ELIGIBILITY_CERT_EXPIRED: u32 = 7002;
const ERR_PREFLIGHT_FAILED: u32 = 7013;

// Raw deployed-AMM error code: InsufficientFunds (Raydium AmmError index 40).
const AMM_ERR_INSUFFICIENT_FUNDS: u32 = 40;

// Raw deployed-AMM error code: CalcPnlError (Raydium AmmError index 37) —
// the production-relevant stale-PNL failure the untouched-state test
// below observes and reports (P125-02).
const AMM_ERR_CALC_PNL: u32 = 37;

// Anchored timestamps: genesis clock is "now", so certs expiring in 2100 are
// valid and certs expiring in 2001 are expired — regardless of test time.
const TS_VALID_UNTIL_2100: i64 = 4_102_444_800;
const TS_LONG_PAST: i64 = 1_000_000_000;

// AmmInfo offset of `lp_amount` (the pool's tracked LP balance).
const AMM_LP_AMOUNT_OFF: usize = 720;

// SPL token account amount offset (165-byte classic token account).
const TA_AMOUNT: usize = 64;
// SPL mint supply offset.
const MINT_SUPPLY: usize = 36;

// =====================================================================
// Fixture loading (shared plumbing in common/fork_support.rs)
// =====================================================================

fn b58encode_pubkey(bytes: &[u8]) -> String {
    const B58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let mut digits = vec![0u8];
    for &b in bytes {
        let mut carry = b as u32;
        for d in digits.iter_mut() {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut out = String::new();
    if bytes.first() == Some(&0) {
        out.push('1');
    }
    while let Some(&0) = digits.last() {
        digits.pop();
    }
    for d in digits.iter().rev() {
        out.push(B58[*d as usize] as char);
    }
    out
}

fn pk(s: &str) -> Pubkey {
    Pubkey::from_str(s).unwrap()
}

/// Real mainnet account from the manifest: (pubkey, Account).
fn load_real_account(manifest: &Value, name: &str) -> (Pubkey, Account) {
    let entry = &manifest["accounts"][name];
    let data = std::fs::read(fixtures_dir().join(entry["file"].as_str().unwrap()))
        .unwrap_or_else(|e| panic!("missing fixture for {name}: {e}"));
    let account = Account {
        lamports: entry["lamports"].as_u64().unwrap(),
        data,
        owner: pk(entry["owner"].as_str().unwrap()),
        executable: false,
        rent_epoch: u64::MAX,
    };
    (pk(entry["pubkey"].as_str().unwrap()), account)
}

fn read_u64(data: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(data[off..off + 8].try_into().unwrap())
}

/// Raw bytes of a named fixture FILE (no Account construction) — used by
/// the stale-PNL fidelity tests to prove that fixture loading and genesis
/// injection never mutate the captured Mainnet bytes (P125-02).
fn fixture_file_bytes(manifest: &Value, name: &str) -> Vec<u8> {
    let entry = &manifest["accounts"][name];
    std::fs::read(fixtures_dir().join(entry["file"].as_str().unwrap()))
        .unwrap_or_else(|e| panic!("missing fixture for {name}: {e}"))
}

fn token_amount(account: &Account) -> u64 {
    read_u64(&account.data, TA_AMOUNT)
}

fn mint_supply(account: &Account) -> u64 {
    read_u64(&account.data, MINT_SUPPLY)
}

fn forged_token_account(mint: &Pubkey, owner: &Pubkey, amount: u64) -> Account {
    let mut data = vec![0u8; 165];
    data[0..32].copy_from_slice(mint.as_ref());
    data[32..64].copy_from_slice(owner.as_ref());
    data[TA_AMOUNT..TA_AMOUNT + 8].copy_from_slice(&amount.to_le_bytes());
    data[108] = 1; // AccountState::Initialized
    Account {
        lamports: Rent::default().minimum_balance(165),
        data,
        owner: spl_token_id(),
        executable: false,
        rent_epoch: u64::MAX,
    }
}

// =====================================================================
// Harness
// =====================================================================

struct ForkHarness {
    pt: Option<ProgramTest>,
    _ctx: Option<ProgramTestContext>,
    // Real mainnet pubkeys.
    pool: Pubkey,
    amm_program: Pubkey,
    coin_vault: Pubkey,
    pc_vault: Pubkey,
    lp_mint: Pubkey,
    pc_mint: Pubkey,
    open_orders: Pubkey,
    target_orders: Pubkey,
    market: Pubkey,
    market_program: Pubkey,
    market_coin_vault: Pubkey,
    market_pc_vault: Pubkey,
    vault_signer: Pubkey,
    event_queue: Pubkey,
    bids: Pubkey,
    asks: Pubkey,
    // Real mainnet numbers (read from fixture bytes).
    coin_reserve: u64,
    pc_reserve: u64,
    lp_supply: u64,
    amm_lp_amount: u64,
    lp_burn_plan: u64,
    // Derived / forged identities.
    salvor: Keypair,
    cert_pda: Pubkey,
    protocol_config: Pubkey,
    vault_authority: Pubkey,
    pool_registry: Pubkey,
    salvage_receipt: Pubkey,
    lp_holder_pool_vault: Pubkey,
    protocol_treasury: Pubkey,
    vault_sol_holding: Pubkey,
    vault_base_ata: Pubkey,
    vault_memecoin_ata: Pubkey,
    salvor_lp_ata: Pubkey,
    /// P125-02: the stale-PNL status of the CAPTURED Mainnet snapshot,
    /// evaluated on the byte-for-byte loaded accounts BEFORE any genesis
    /// injection. Never mutated by the harness.
    pnl_status: V4StalePnlStatus,
    /// P125-02: the captured target_orders FILE bytes (the untouched
    /// Mainnet state) — the fidelity baseline the VM-injected account is
    /// asserted against by the dedicated stale-PNL tests.
    target_orders_file_bytes: Vec<u8>,
}

/// Which EXPLICIT (named) fixture transformation — if any — is applied to
/// the target_orders IN-MEMORY COPY before genesis injection. The captured
/// fixture FILES are never touched in ANY mode (P125-02).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TargetOrdersMode {
    /// Byte-for-byte captured state, untouched (the default).
    Untouched,
    /// `post_settlement_v4_pool_fixture`: settle a stale mark (a documented
    /// no-op on healthy/withdraw-only captures).
    PostSettlement,
    /// `synthetic_stale_v4_pool_fixture`: CONSTRUCT a verified stale mark
    /// (deterministic CalcPnlError-37 evidence, independent of whether the
    /// captured snapshot happens to be stale).
    SyntheticStale,
}

/// The delta of whichever named builder ran (`None` in Untouched mode).
enum FixtureDelta {
    None,
    PostSettlement(PostSettlementDelta),
    SyntheticStale(SyntheticStaleDelta),
}

impl ForkHarness {
    /// Builds the genesis from the CAPTURED MAINNET STATE, UNTOUCHED
    /// (P125-02: no stale-PNL normalization anywhere in genesis setup).
    /// Returns None (after printing a SKIP reason) when fixtures are
    /// absent, so CI without fixtures stays green. `extra` accounts are
    /// injected into genesis (used by adversarial tests).
    fn try_new(cert_expires_at: i64, extra: Vec<(Pubkey, Account)>) -> Option<Self> {
        Self::try_new_impl(cert_expires_at, extra, TargetOrdersMode::Untouched).map(|(h, _)| h)
    }

    /// The EXPLICIT post-settlement scenario constructor: identical
    /// genesis, except the NAMED `post_settlement_v4_pool_fixture`
    /// builder is applied to the target_orders COPY before injection
    /// (a loud, field-scoped, documented transformation — never part of
    /// ordinary fixture loading). Returns the exact delta so the test
    /// can assert only the settlement-related fields changed.
    fn try_new_post_settlement(
        cert_expires_at: i64,
        extra: Vec<(Pubkey, Account)>,
    ) -> Option<(Self, PostSettlementDelta)> {
        Self::try_new_impl(cert_expires_at, extra, TargetOrdersMode::PostSettlement).map(
            |(h, delta)| match delta {
                FixtureDelta::PostSettlement(d) => (h, d),
                _ => unreachable!("PostSettlement mode returns a PostSettlement delta"),
            },
        )
    }

    /// The EXPLICIT synthetic-stale scenario constructor (review follow-up
    /// to P125-02): identical genesis, except the NAMED
    /// `synthetic_stale_v4_pool_fixture` builder CONSTRUCTS a verified
    /// stale pnl mark in the target_orders COPY before injection —
    /// deterministic CalcPnlError-37 evidence that does not depend on the
    /// captured snapshot happening to be stale. Returns the exact delta so
    /// the test can assert the mark was established and the rewrite stayed
    /// confined to the calc_pnl fields.
    fn try_new_synthetic_stale(
        cert_expires_at: i64,
        extra: Vec<(Pubkey, Account)>,
    ) -> Option<(Self, SyntheticStaleDelta)> {
        Self::try_new_impl(cert_expires_at, extra, TargetOrdersMode::SyntheticStale).map(
            |(h, delta)| match delta {
                FixtureDelta::SyntheticStale(d) => (h, d),
                _ => unreachable!("SyntheticStale mode returns a SyntheticStale delta"),
            },
        )
    }

    fn try_new_impl(
        cert_expires_at: i64,
        extra: Vec<(Pubkey, Account)>,
        mode: TargetOrdersMode,
    ) -> Option<(Self, FixtureDelta)> {
        let manifest = load_manifest()?;
        let parsed = &manifest["parsed"];

        let amm_program = pk(manifest["amm_program"].as_str().unwrap());
        let market_program = pk(manifest["market_program"].as_str().unwrap());
        let pool = pk(manifest["pool_address"].as_str().unwrap());

        // ---- real accounts, byte-for-byte from mainnet
        let (pool_addr, pool_acct) = load_real_account(&manifest, "pool");
        let (coin_vault, coin_vault_acct) = load_real_account(&manifest, "coin_vault");
        let (pc_vault, pc_vault_acct) = load_real_account(&manifest, "pc_vault");
        let (lp_mint, lp_mint_acct) = load_real_account(&manifest, "lp_mint");
        let (coin_mint, coin_mint_acct) = load_real_account(&manifest, "coin_mint");
        let (pc_mint, pc_mint_acct) = load_real_account(&manifest, "pc_mint");
        let (wsol_mint, wsol_mint_acct) = load_real_account(&manifest, "wsol_mint");
        let (open_orders, open_orders_acct) = load_real_account(&manifest, "open_orders");
        let (target_orders, mut target_orders_acct) = load_real_account(&manifest, "target_orders");
        let (market, market_acct) = load_real_account(&manifest, "market");
        let (market_coin_vault, market_coin_vault_acct) =
            load_real_account(&manifest, "market_coin_vault");
        let (market_pc_vault, market_pc_vault_acct) =
            load_real_account(&manifest, "market_pc_vault");
        let (event_queue, event_queue_acct) = load_real_account(&manifest, "event_queue");
        let (bids, bids_acct) = load_real_account(&manifest, "bids");
        let (asks, asks_acct) = load_real_account(&manifest, "asks");
        let (vault_signer, vault_signer_acct) = load_real_account(&manifest, "vault_signer");

        assert_eq!(pool_addr, pool);
        // v1.0 frozen orientation (spec D5): the coin side must be WSOL.
        assert_eq!(coin_mint, WSOL_MINT);
        assert_eq!(coin_mint, pk(parsed["coinMint"].as_str().unwrap()));
        assert!(manifest["base_is_coin_side"].as_bool().unwrap());

        let coin_reserve = read_u64(&coin_vault_acct.data, TA_AMOUNT);
        let pc_reserve = read_u64(&pc_vault_acct.data, TA_AMOUNT);
        let lp_supply = read_u64(&lp_mint_acct.data, MINT_SUPPLY);
        let amm_lp_amount = read_u64(&pool_acct.data, AMM_LP_AMOUNT_OFF);
        assert!(lp_supply > 0);
        assert!(amm_lp_amount > 0);
        // Burn 0.01% of supply — both sides must yield non-zero amounts (the
        // real V4 rejects zero outputs) and stay below the pool's tracked LP.
        let lp_burn_plan = lp_supply.div_ceil(10_000);
        assert!(
            lp_burn_plan < amm_lp_amount,
            "planned burn must be < amm.lp_amount"
        );
        assert!(
            (coin_reserve as u128) * (lp_burn_plan as u128) / (lp_supply as u128) > 0
                && (pc_reserve as u128) * (lp_burn_plan as u128) / (lp_supply as u128) > 0,
            "planned burn rounds to zero on one side"
        );

        // CI determinism: settle a stale mainnet pnl mark if this snapshot
        // exhibits the CalcPnlError-37 transient (see fork_support for the
        // full story). Healthy snapshots pass through untouched.
        // P125-02 REWRITE: the captured Mainnet state is ALWAYS loaded and
        // injected UNTOUCHED. The stale-PNL status is evaluated here (pure,
        // non-mutating) and recorded on the harness; ONLY the explicit
        // post-settlement scenario applies the NAMED builder to the
        // target_orders copy, and it reports exactly what it rewrote.
        let pnl_status = stale_v4_pnl_mark_status(
            &pool_acct,
            &target_orders_acct,
            &coin_vault_acct,
            &pc_vault_acct,
        );
        let target_orders_file_bytes = fixture_file_bytes(&manifest, "target_orders");
        assert_eq!(
            target_orders_acct.data, target_orders_file_bytes,
            "P125-02 fidelity: load_real_account must yield the byte-for-byte captured target_orders bytes"
        );
        let fixture_delta = match mode {
            TargetOrdersMode::Untouched => FixtureDelta::None,
            TargetOrdersMode::PostSettlement => {
                FixtureDelta::PostSettlement(post_settlement_v4_pool_fixture(
                    &pool_acct,
                    &mut target_orders_acct,
                    &coin_vault_acct,
                    &pc_vault_acct,
                ))
            }
            TargetOrdersMode::SyntheticStale => {
                FixtureDelta::SyntheticStale(synthetic_stale_v4_pool_fixture(
                    &pool_acct,
                    &mut target_orders_acct,
                    &coin_vault_acct,
                    &pc_vault_acct,
                ))
            }
        };

        // ---- derived / forged identities
        let salvor = Keypair::new();
        let (cert_pda, cert_bump) = Pubkey::find_program_address(
            &[b"eligibility_cert", amm_program.as_ref(), pool.as_ref()],
            &scanner_id(),
        );
        let (protocol_config, _) = Pubkey::find_program_address(&[b"protocol_config"], &vault_id());
        let (vault_authority, _) =
            Pubkey::find_program_address(&[VAULT_AUTHORITY_SEED], &vault_id());
        let (pool_registry, _) =
            Pubkey::find_program_address(&[b"pool_registry", pool.as_ref()], &vault_id());
        let (salvage_receipt, _) =
            Pubkey::find_program_address(&[b"salvage_receipt", pool.as_ref()], &vault_id());
        let (lp_holder_pool_vault, _) =
            Pubkey::find_program_address(&[b"lp_holder_pool", pool.as_ref()], &vault_id());
        let (protocol_treasury, _) =
            Pubkey::find_program_address(&[b"protocol_treasury"], &vault_id());
        let (vault_sol_holding, _) =
            Pubkey::find_program_address(&[b"vault_sol_holding", pool.as_ref()], &vault_id());
        // Classic ATA derivation: PDA ["wallet", "token_program", "mint"] under
        // the SPL associated-token-account program.
        let ata = |wallet: &Pubkey, mint: &Pubkey| {
            Pubkey::find_program_address(
                &[wallet.as_ref(), spl_token_id().as_ref(), mint.as_ref()],
                &spl_ata_id(),
            )
            .0
        };
        let vault_base_ata = ata(&vault_authority, &WSOL_MINT);
        let vault_memecoin_ata = ata(&vault_authority, &pc_mint);
        let salvor_lp_ata = ata(&salvor.pubkey(), &lp_mint);

        // ---- program-test genesis
        let mut pt = ProgramTest::default();
        pt.prefer_bpf(true);
        // The salvage tx runs a real V4 withdraw + 3 ATA creates + 4 token /
        // system transfers; the 200k default would truncate it. Production
        // salvor txs set the equivalent budget via a compute-budget ix.
        pt.set_compute_max_units(1_400_000);
        pt.set_transaction_account_lock_limit(64);

        // Programs: real mainnet ELFs from tests/fixtures/. EVERY required
        // registration is checked — the old `add_program(name, id, None)`
        // path panicked deep inside program-test with a generic message when
        // an ELF was absent, bypassing both the skip contract and the
        // fixture-dir source of truth the other six suites use.
        if !fork_support::required_elfs_registered(
            &mut pt,
            &[
                ("grave_vault.so", vault_id()),
                ("raydium_v4.so", amm_program),
                ("serum_dex.so", market_program),
                ("spl_token.so", spl_token_id()),
                ("spl_ata.so", spl_ata_id()),
            ],
        ) {
            return None;
        }

        // Real mainnet state.
        pt.add_account(pool_addr, pool_acct);
        pt.add_account(coin_vault, coin_vault_acct);
        pt.add_account(pc_vault, pc_vault_acct);
        pt.add_account(lp_mint, lp_mint_acct);
        pt.add_account(coin_mint, coin_mint_acct);
        pt.add_account(pc_mint, pc_mint_acct);
        pt.add_account(wsol_mint, wsol_mint_acct);
        pt.add_account(open_orders, open_orders_acct);
        pt.add_account(target_orders, target_orders_acct);
        pt.add_account(market, market_acct);
        pt.add_account(market_coin_vault, market_coin_vault_acct);
        pt.add_account(market_pc_vault, market_pc_vault_acct);
        pt.add_account(event_queue, event_queue_acct);
        pt.add_account(bids, bids_acct);
        pt.add_account(asks, asks_acct);
        pt.add_account(vault_signer, vault_signer_acct);

        // Forged: salvor lamports (fees + rents).
        pt.add_account(
            salvor.pubkey(),
            Account {
                lamports: 100 * LAMPORTS_PER_SOL,
                data: vec![],
                owner: system_program::ID,
                executable: false,
                rent_epoch: u64::MAX,
            },
        );
        // Forged: salvor's LP holdings (real holders can't be asked to sign).
        pt.add_account(
            salvor_lp_ata,
            forged_token_account(&lp_mint, &salvor.pubkey(), lp_burn_plan),
        );
        // Forged: eligibility cert PDA — serialised with GraveScanner's own
        // type, so any cert layout drift breaks this harness loudly.
        let cert = EligibilityCert {
            amm_program_id: amm_program,
            pool_address: pool,
            writer: salvor.pubkey(),
            anchor_epoch: 0,
            cert_epoch: 0,
            issued_at: cert_expires_at - 3600,
            expires_at: cert_expires_at,
            criteria_bitmap: 0x3F,
            reissue_generation: 1,
            bump: cert_bump, // Anchor re-derives the PDA from this field
            _reserved: [0u8; 56],
        };
        let mut cert_data = Vec::new();
        cert.try_serialize(&mut cert_data).unwrap();
        pt.add_account(
            cert_pda,
            Account {
                lamports: Rent::default().minimum_balance(cert_data.len()),
                data: cert_data,
                owner: scanner_id(),
                executable: false,
                rent_epoch: u64::MAX,
            },
        );
        for (addr, account) in extra {
            pt.add_account(addr, account);
        }

        Some((
            Self {
                pt: Some(pt),
                _ctx: None,
                pool,
                amm_program,
                coin_vault,
                pc_vault,
                lp_mint,
                pc_mint,
                open_orders,
                target_orders,
                market,
                market_program,
                market_coin_vault,
                market_pc_vault,
                vault_signer: pk(parsed["vaultSigner"].as_str().unwrap()),
                event_queue,
                bids,
                asks,
                coin_reserve,
                pc_reserve,
                lp_supply,
                amm_lp_amount,
                lp_burn_plan,
                salvor,
                cert_pda,
                protocol_config,
                vault_authority,
                pool_registry,
                salvage_receipt,
                lp_holder_pool_vault,
                protocol_treasury,
                vault_sol_holding,
                vault_base_ata,
                vault_memecoin_ata,
                salvor_lp_ata,
                pnl_status,
                target_orders_file_bytes,
            },
            fixture_delta,
        ))
    }

    /// The 13 pool-derived remaining accounts in vault CPI order
    /// (index 0 amm_authority = the canonical authority PDA; the two
    /// padding slots are supplied by the vault itself).
    fn remaining_default(&self) -> Vec<Pubkey> {
        vec![
            RAYDIUM_V4_AMM_AUTHORITY,
            self.open_orders,
            self.target_orders,
            self.coin_vault,
            self.pc_vault,
            self.market_program,
            self.market,
            self.market_coin_vault,
            self.market_pc_vault,
            self.vault_signer,
            self.event_queue,
            self.bids,
            self.asks,
        ]
    }

    /// Writability for `remaining_default()`: only the amm target orders and
    /// the two amm vaults are mutated by the real withdraw.
    fn remaining_writable_default() -> Vec<bool> {
        // Writability mirrors live mainnet withdraw traffic.
        vec![
            false, // amm_authority
            true,  // open_orders
            true,  // target_orders
            true,  // coin_vault
            true,  // pc_vault
            false, // market_program
            true,  // market
            true,  // market_coin_vault
            true,  // market_pc_vault
            false, // market_vault_signer
            true,  // event_queue
            true,  // bids
            true,  // asks
        ]
    }
}

// =====================================================================
// Instruction builders (raw Anchor wire format — no generated client)
// =====================================================================

/// Anchor global instruction discriminator = sha256("global:<name>")[..8].
fn anchor_disc(name: &str) -> [u8; 8] {
    let h = solana_sdk::hash::hash(format!("global:{name}").as_bytes()).to_bytes();
    [h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]
}

fn initialize_ix(h: &ForkHarness, payer: &Pubkey) -> Instruction {
    let mut data = anchor_disc("initialize").to_vec();
    data.extend_from_slice(payer.as_ref()); // authority
    data.extend_from_slice(&0u16.to_le_bytes()); // lp_holder_share_bps (0 = 40%)
    data.extend_from_slice(&0u16.to_le_bytes()); // salvor_share_bps (0 = 40%)
    data.extend_from_slice(&0u16.to_le_bytes()); // protocol_share_bps (0 = 20%)
    data.extend_from_slice(&0u64.to_le_bytes()); // priority fee ceiling (0 = default)
    data.extend_from_slice(&0u16.to_le_bytes()); // max slippage bps (0 = default)
                                                 // Dust threshold = u64::MAX isolates the Raydium V4 withdrawal leg: the
                                                 // memecoin side always stays below dust, so the Jupiter swap is skipped
                                                 // (the conversion pipeline is Phase 3's scope).
    data.extend_from_slice(&u64::MAX.to_le_bytes());
    data.extend_from_slice(&0i64.to_le_bytes()); // timelock (0 = default)
    Instruction::new_with_bytes(
        vault_id(),
        &data,
        vec![
            AccountMeta::new(h.protocol_config, false),
            AccountMeta::new(h.salvor.pubkey(), true),
            AccountMeta::new_readonly(system_program::ID, false),
            AccountMeta::new(h.protocol_treasury, false),
        ],
    )
}

struct SalvageOpts {
    lp_amount: u64,
    pool_account: Pubkey,
    amm_program_override: Option<Pubkey>,
    remaining: Vec<Pubkey>,
    remaining_writable: Vec<bool>,
}

fn salvage_ix(h: &ForkHarness, opts: &SalvageOpts, snapshot_msg: &[u8; 192]) -> Instruction {
    let mut data = anchor_disc("salvage_pool").to_vec();
    data.extend_from_slice(h.amm_program.as_ref());
    data.extend_from_slice(h.pool.as_ref());
    data.extend_from_slice(&[7u8; 32]); // lp_snapshot_merkle_root (placeholder value)
    data.extend_from_slice(&h.lp_supply.to_le_bytes()); // lp_total_supply_at_snapshot
    data.extend_from_slice(&0u64.to_le_bytes()); // min_quote_output_lamports (swap leg skipped)
    data.extend_from_slice(&opts.lp_amount.to_le_bytes());
    data.extend_from_slice(snapshot_msg); // P1.3: fixed offset 128..320
    data.extend_from_slice(&0u32.to_le_bytes()); // jupiter_route_data: len 0
    data.push(0); // max_slippage_bps_override: None
    data.push(0); // jupiter_route_accounts_len: 0

    let mut metas = vec![
        AccountMeta::new_readonly(h.protocol_config, false),
        AccountMeta::new_readonly(h.cert_pda, false),
        AccountMeta::new(h.pool_registry, false),
        AccountMeta::new(h.salvage_receipt, false),
        AccountMeta::new(h.lp_holder_pool_vault, false),
        AccountMeta::new(h.protocol_treasury, false),
        AccountMeta::new(h.salvor.pubkey(), true),
        AccountMeta::new(opts.pool_account, false),
        AccountMeta::new_readonly(opts.amm_program_override.unwrap_or(h.amm_program), false),
        AccountMeta::new_readonly(grave_vault::constants::JUPITER_V6_PROGRAM_ID, false),
        AccountMeta::new(h.vault_authority, false),
        AccountMeta::new(h.vault_sol_holding, false),
        AccountMeta::new(h.salvor_lp_ata, false),
        AccountMeta::new(h.vault_base_ata, false),
        AccountMeta::new(h.vault_memecoin_ata, false),
        AccountMeta::new(h.lp_mint, false),
        AccountMeta::new_readonly(h.pc_mint, false),
        AccountMeta::new_readonly(WSOL_MINT, false),
        AccountMeta::new_readonly(spl_token_id(), false),
        AccountMeta::new_readonly(spl_ata_id(), false),
        AccountMeta::new_readonly(system_program::ID, false),
        AccountMeta::new_readonly(instructions_sysvar::id(), false),
        AccountMeta::new_readonly(slot_hashes_sysvar::id(), false),
    ];
    for (k, w) in opts.remaining.iter().zip(&opts.remaining_writable) {
        metas.push(if *w {
            AccountMeta::new(*k, false)
        } else {
            AccountMeta::new_readonly(*k, false)
        });
    }
    Instruction::new_with_bytes(vault_id(), &data, metas)
}

/// Sign a live `GY_SNAP1` snapshot attestation against the VM's current
/// `SlotHashes` sysvar and submit `[ed25519_verify_ix, salvage_ix]`.
async fn send_salvage(
    client: &mut BanksClient,
    h: &ForkHarness,
    opts: &SalvageOpts,
) -> Result<(), BanksClientError> {
    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(client).await;
    let msg = snap_support::snapshot_msg(
        &h.amm_program,
        &h.pool,
        &h.lp_mint,
        &[7u8; 32],
        h.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );
    let snap_ix = snap_support::snapshot_attestation_ix(&h.salvor, &msg, 1);
    let ix = salvage_ix(h, opts, &msg);
    send(client, &h.salvor, &[snap_ix, ix]).await
}

fn default_salvage_opts(h: &ForkHarness, lp_amount: u64) -> SalvageOpts {
    SalvageOpts {
        lp_amount,
        pool_account: h.pool,
        amm_program_override: None,
        remaining: h.remaining_default(),
        remaining_writable: ForkHarness::remaining_writable_default(),
    }
}

// =====================================================================
// Execution + assertion helpers
// =====================================================================

/// P125-02: the captured Mainnet state is injected UNTOUCHED. When it
/// exhibits the stale-PNL transient, V4-level behavior tests cannot run
/// honestly against rewritten bytes (silent normalization is forbidden),
/// so they skip LOUDLY in BOTH workflows — an environmental condition of
/// the captured snapshot, not a harness defect. The stale condition
/// itself is exercised by the dedicated tests below
/// (untouched_stale_mainnet_state_surfaces_calc_pnl_error_37 /
/// post_settlement_withdraw_succeeds_and_rewrites_only_calc_pnl).
fn skip_when_stale(h: &ForkHarness, ctx: &str) -> bool {
    if let V4StalePnlStatus::Stale {
        current_k,
        recorded_k,
    } = h.pnl_status
    {
        eprintln!(
            "SKIP: {ctx} — the captured Mainnet snapshot exhibits the stale Raydium v4 pnl mark \
             (vault K {current_k} < recorded calc_pnl K {recorded_k}): the real withdraw would revert \
             with CalcPnlError 37. P125-02 forbids silently normalizing the fixture; the condition \
             itself is exercised by the dedicated untouched-state and post-settlement tests."
        );
        return true;
    }
    false
}

async fn acct(client: &mut BanksClient, k: &Pubkey) -> Account {
    client
        .get_account(*k)
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("account {k} missing"))
}

/// A closed token account is deleted from the state entirely (zero lamports).
async fn expect_closed(client: &mut BanksClient, k: &Pubkey, ctx: &str) {
    let a = client.get_account(*k).await.unwrap();
    assert!(
        a.is_none()
            || (a.as_ref().unwrap().lamports == 0
                && a.as_ref().unwrap().owner == system_program::ID
                && a.as_ref().unwrap().data.is_empty()),
        "{ctx}: expected {k} to be closed/deleted"
    );
}

async fn send(
    client: &mut BanksClient,
    payer: &Keypair,
    ixs: &[Instruction],
) -> Result<(), BanksClientError> {
    let blockhash = client.get_latest_blockhash().await.unwrap();
    let tx = Transaction::new_signed_with_payer(ixs, Some(&payer.pubkey()), &[payer], blockhash);
    client.process_transaction(tx).await
}

fn expect_custom(err: BanksClientError, want: u32, ctx: &str) {
    match err {
        BanksClientError::TransactionError(TransactionError::InstructionError(
            _,
            InstructionError::Custom(code),
        )) => assert_eq!(code, want, "{ctx}: expected custom {want}, got {code}"),
        other => panic!("{ctx}: expected custom error {want}, got {other:?}"),
    }
}

/// Boots the genesis + runs `initialize` + sets `min_lp_burn_bps = 1`
/// (0.01%) to match this suite's 1-bp fixture burn plan; warps 1 slot so
/// `SlotHashes` holds a positive slot. Returns the client for salvage.
async fn setup(mut h: ForkHarness) -> (BanksClient, ForkHarness) {
    let payer = h.salvor.pubkey();
    let init_ix = initialize_ix(&h, &payer);
    let mut ctx = h.pt.take().unwrap().start_with_context().await;
    let slot = snap_support::read_clock_slot(&mut ctx.banks_client).await;
    ctx.warp_to_slot(slot + 1).expect("warp to usable slot");
    // Every tx (including initialize) is paid and signed by the harness
    // salvor keypair — it is the funded fee payer and the instruction's
    // only required signer.
    send(&mut ctx.banks_client, &h.salvor, &[init_ix])
        .await
        .unwrap();
    snap_support::vault_timelocked_update_min_lp_burn_bps(&mut ctx, vault_id(), 1, &h.salvor).await;
    let client = ctx.banks_client.clone();
    h._ctx = Some(ctx);
    (client, h)
}

// =====================================================================
// Tests — happy path
// =====================================================================

#[tokio::test]
async fn real_v4_withdraw_burns_lp_and_settles_40_40_20() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    // P125-02: untouched-state fidelity — when the captured snapshot
    // exhibits the stale mark, this V4-level behavior test skips loudly
    // instead of running against (forbidden) normalized bytes.
    if skip_when_stale(
        &h,
        "real_v4_withdraw_burns_lp_and_settles_40_40_20 (V4-level withdraw behavior)",
    ) {
        return;
    }
    let (mut client, h) = setup(h).await;

    // -------- P125-02 fidelity: the VM holds the byte-for-byte captured
    // target_orders — fixture loading and genesis injection never mutate
    // the captured Mainnet state.
    {
        let t = acct(&mut client, &h.target_orders).await;
        assert_eq!(
            t.data, h.target_orders_file_bytes,
            "the VM-injected target_orders must be byte-for-byte the captured Mainnet fixture (P125-02)"
        );
    }

    // -------- pre-state from the live VM (should match fixture reads)
    let supply_before = mint_supply(&acct(&mut client, &h.lp_mint).await);
    let coin_before = token_amount(&acct(&mut client, &h.coin_vault).await);
    let pc_before = token_amount(&acct(&mut client, &h.pc_vault).await);
    assert_eq!(supply_before, h.lp_supply);
    assert_eq!(coin_before, h.coin_reserve);
    assert_eq!(pc_before, h.pc_reserve);

    // DEBUG: verify injected target orders state
    {
        let t = acct(&mut client, &h.target_orders).await;
        eprintln!(
            "DEBUG target: owner={} len={} data.owner={}",
            t.owner,
            t.data.len(),
            Pubkey::from_str(&b58encode_pubkey(&t.data[0..32]))
                .ok()
                .map(|_| "decoded-ok")
                .unwrap_or("?")
        );
        eprintln!("DEBUG target owner==v4: {}", t.owner == h.amm_program);
    }

    // -------- the real salvage
    // Submit through the server's SERIALIZED processing loop (send →
    // process_transaction), not through the direct synchronous metadata
    // path: a metadata-path transaction locks accounts on the working bank
    // immediately and can collide with the not-yet-released locks of the
    // just-committed previous transaction — whose status the poll-based
    // path can observe a hair before its locks drop (AccountInUse; fork-
    // harness CI job 132656651349). The loop releases every transaction's
    // locks before it picks up the next one, so the collision cannot
    // happen here. A failed salvage is still fully diagnosable: solana-
    // program-test installs a default logger (message_processor=debug)
    // that prints all program logs to stderr, and the panic carries the
    // error payload.
    send_salvage(&mut client, &h, &default_salvage_opts(&h, h.lp_burn_plan))
        .await
        .unwrap_or_else(|e| panic!("salvage_pool against real Raydium V4 bytecode failed: {e:?}"));

    // -------- LP burn is real and exact
    let supply_after = mint_supply(&acct(&mut client, &h.lp_mint).await);
    assert_eq!(
        supply_after,
        h.lp_supply - h.lp_burn_plan,
        "LP mint supply must decrease by exactly the burned amount"
    );
    let salvor_lp_left = token_amount(&acct(&mut client, &h.salvor_lp_ata).await);
    assert_eq!(
        salvor_lp_left, 0,
        "the salvor's LP must be fully burned in place"
    );

    // -------- reserve deltas
    let coin_after = token_amount(&acct(&mut client, &h.coin_vault).await);
    let pc_after = token_amount(&acct(&mut client, &h.pc_vault).await);
    let coin_delta = h.coin_reserve - coin_after;
    let pc_delta = h.pc_reserve - pc_after;
    assert!(coin_delta > 0 && pc_delta > 0, "both sides must pay out");
    // V4's withdraw computes floor(reserve * burn / lp_amount) with a PnL
    // adjustment that can only reduce the payout — so the payout is bounded
    // above by the naive pro-rata amount and we accept a generous 50% floor
    // (mis-mapped legs would pay ~0 or the wrong mint, which the exact
    // assertions below catch).
    let coin_upper =
        (h.coin_reserve as u128 * h.lp_burn_plan as u128 / h.amm_lp_amount as u128) as u64;
    let pc_upper = (h.pc_reserve as u128 * h.lp_burn_plan as u128 / h.amm_lp_amount as u128) as u64;
    assert!(
        coin_delta <= coin_upper,
        "coin payout exceeds pro-rata upper bound"
    );
    assert!(
        pc_delta <= pc_upper,
        "pc payout exceeds pro-rata upper bound"
    );
    assert!(
        coin_delta >= coin_upper / 2,
        "coin payout implausibly small"
    );
    assert!(pc_delta >= pc_upper / 2, "pc payout implausibly small");

    // -------- base side (WSOL) lands in the vault, unwraps, and holding drains to 0 (P1.4(c))
    let base_received = coin_delta; // base_is_coin_side = true
    let memecoin_received = pc_delta;
    let rent0 = Rent::default().minimum_balance(0);
    let rent_ta = Rent::default().minimum_balance(165);
    // P1.4(c): vault_sol_holding distributes the exact 40/40/20 shares and
    // sweeps the remaining WSOL ATA rent back to `salvor`, draining cleanly
    // to 0 lamports (deleted by the runtime) with zero stranded rent.
    expect_closed(&mut client, &h.vault_sol_holding, "vault_sol_holding").await;

    // -------- 40/40/20 settlement (exact)
    let total = base_received;
    let salvor_share = (total as u128 * 4000 / 10_000) as u64;
    let lp_share = (total as u128 * 4000 / 10_000) as u64;
    let protocol_share = total - salvor_share - lp_share;
    let treasury = acct(&mut client, &h.protocol_treasury).await;
    assert_eq!(
        treasury.lamports,
        rent0 + protocol_share,
        "protocol treasury must hold pre-seeded rent0 + its remainder share"
    );
    let lp_pool = acct(&mut client, &h.lp_holder_pool_vault).await;
    assert_eq!(
        lp_pool.lamports,
        rent0 + lp_share,
        "lp_holder_pool_vault must hold its rent + the 40% LP share"
    );
    let salvor_balance = acct(&mut client, &h.salvor.pubkey()).await;
    // salvor got 40% + reclaimed WSOL ATA rent (paid LP vault rent, treasury
    // pre-seed rent, memecoin ATA rent, registry/receipt rents, and tx fees).
    assert!(
        salvor_balance.lamports > 100 * LAMPORTS_PER_SOL - (rent0 * 2 + rent_ta * 2 + 40_000),
        "salvor balance implausibly low — share or rent reclaim not received"
    );

    // -------- memecoin stays in the vault ATA (dust path skipped the swap)
    let vault_memecoin = token_amount(&acct(&mut client, &h.vault_memecoin_ata).await);
    assert_eq!(vault_memecoin, memecoin_received);

    // -------- base ATA was closed (unwrap): deleted from state entirely
    expect_closed(&mut client, &h.vault_base_ata, "vault_base_ata").await;

    // -------- PoolRegistry + SalvageReceipt (exact)
    let registry = acct(&mut client, &h.pool_registry).await;
    assert_eq!(registry.owner, vault_id());
    let receipt = acct(&mut client, &h.salvage_receipt).await;
    assert_eq!(receipt.owner, vault_id());
    // Receipt layout (borsh, after 8-byte discriminator): pool_address (32),
    // salvor (32), lp_holder_amount (8), salvor_amount (8), protocol_amount
    // (8), total_proceeds (8).
    let rd = &receipt.data;
    assert_eq!(&rd[8..40], h.pool.as_ref());
    let lp_holder_amount = read_u64(rd, 72);
    let salvor_amount = read_u64(rd, 80);
    let protocol_amount = read_u64(rd, 88);
    let total_proceeds = read_u64(rd, 96);
    assert_eq!(total_proceeds, total);
    assert_eq!(lp_holder_amount, lp_share);
    assert_eq!(salvor_amount, salvor_share);
    assert_eq!(protocol_amount, protocol_share);
}

// =====================================================================
// Tests — P125-02 dedicated stale-PNL scenarios (independently runnable)
// =====================================================================
//
// The UNTOUCHED-state failure scenario and the POST-SETTLEMENT success
// scenario are separate tests with distinct names and outputs. Neither
// one silently invokes the normalization helper: the untouched test never
// touches the builder, and the post-settlement test applies the NAMED
// `post_settlement_v4_pool_fixture` builder explicitly and asserts the
// exact delta.

#[tokio::test]
async fn untouched_stale_mainnet_state_surfaces_calc_pnl_error_37() {
    // UNTOUCHED SCENARIO: the genesis holds the byte-for-byte captured
    // Mainnet state — no normalization, anywhere. When that captured
    // state exhibits the stale PNL mark, a real withdraw MUST revert with
    // the real V4 CalcPnlError (custom 37): this is a PRODUCTION-RELEVANT
    // failure condition, deliberately observed and reported here rather
    // than rewritten away.
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;

    // Fidelity: the VM-injected target_orders are the byte-for-byte
    // captured bytes (fixture loading + injection never mutate them).
    let vm_target = acct(&mut client, &h.target_orders).await;
    assert_eq!(
        vm_target.data, h.target_orders_file_bytes,
        "P125-02: the untouched scenario must run against the byte-for-byte captured Mainnet target_orders"
    );

    match h.pnl_status {
        V4StalePnlStatus::Stale {
            current_k,
            recorded_k,
        } => {
            eprintln!(
                "UNTOUCHED-STALE SCENARIO: captured Mainnet state has vault K {current_k} < recorded \
                 calc_pnl K {recorded_k} — the production-relevant CalcPnlError-37 window. The real \
                 withdraw on this state is expected to FAIL; this failure is reported as the EXPECTED \
                 result, not rewritten away."
            );
            let err = send_salvage(&mut client, &h, &default_salvage_opts(&h, h.lp_burn_plan))
            .await
            .expect_err(
                "a real withdraw on the UNTOUCHED stale-PNL state must fail with the real V4 CalcPnlError — if this succeeds, the captured state was silently modified",
            );
            expect_custom(
                err,
                AMM_ERR_CALC_PNL,
                "untouched stale Mainnet state must surface the real V4 CalcPnlError 37 (production-relevant failure)",
            );
            eprintln!(
                "UNTOUCHED-STALE SCENARIO: observed the real V4 CalcPnlError 37 on the untouched \
                 captured state — the production-relevant failure condition is established by evidence."
            );
        }
        V4StalePnlStatus::Healthy => {
            // Honest fixture limitation: the captured snapshot was healthy
            // at capture time (K_current >= K_recorded), so the failure
            // condition is NOT present in this fixture. The failure
            // scenario cannot be established from it and is NOT fabricated.
            eprintln!(
                "SKIP: the captured Mainnet snapshot is HEALTHY at capture time (K_current >= \
                 K_recorded) — the stale-PNL failure condition is absent, so the untouched-failure \
                 scenario cannot be established from this fixture. This is a fixture limitation \
                 (reported, not fabricated); re-run when the captured snapshot exhibits the stale mark."
            );
        }
        V4StalePnlStatus::WithdrawOnly => {
            eprintln!(
                "SKIP: the captured pool is in WithdrawOnly status — V4's withdraw skips \
                 calc_take_pnl entirely, so the CalcPnlError-37 failure is unreachable on this \
                 snapshot (fixture limitation, reported not fabricated)."
            );
        }
    }
}

#[tokio::test]
async fn post_settlement_withdraw_succeeds_and_rewrites_only_calc_pnl() {
    // POST-SETTLEMENT SCENARIO (explicit, separately labelled): the NAMED
    // `post_settlement_v4_pool_fixture` builder is applied to the
    // target_orders COPY before genesis injection — a visible, documented,
    // field-scoped transformation. The untouched captured bytes stay the
    // fidelity baseline: the VM state must differ from them ONLY in the
    // calc_pnl fields, and the fixture FILE must remain byte-for-byte
    // mainnet.
    let Some((h, delta)) = ForkHarness::try_new_post_settlement(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;

    // The fixture FILE is immutable — the builder only ever rewrote the
    // in-memory copy, never the shared captured data.
    let manifest = load_manifest().expect("fixtures present (try_new_post_settlement succeeded)");
    assert_eq!(
        fixture_file_bytes(&manifest, "target_orders"),
        h.target_orders_file_bytes,
        "P125-02: the captured target_orders fixture FILE must remain byte-for-byte mainnet after the post-settlement build"
    );

    match h.pnl_status {
        V4StalePnlStatus::Stale { .. } => {
            // The builder settled the stale mark: assert the exact,
            // field-scoped delta.
            assert!(
                delta.settled,
                "a stale snapshot must be settled by the explicit builder"
            );
            assert_eq!(
                delta.changed_ranges,
                vec![
                    (
                        fork_support::V4_TARGET_CALC_PNL_X_OFF,
                        fork_support::V4_TARGET_CALC_PNL_X_OFF + 16
                    ),
                    (
                        fork_support::V4_TARGET_CALC_PNL_Y_OFF,
                        fork_support::V4_TARGET_CALC_PNL_Y_OFF + 16
                    ),
                ],
                "settlement must rewrite EXACTLY the two calc_pnl u128 fields and nothing else"
            );
            // VM state differs from the captured bytes ONLY in those ranges.
            let vm_target = acct(&mut client, &h.target_orders).await;
            assert_eq!(vm_target.data.len(), h.target_orders_file_bytes.len());
            for (i, (captured, vm_byte)) in h
                .target_orders_file_bytes
                .iter()
                .zip(vm_target.data.iter())
                .enumerate()
            {
                if captured != vm_byte {
                    assert!(
                        (fork_support::V4_TARGET_CALC_PNL_X_OFF
                            ..fork_support::V4_TARGET_CALC_PNL_X_OFF + 16)
                            .contains(&i)
                            || (fork_support::V4_TARGET_CALC_PNL_Y_OFF
                                ..fork_support::V4_TARGET_CALC_PNL_Y_OFF + 16)
                                .contains(&i),
                        "P125-02: byte {i} changed outside the calc_pnl fields — the settlement touched non-settlement state"
                    );
                }
            }
            eprintln!(
                "POST-SETTLEMENT SCENARIO: the explicit builder settled the stale mark (ranges \
                 {:?}); the withdraw below is expected to SUCCEED on the post-settlement state.",
                delta.changed_ranges
            );
        }
        _ => {
            // Healthy/WithdrawOnly snapshot: the builder is a documented
            // no-op (nothing rewritten); the withdraw succeeds on the
            // byte-for-byte untouched state.
            assert!(
                !delta.settled && delta.changed_ranges.is_empty(),
                "a healthy/withdraw-only snapshot must pass through the builder untouched"
            );
            let vm_target = acct(&mut client, &h.target_orders).await;
            assert_eq!(
                vm_target.data, h.target_orders_file_bytes,
                "with no settlement needed, the VM state must be byte-for-byte the captured fixture"
            );
            eprintln!(
                "POST-SETTLEMENT SCENARIO: the captured snapshot needed no settlement — the \
                 withdraw below runs on the byte-for-byte untouched state."
            );
        }
    }

    // The post-settlement withdraw succeeds (economics assertions mirror
    // the main happy-path test in condensed form).
    send_salvage(&mut client, &h, &default_salvage_opts(&h, h.lp_burn_plan))
        .await
        .unwrap_or_else(|e| {
            panic!("salvage_pool on the post-settlement state must succeed: {e:?}")
        });

    let supply_after = mint_supply(&acct(&mut client, &h.lp_mint).await);
    assert_eq!(
        supply_after,
        h.lp_supply - h.lp_burn_plan,
        "LP mint supply must decrease by exactly the burned amount"
    );
    let coin_after = token_amount(&acct(&mut client, &h.coin_vault).await);
    let pc_after = token_amount(&acct(&mut client, &h.pc_vault).await);
    assert!(
        h.coin_reserve > coin_after && h.pc_reserve > pc_after,
        "both sides must pay out"
    );
}

#[tokio::test]
async fn synthetic_stale_pnl_fixture_reverts_real_v4_withdraw_with_calc_pnl_error_37() {
    // DETERMINISTIC STALE-PNL EVIDENCE (review follow-up to P125-02).
    //
    // `untouched_stale_mainnet_state_surfaces_calc_pnl_error_37` can only
    // observe the real V4 failure when the CAPTURED Mainnet snapshot
    // happens to exhibit the stale mark; a healthy capture reports a
    // fixture limitation instead. THIS test establishes the failure
    // condition DETERMINISTICALLY: the NAMED
    // `synthetic_stale_v4_pool_fixture` builder constructs a verified
    // stale mark (recorded K strictly above the current vault K) in an
    // ISOLATED in-memory copy of target_orders, and the REAL V4 withdraw
    // path — the real deployed Amm bytecode inside the VM — is then
    // exercised against that state and MUST revert with the real
    // CalcPnlError (custom 37).
    //
    // Isolation contracts: the captured fixture FILES stay byte-for-byte
    // mainnet; the VM state differs from the captured bytes ONLY in the
    // two calc_pnl fields; the untouched Mainnet fixture and the
    // post-settlement scenario remain their own separate tests.
    let Some((h, delta)) = ForkHarness::try_new_synthetic_stale(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };

    // ---- WithdrawOnly capture: V4's withdraw skips calc_take_pnl entirely,
    // so no calc_pnl rewrite can deterministically fail the withdraw. Report
    // the fixture limitation loudly (never fabricate) and leave.
    if delta.withdraw_only {
        eprintln!(
            "SKIP: the captured pool is in WithdrawOnly status — V4's withdraw skips \
             calc_take_pnl entirely, so the CalcPnlError-37 failure is unreachable on this \
             snapshot regardless of the calc_pnl mark (fixture limitation, reported not \
             fabricated)."
        );
        return;
    }

    // ---- the builder established the stale condition.
    assert!(
        delta.forced_stale,
        "the synthetic-stale builder must establish a verified stale mark"
    );
    assert!(
        delta.recorded_k > delta.current_k,
        "the synthetic mark must record K {} strictly above the current vault K {}",
        delta.recorded_k,
        delta.current_k
    );
    assert_eq!(
        delta.changed_ranges,
        vec![
            (
                fork_support::V4_TARGET_CALC_PNL_X_OFF,
                fork_support::V4_TARGET_CALC_PNL_X_OFF + 16
            ),
            (
                fork_support::V4_TARGET_CALC_PNL_Y_OFF,
                fork_support::V4_TARGET_CALC_PNL_Y_OFF + 16
            ),
        ],
        "the synthetic-stale construction must rewrite EXACTLY the two calc_pnl u128 fields and nothing else"
    );

    let (mut client, h) = setup(h).await;

    // ---- fixture FILE stays byte-for-byte mainnet (in-memory isolation).
    let manifest = load_manifest().expect("fixtures present (try_new_synthetic_stale succeeded)");
    assert_eq!(
        fixture_file_bytes(&manifest, "target_orders"),
        h.target_orders_file_bytes,
        "the captured target_orders fixture FILE must remain byte-for-byte mainnet after the synthetic-stale build"
    );

    // ---- VM state differs from the captured bytes ONLY in the calc_pnl
    // fields (the synthetic construction is field-scoped, asserted on the
    // state the VM actually holds).
    let vm_target = acct(&mut client, &h.target_orders).await;
    assert_eq!(vm_target.data.len(), h.target_orders_file_bytes.len());
    for (i, (captured, vm_byte)) in h
        .target_orders_file_bytes
        .iter()
        .zip(vm_target.data.iter())
        .enumerate()
    {
        if captured != vm_byte {
            assert!(
                (fork_support::V4_TARGET_CALC_PNL_X_OFF
                    ..fork_support::V4_TARGET_CALC_PNL_X_OFF + 16)
                    .contains(&i)
                    || (fork_support::V4_TARGET_CALC_PNL_Y_OFF
                        ..fork_support::V4_TARGET_CALC_PNL_Y_OFF + 16)
                        .contains(&i),
                "the synthetic-stale construction changed byte {i} outside the calc_pnl fields"
            );
        }
    }

    // ---- the VM state is STALE, re-diagnosed from the live VM accounts:
    // pool + vaults + target_orders as the VM holds them must satisfy the
    // exact V4 CalcPnlError condition (recorded K strictly above current K).
    let vm_pool = acct(&mut client, &h.pool).await;
    let vm_coin_vault = acct(&mut client, &h.coin_vault).await;
    let vm_pc_vault = acct(&mut client, &h.pc_vault).await;
    match stale_v4_pnl_mark_status(&vm_pool, &vm_target, &vm_coin_vault, &vm_pc_vault) {
        V4StalePnlStatus::Stale {
            current_k,
            recorded_k,
        } => {
            assert_eq!(
                current_k, delta.current_k,
                "the VM's current vault K must match the builder's evaluation"
            );
            assert_eq!(
                recorded_k, delta.recorded_k,
                "the VM's recorded mark K must match the builder's rewritten mark"
            );
            eprintln!(
                "SYNTHETIC-STALE SCENARIO: the VM holds a verified stale mark (recorded K \
                 {recorded_k} > current vault K {current_k}) — the real withdraw below is \
                 expected to FAIL with the real V4 CalcPnlError 37."
            );
        }
        other => panic!(
            "the VM-injected state must diagnose as Stale, got {other:?} — the synthetic-stale construction did not reach the VM"
        ),
    }

    // ---- the REAL withdraw on the VM's stale state reverts with the REAL
    // V4 CalcPnlError 37: deterministic production-relevant failure
    // evidence, established by construction instead of by capture luck.
    let err = send_salvage(&mut client, &h, &default_salvage_opts(&h, h.lp_burn_plan))
    .await
    .expect_err(
        "a real withdraw on the SYNTHETIC stale-PNL state must revert with the real V4 CalcPnlError 37 — if this succeeds, the stale mark did not reach the VM",
    );
    expect_custom(
        err,
        AMM_ERR_CALC_PNL,
        "the synthetic stale state must surface the real V4 CalcPnlError 37 (deterministic production-relevant failure evidence)",
    );
    eprintln!(
        "SYNTHETIC-STALE SCENARIO: the real V4 withdraw on the constructed stale state reverted \
         with CalcPnlError 37 — deterministic failure-path evidence established."
    );
}

// =====================================================================
// Tests — adversarial matrix
// =====================================================================

#[tokio::test]
async fn wrong_amm_program_rejected_by_vault_preflight() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    // A real, executable program account that is NOT the pool's owner.
    let mut opts = default_salvage_opts(&h, h.lp_burn_plan);
    opts.amm_program_override = Some(h.market_program);
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "amm_program != pool.owner must fail pre-flight",
    );
}

#[tokio::test]
async fn scrambled_open_orders_vs_target_rejected_by_real_v4() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    if skip_when_stale(
        &h,
        "scrambled_open_orders_vs_target_rejected_by_real_v4 (V4-level rejection code)",
    ) {
        return;
    }
    let (mut client, h) = setup(h).await;
    let mut remaining = h.remaining_default();
    remaining.swap(1, 2); // open_orders <-> target_orders
    let mut opts = default_salvage_opts(&h, h.lp_burn_plan);
    opts.remaining = remaining;
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    // Raw deployed-AMM code: 25 = AmmError::InvalidTargetAccountOwner (the
    // serum-owned open orders account lands in the target-orders slot).
    expect_custom(
        err,
        25,
        "real V4 must reject a scrambled open_orders/target_orders submission",
    );
}

#[tokio::test]
async fn scrambled_coin_vs_pc_vaults_rejected_by_real_v4() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    if skip_when_stale(
        &h,
        "scrambled_coin_vs_pc_vaults_rejected_by_real_v4 (V4-level rejection code)",
    ) {
        return;
    }
    let (mut client, h) = setup(h).await;
    let mut remaining = h.remaining_default();
    remaining.swap(3, 4); // amm coin vault <-> amm pc vault
    let mut opts = default_salvage_opts(&h, h.lp_burn_plan);
    opts.remaining = remaining;
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    // Raw deployed-AMM code: 4 = AmmError::InvalidCoinVault.
    expect_custom(
        err,
        4,
        "real V4 must reject swapped coin/pc vaults (InvalidCoinVault)",
    );
}

#[tokio::test]
async fn unbound_pool_account_rejected_by_preflight() {
    // A 752-byte account owned by the real V4 program but NOT the pool the
    // cert binds to — the vault must refuse before any CPI.
    let fake_pool = Pubkey::new_unique();
    let mut fake_data = vec![0u8; 752];
    fake_data[0..8].copy_from_slice(&6u64.to_le_bytes()); // status = SwapOnly
    let fake_acct = Account {
        lamports: Rent::default().minimum_balance(752),
        data: fake_data,
        owner: RAYDIUM_V4_PROGRAM_ID,
        executable: false,
        rent_epoch: u64::MAX,
    };
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![(fake_pool, fake_acct)]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    let mut opts = default_salvage_opts(&h, h.lp_burn_plan);
    opts.pool_account = fake_pool;
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "unbound pool account must fail pre-flight",
    );
}

#[tokio::test]
async fn insufficient_lp_rejected_by_token_program() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    let opts = default_salvage_opts(&h, h.lp_burn_plan + 1); // one more than owned
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        AMM_ERR_INSUFFICIENT_FUNDS,
        "SPL token program must reject the over-transfer",
    );
}

#[tokio::test]
async fn zero_lp_rejected_by_preflight() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    let opts = default_salvage_opts(&h, 0);
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "zero LP amount must fail pre-flight",
    );
}

#[tokio::test]
async fn extra_remaining_accounts_rejected_by_preflight() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    let mut remaining = h.remaining_default();
    remaining.push(Pubkey::new_unique()); // malicious tail account
    let mut opts = default_salvage_opts(&h, h.lp_burn_plan);
    opts.remaining = remaining;
    opts.remaining_writable.push(false);
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "extra remaining accounts must fail the count check",
    );
}

#[tokio::test]
async fn fake_target_orders_rejected_by_real_v4() {
    let Some(h) = ForkHarness::try_new(TS_VALID_UNTIL_2100, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    let mut remaining = h.remaining_default();
    remaining[2] = Pubkey::new_unique(); // not the pool's target orders
    let mut opts = default_salvage_opts(&h, h.lp_burn_plan);
    opts.remaining = remaining;
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        25,
        "real V4 must reject a forged target_orders account",
    );
}

#[tokio::test]
async fn expired_cert_rejected_by_vault() {
    let Some(h) = ForkHarness::try_new(TS_LONG_PAST, vec![]) else {
        skip_or_fail!(
            "required fork fixtures missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, h) = setup(h).await;
    let opts = default_salvage_opts(&h, h.lp_burn_plan);
    let err = send_salvage(&mut client, &h, &opts).await.unwrap_err();
    expect_custom(
        err,
        ERR_ELIGIBILITY_CERT_EXPIRED,
        "expired cert must be rejected (7002)",
    );
}
