// SPDX-License-Identifier: Apache-2.0
//
// Phase 3 fork harness (roadmap Phase 3, checklist CPI-010 / SLIP-001 /
// the route-destination integrity gap tracked alongside them).
//
// Executes the REAL GraveVault `salvage_pool` instruction — withdraw leg AND
// Jupiter conversion leg — against the REAL mainnet Raydium V4 / OpenBook /
// SPL-token bytecode inside an in-process Solana VM (`solana-program-test`),
// seeded with byte-for-byte mainnet state of TWO real pools:
//
//   pool 1  58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2  SOL/USDC
//           (coin = WSOL — the canonical base_is_coin_side = true shape)
//   pool 2  AVs9TA4nWDzfPJE9gGVNJMVhcQy3V9PGazuz33BfG2RA  RAY/WSOL
//           (pc = WSOL — the INVERTED orientation, CPI-010's false path)
//
// The Jupiter aggregator is exercised through `jupiter_v6_stub`, a
// TEST-ONLY program deployed at the pinned Jupiter v6 program id inside the
// VM. The vault treats Jupiter as an opaque program (route data + accounts
// forwarded verbatim, no route-plan parsing), so the harness contract only
// needs a callee at the pinned id that performs a REAL swap and can fail
// deterministically. The stub CPIs a genuine Raydium V4 `swapBaseIn`
// against the same byte-for-byte mainnet pool state as the withdraw leg —
// see the stub's header for the full rationale. Nothing about the vault
// assumes or depends on the stub's internals; every defense proven here
// (route vetting, slippage ceiling, swap-leg floor) guards against an
// ARBITRARY callee, which is strictly stronger than guarding against one
// known program.
//
// The harness forges exactly four things (documented shortcuts):
//   1. the EligibilityCert PDA (serialised with GraveScanner's own type),
//   2. the salvor's LP token account balance,
//   3. the salvor's lamports,
//   4. the Jupiter stand-in program itself (see above).
//
// What this PROVES (the acceptance bar for Phase 3):
//   - the full pipeline LP -> Raydium withdraw -> memecoin -> Jupiter ->
//     WSOL -> SOL unwrap -> 40/40/20 executes end-to-end in ONE transaction
//     for BOTH pool orientations,
//   - the submitted floor cannot be lossier than the pool-implied
//     conversion minus the protocol cap (SLIP-001: config.max_slippage_bps,
//     HARD_MAX_SLIPPAGE_BPS and max_slippage_bps_override are now READ),
//   - a route referencing vault custody accounts is rejected, the vault's
//     WSOL destination must be present, a hijacked route destination cannot
//     deliver (N1),
//   - bad route data and failed aggregator transactions revert atomically,
//   - orientation is derived from the pool's own bytes: no-WSOL pools
//     revert UnsupportedBaseToken BEFORE any CPI, and mis-declared
//     memecoin/LP mints are bound to the pool's bytes.
//
// Fixtures via `scripts/fetch_v4_fork_fixtures.mjs` (gitignored; tests SKIP
// without them). `grave_vault.so` and `jupiter_v6_stub.so` must be in
// tests/fixtures (scripts/build_fork_harness.sh builds both).

// solana-sdk 3.0 removed the `system_program` facade module entirely
// (agave split-crate era); its address now comes from solana-sdk-ids.
// `bpf_loader` remains on the facade but deprecated — hence the allow.
#![allow(deprecated)] // bpf_loader facade re-export

use std::str::FromStr;

use anchor_lang::AccountSerialize;
use grave_scanner::state::EligibilityCert;
use grave_vault::constants::{
    JUPITER_V6_PROGRAM_ID, RAYDIUM_V4_AMM_AUTHORITY, RAYDIUM_V4_PROGRAM_ID, VAULT_AUTHORITY_SEED,
    WSOL_MINT,
};
use serde_json::Value;
use solana_program_test::{BanksClient, BanksClientError, ProgramTest, ProgramTestContext};
use solana_sdk::{
    account::Account,
    hash::hash,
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
use fork_support::{fixtures_dir, load_manifest, post_settlement_v4_pool_fixture};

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

// Error codes asserted by the tests (grave-vault errors.rs).
const ERR_SLIPPAGE_EXCEEDED: u32 = 7007;
const ERR_PREFLIGHT_FAILED: u32 = 7013;
const ERR_UNSUPPORTED_BASE_TOKEN: u32 = 7019;

// Anchored timestamps: genesis clock is "now", so certs expiring in 2100 are
// valid regardless of test time.
const TS_VALID_UNTIL_2100: i64 = 4_102_444_800;

// AmmInfo offset of `lp_amount` (the pool's tracked LP balance).
const AMM_LP_AMOUNT_OFF: usize = 720;
// SPL token account amount offset (165-byte classic token account).
const TA_AMOUNT: usize = 64;
// SPL mint supply offset.
const MINT_SUPPLY: usize = 36;

// Effective slippage cap used by the harness when computing floors: the
// protocol default (config.max_slippage_bps = 300 bps via initialize's
// 0-means-default), below the 1_000 bps hard ceiling.
const HARNESS_CAP_BPS: u128 = 300;
const BPS_DEN: u128 = 10_000;

// =====================================================================
// Fixture loading (shared plumbing in common/fork_support.rs)
// =====================================================================

fn pk(s: &str) -> Pubkey {
    Pubkey::from_str(s).unwrap()
}

/// Real mainnet account from a manifest section: (pubkey, Account).
fn load_real_account(section: &Value, name: &str) -> (Pubkey, Account) {
    let entry = &section[name];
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

/// Minimal 82-byte SPL mint account (no mint authority, zero supply).
fn forged_mint(decimals: u8) -> Account {
    let mut data = vec![0u8; 82];
    data[44] = decimals;
    data[45] = 1; // is_initialized — required by the SPL unpack
    Account {
        lamports: Rent::default().minimum_balance(82),
        data,
        owner: spl_token_id(),
        executable: false,
        rent_epoch: u64::MAX,
    }
}

// =====================================================================
// Pool environment
// =====================================================================

struct PoolEnv {
    // Real mainnet pubkeys.
    pool: Pubkey,
    coin_vault: Pubkey,
    pc_vault: Pubkey,
    lp_mint: Pubkey,
    memecoin_mint: Pubkey,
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
    // Real mainnet numbers (from fixture bytes / manifest parse).
    coin_reserve: u64,
    pc_reserve: u64,
    lp_supply: u64,
    lp_burn_plan: u64,
    // Pro-rata upper bounds on the withdraw payout (V4's PnL adjustment can
    // only reduce; the dry-run below produces the exact values).
    base_is_coin_side: bool,
    // Derived / forged identities.
    salvor: Pubkey,
    cert_pda: Pubkey,
    cert_bump: u8,
    vault_authority: Pubkey,
    pool_registry: Pubkey,
    salvage_receipt: Pubkey,
    lp_holder_pool_vault: Pubkey,
    protocol_treasury: Pubkey,
    vault_sol_holding: Pubkey,
    vault_base_ata: Pubkey,
    vault_memecoin_ata: Pubkey,
    salvor_lp_ata: Pubkey,
}

impl PoolEnv {
    /// Load one pool's fixtures. `section` is the manifest root (pool 1) or
    /// the `orientation_pool` object (pool 2).
    fn load(section: &Value, salvor: &Keypair) -> Self {
        let accounts = &section["accounts"];
        let (pool, pool_acct) = load_real_account(accounts, "pool");
        let (coin_vault, coin_vault_acct) = load_real_account(accounts, "coin_vault");
        let (pc_vault, pc_vault_acct) = load_real_account(accounts, "pc_vault");
        let (lp_mint, lp_mint_acct) = load_real_account(accounts, "lp_mint");
        let (coin_mint, _) = load_real_account(accounts, "coin_mint");
        let (pc_mint, _) = load_real_account(accounts, "pc_mint");
        let (open_orders, _) = load_real_account(accounts, "open_orders");
        let (target_orders, _) = load_real_account(accounts, "target_orders");
        let (market, _) = load_real_account(accounts, "market");
        let (market_coin_vault, _) = load_real_account(accounts, "market_coin_vault");
        let (market_pc_vault, _) = load_real_account(accounts, "market_pc_vault");
        let (event_queue, _) = load_real_account(accounts, "event_queue");
        let (bids, _) = load_real_account(accounts, "bids");
        let (asks, _) = load_real_account(accounts, "asks");
        let (vault_signer, _) = load_real_account(accounts, "vault_signer");
        let market_program = pk(section["market_program"].as_str().unwrap());

        let base_is_coin_side = section["base_is_coin_side"].as_bool().unwrap();
        // v1.0 fixture invariant: exactly one side is WSOL.
        if base_is_coin_side {
            assert_eq!(coin_mint, WSOL_MINT);
        } else {
            assert_eq!(pc_mint, WSOL_MINT);
        }
        let memecoin_mint = if base_is_coin_side {
            pc_mint
        } else {
            coin_mint
        };

        let coin_reserve = token_amount(&coin_vault_acct);
        let pc_reserve = token_amount(&pc_vault_acct);
        let lp_supply = mint_supply(&lp_mint_acct);
        let amm_lp_amount = read_u64(&pool_acct.data, AMM_LP_AMOUNT_OFF);
        let lp_burn_plan = lp_supply.div_ceil(10_000);
        assert!(lp_burn_plan < amm_lp_amount);

        let ata = |wallet: &Pubkey, mint: &Pubkey| {
            Pubkey::find_program_address(
                &[wallet.as_ref(), spl_token_id().as_ref(), mint.as_ref()],
                &spl_ata_id(),
            )
            .0
        };
        let vault_authority = Pubkey::find_program_address(&[VAULT_AUTHORITY_SEED], &vault_id()).0;
        let (cert_pda, cert_bump) = Pubkey::find_program_address(
            &[
                b"eligibility_cert",
                RAYDIUM_V4_PROGRAM_ID.as_ref(),
                pool.as_ref(),
            ],
            &scanner_id(),
        );

        Self {
            pool,
            coin_vault,
            pc_vault,
            lp_mint,
            memecoin_mint,
            open_orders,
            target_orders,
            market,
            market_program,
            market_coin_vault,
            market_pc_vault,
            vault_signer,
            event_queue,
            bids,
            asks,
            coin_reserve,
            pc_reserve,
            lp_supply,
            lp_burn_plan,
            base_is_coin_side,
            salvor: salvor.pubkey(),
            cert_pda,
            cert_bump,
            vault_authority,
            pool_registry: Pubkey::find_program_address(
                &[b"pool_registry", pool.as_ref()],
                &vault_id(),
            )
            .0,
            salvage_receipt: Pubkey::find_program_address(
                &[b"salvage_receipt", pool.as_ref()],
                &vault_id(),
            )
            .0,
            lp_holder_pool_vault: Pubkey::find_program_address(
                &[b"lp_holder_pool", pool.as_ref()],
                &vault_id(),
            )
            .0,
            protocol_treasury: Pubkey::find_program_address(&[b"protocol_treasury"], &vault_id()).0,
            vault_sol_holding: Pubkey::find_program_address(
                &[b"vault_sol_holding", pool.as_ref()],
                &vault_id(),
            )
            .0,
            vault_base_ata: ata(&vault_authority, &WSOL_MINT),
            vault_memecoin_ata: ata(&vault_authority, &memecoin_mint),
            salvor_lp_ata: ata(&salvor.pubkey(), &lp_mint),
        }
    }

    /// The 13 pool-derived remaining accounts in vault CPI order.
    fn remaining(&self) -> Vec<Pubkey> {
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

    fn remaining_writable(&self) -> Vec<bool> {
        vec![
            false, true, true, true, true, false, true, true, true, false, true, true, true,
        ]
    }
}

// =====================================================================
// Genesis
// =====================================================================

const POOL_ACCOUNTS: [&str; 15] = [
    "pool",
    "coin_vault",
    "pc_vault",
    "lp_mint",
    "coin_mint",
    "pc_mint",
    "open_orders",
    "target_orders",
    "market",
    "market_coin_vault",
    "market_pc_vault",
    "event_queue",
    "bids",
    "asks",
    "vault_signer",
];

/// Serialise the forged cert PDA + salvor LP balance for one pool.
fn add_forged_pool_side(pt: &mut ProgramTest, env: &PoolEnv, salvor: &Keypair) {
    let cert = EligibilityCert {
        amm_program_id: RAYDIUM_V4_PROGRAM_ID,
        pool_address: env.pool,
        writer: salvor.pubkey(),
        anchor_epoch: 0,
        cert_epoch: 0,
        issued_at: TS_VALID_UNTIL_2100 - 3600,
        expires_at: TS_VALID_UNTIL_2100,
        criteria_bitmap: 0x3F,
        reissue_generation: 1,
        bump: env.cert_bump, // Anchor re-derives the PDA from this field
        _reserved: [0u8; 56],
    };
    let mut cert_data = Vec::new();
    cert.try_serialize(&mut cert_data).unwrap();
    pt.add_account(
        env.cert_pda,
        Account {
            lamports: Rent::default().minimum_balance(cert_data.len()),
            data: cert_data,
            owner: scanner_id(),
            executable: false,
            rent_epoch: u64::MAX,
        },
    );
    pt.add_account(
        env.salvor_lp_ata,
        forged_token_account(&env.lp_mint, &salvor.pubkey(), env.lp_burn_plan),
    );
}

struct Boot {
    pt: Option<ProgramTest>,
    _ctx: Option<ProgramTestContext>,
    env1: PoolEnv,
    env2: Option<PoolEnv>,
    salvor: Keypair,
    /// `u64::MAX` = conversion leg skipped (dry-run mode); `0` = protocol
    /// default (666_666) — swap leg active.
    dust: u64,
}

/// Bootstraps the VM with BOTH fixture pools' real state, the vault, the
/// real AMM / market / token ELFs and the Jupiter stand-in. Returns None
/// (SKIP) when required fixtures are absent.
fn build_genesis(dust: u64, extra: Vec<(Pubkey, Account)>) -> Option<Boot> {
    build_genesis_with(dust, extra, Keypair::new())
}

/// Same, with a caller-chosen salvor keypair (needed by tests that must
/// pre-derive salvor-owned accounts, e.g. a forged LP ATA).
fn build_genesis_with(dust: u64, extra: Vec<(Pubkey, Account)>, salvor: Keypair) -> Option<Boot> {
    let manifest = load_manifest()?;
    let env1 = PoolEnv::load(&manifest, &salvor);

    let mut pt = ProgramTest::default();
    pt.prefer_bpf(true);
    // The salvage tx runs a real V4 withdraw + a real V4 swapBaseIn + 3 ATA
    // creates + 4 token/system transfers; the 200k default would truncate.
    pt.set_compute_max_units(1_400_000);
    pt.set_transaction_account_lock_limit(64);

    // EVERY required ELF is checked; a genesis with a program silently
    // absent is never booted (it would fail later with misleading errors).
    if !fork_support::required_elfs_registered(
        &mut pt,
        &[
            ("grave_vault.so", vault_id()),
            ("jupiter_v6_stub.so", JUPITER_V6_PROGRAM_ID),
            ("raydium_v4.so", RAYDIUM_V4_PROGRAM_ID),
            ("spl_token.so", spl_token_id()),
            ("spl_ata.so", spl_ata_id()),
            ("serum_dex.so", env1.market_program),
        ],
    ) {
        return None;
    }

    // Load the four accounts the post-settlement builder touches first, so it
    // can see pool + vaults + target orders together, then add the whole
    // section to genesis. P125-02: this is the EXPLICIT, NAMED
    // post_settlement_v4_pool_fixture builder — a healthy snapshot stays
    // byte-for-byte mainnet; a snapshot exhibiting the stale-PNL transient
    // has ONLY its calc_pnl fields rewritten, with a loud POST-SETTLEMENT
    // banner and an exact delta returned. The UNTOUCHED snapshot behavior
    // (the production-relevant CalcPnlError 37 failure) is covered by
    // raydium_v4_fork's dedicated stale-PNL tests — never normalized here.
    let post_settlement_pool_section = {
        let (pool_k, pool_a) = load_real_account(&manifest["accounts"], "pool");
        let (coin_k, coin_a) = load_real_account(&manifest["accounts"], "coin_vault");
        let (pc_k, pc_a) = load_real_account(&manifest["accounts"], "pc_vault");
        let (target_k, mut target_a) = load_real_account(&manifest["accounts"], "target_orders");
        post_settlement_v4_pool_fixture(&pool_a, &mut target_a, &coin_a, &pc_a);
        vec![
            (pool_k, pool_a),
            (coin_k, coin_a),
            (pc_k, pc_a),
            (target_k, target_a),
        ]
    };
    for (k, a) in post_settlement_pool_section {
        pt.add_account(k, a);
    }
    for name in POOL_ACCOUNTS {
        if matches!(name, "pool" | "coin_vault" | "pc_vault" | "target_orders") {
            continue;
        }
        let (k, a) = load_real_account(&manifest["accounts"], name);
        pt.add_account(k, a);
    }
    let (wsol_key, wsol_acct) = load_real_account(&manifest["accounts"], "wsol_mint");
    pt.add_account(wsol_key, wsol_acct);
    add_forged_pool_side(&mut pt, &env1, &salvor);
    // Optional orientation pool (pc = WSOL). The SECTION is optional (the
    // fetcher writes it only when an inverted-orientation pool could be
    // loaded from mainnet), but when the section exists its market ELF is
    // required — a half-loaded orientation pool is a broken fixture state,
    // not a valid partial configuration.
    let mut orientation_elf_missing = false;
    let env2 = manifest.get("orientation_pool").map(|section| {
        let env = PoolEnv::load(section, &salvor);
        if !fork_support::add_elf(&mut pt, "serum_dex2.so", env.market_program, true) {
            orientation_elf_missing = true;
        }
        // Load the four accounts the post-settlement builder touches first, so it
        // can see pool + vaults + target orders together, then add the whole
        // section to genesis. P125-02: this is the EXPLICIT, NAMED
        // post_settlement_v4_pool_fixture builder — a healthy snapshot stays
        // byte-for-byte mainnet; a snapshot exhibiting the stale-PNL transient
        // has ONLY its calc_pnl fields rewritten, with a loud POST-SETTLEMENT
        // banner and an exact delta returned. The UNTOUCHED snapshot behavior
        // (the production-relevant CalcPnlError 37 failure) is covered by
        // raydium_v4_fork's dedicated stale-PNL tests — never normalized here.
        let post_settlement_pool_section = {
            let (pool_k, pool_a) = load_real_account(&section["accounts"], "pool");
            let (coin_k, coin_a) = load_real_account(&section["accounts"], "coin_vault");
            let (pc_k, pc_a) = load_real_account(&section["accounts"], "pc_vault");
            let (target_k, mut target_a) = load_real_account(&section["accounts"], "target_orders");
            post_settlement_v4_pool_fixture(&pool_a, &mut target_a, &coin_a, &pc_a);
            vec![
                (pool_k, pool_a),
                (coin_k, coin_a),
                (pc_k, pc_a),
                (target_k, target_a),
            ]
        };
        for (k, a) in post_settlement_pool_section {
            pt.add_account(k, a);
        }
        for name in POOL_ACCOUNTS {
            if matches!(name, "pool" | "coin_vault" | "pc_vault" | "target_orders") {
                continue;
            }
            let (k, a) = load_real_account(&section["accounts"], name);
            pt.add_account(k, a);
        }
        add_forged_pool_side(&mut pt, &env, &salvor);
        env
    });
    if orientation_elf_missing {
        return None;
    }

    // Forged: shared salvor lamports (fees + rents for both pools' PDAs).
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
    for (addr, account) in extra {
        pt.add_account(addr, account);
    }

    Some(Boot {
        pt: Some(pt),
        _ctx: None,
        env1,
        env2,
        salvor,
        dust,
    })
}

/// Runs `initialize` (dust/slip params at 0 = protocol defaults) + sets
/// `min_lp_burn_bps = 1` (0.01%) to match this suite's 1-bp fixture burn
/// plan; warps 1 slot so `SlotHashes` holds a positive slot.
async fn start(boot: Boot) -> (BanksClient, Boot) {
    let mut boot = boot;
    let payer = boot.salvor.pubkey();
    let mut data = anchor_disc("initialize").to_vec();
    data.extend_from_slice(payer.as_ref()); // authority
    data.extend_from_slice(&0u16.to_le_bytes()); // lp share (0 = 40%)
    data.extend_from_slice(&0u16.to_le_bytes()); // salvor share (0 = 40%)
    data.extend_from_slice(&0u16.to_le_bytes()); // protocol share (0 = 20%)
    data.extend_from_slice(&0u64.to_le_bytes()); // priority fee ceiling (0 = default)
    data.extend_from_slice(&0u16.to_le_bytes()); // max slippage bps (0 = default 300)
    data.extend_from_slice(&boot.dust.to_le_bytes()); // dust threshold
    data.extend_from_slice(&0i64.to_le_bytes()); // timelock (0 = default)
    let init = Instruction::new_with_bytes(
        vault_id(),
        &data,
        vec![
            AccountMeta::new(
                Pubkey::find_program_address(&[b"protocol_config"], &vault_id()).0,
                false,
            ),
            AccountMeta::new(payer, true),
            AccountMeta::new_readonly(system_program::ID, false),
            AccountMeta::new(snap_support::protocol_treasury_pda(vault_id()), false),
        ],
    );
    let mut ctx = boot.pt.take().unwrap().start_with_context().await;
    let slot = snap_support::read_clock_slot(&mut ctx.banks_client).await;
    ctx.warp_to_slot(slot + 1).expect("warp to usable slot");
    send(&mut ctx.banks_client, &boot.salvor, &[init])
        .await
        .unwrap();
    snap_support::vault_timelocked_update_min_lp_burn_bps(&mut ctx, vault_id(), 1, &boot.salvor)
        .await;
    let client = ctx.banks_client.clone();
    boot._ctx = Some(ctx);
    (client, boot)
}

// =====================================================================
// Instruction builders (raw Anchor wire format — no generated client)
// =====================================================================

/// Anchor global instruction discriminator = sha256("global:<name>")[..8].
fn anchor_disc(name: &str) -> [u8; 8] {
    let h = hash(format!("global:{name}").as_bytes()).to_bytes();
    [h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]
}

/// A Jupiter route: opaque data + ordered (pubkey, writable) accounts,
/// forwarded verbatim by the vault to the Jupiter stand-in.
struct Route {
    data: Vec<u8>,
    accounts: Vec<(Pubkey, bool)>,
}

/// Build a single-hop route against the Jupiter stand-in's documented
/// account contract (6-account prefix + V4 program + 18 swapBaseIn
/// accounts). `user_destination` overrides BOTH destination slots (used by
/// the hijack test). `tail` appends extra accounts (used by the protected-
/// account test).
fn jupiter_route(
    env: &PoolEnv,
    in_amount: u64,
    min_out: u64,
    fail_mode: u8,
    user_destination: Option<Pubkey>,
    tail: Vec<(Pubkey, bool)>,
) -> Route {
    let mut data = hash(b"global:route").to_bytes()[..8].to_vec();
    data.extend_from_slice(&in_amount.to_le_bytes());
    data.extend_from_slice(&min_out.to_le_bytes());
    data.push(fail_mode);

    let dest = user_destination.unwrap_or(env.vault_base_ata);
    let mut accounts: Vec<(Pubkey, bool)> = vec![
        (spl_token_id(), false),           // 0 token_program
        (env.vault_authority, false),      // 1 user_transfer_authority (signer)
        (env.vault_memecoin_ata, true),    // 2 user_source
        (dest, true),                      // 3 user_destination
        (env.vault_base_ata, true),        // 4 destination_token_account
        (WSOL_MINT, false),                // 5 destination_mint
        (RAYDIUM_V4_PROGRAM_ID, false),    // 6 v4 program (stub's CPI callee)
        (spl_token_id(), false),           // 7 dup
        (env.pool, true),                  // 8 amm
        (RAYDIUM_V4_AMM_AUTHORITY, false), // 9 amm_authority
        (env.open_orders, true),           // 10
        (env.target_orders, true),         // 11
        (env.coin_vault, true),            // 12
        (env.pc_vault, true),              // 13
        (env.market_program, false),       // 14
        (env.market, true),                // 15
        (env.bids, true),                  // 16
        (env.asks, true),                  // 17
        (env.event_queue, true),           // 18
        (env.market_coin_vault, true),     // 19
        (env.market_pc_vault, true),       // 20
        (env.vault_signer, false),         // 21
        (env.vault_memecoin_ata, true),    // 22 dup source
        (dest, true),                      // 23 dup destination
        (env.vault_authority, false),      // 24 user_owner (signer)
    ];
    accounts.extend(tail);
    Route { data, accounts }
}

struct SalvageOpts {
    lp_amount: u64,
    pool_account: Pubkey,
    amm_program_override: Option<Pubkey>,
    memecoin_mint: Pubkey,
    memecoin_ata: Pubkey,
    lp_mint: Pubkey,
    salvor_lp_ata: Pubkey,
    min_quote_output_lamports: u64,
    slippage_override: Option<u16>,
    route: Option<Route>,
}

fn salvage_ix(env: &PoolEnv, opts: &SalvageOpts, snapshot_msg: &[u8; 192]) -> Instruction {
    let route = opts.route.as_ref();
    let route_data: &[u8] = route.map(|r| r.data.as_slice()).unwrap_or(&[]);
    let route_len = route.map(|r| r.accounts.len()).unwrap_or(0);

    let mut data = anchor_disc("salvage_pool").to_vec();
    data.extend_from_slice(RAYDIUM_V4_PROGRAM_ID.as_ref());
    data.extend_from_slice(env.pool.as_ref());
    data.extend_from_slice(&[7u8; 32]); // lp_snapshot_merkle_root (placeholder)
    data.extend_from_slice(&env.lp_supply.to_le_bytes()); // lp_total_supply_at_snapshot
    data.extend_from_slice(&opts.min_quote_output_lamports.to_le_bytes());
    data.extend_from_slice(&opts.lp_amount.to_le_bytes());
    data.extend_from_slice(snapshot_msg); // P1.3: fixed offset 128..320
    data.extend_from_slice(&(route_data.len() as u32).to_le_bytes());
    data.extend_from_slice(route_data);
    match opts.slippage_override {
        Some(o) => {
            data.push(1);
            data.extend_from_slice(&o.to_le_bytes());
        }
        None => data.push(0),
    }
    data.push(route_len as u8);

    let mut metas = vec![
        AccountMeta::new_readonly(
            Pubkey::find_program_address(&[b"protocol_config"], &vault_id()).0,
            false,
        ),
        AccountMeta::new_readonly(env.cert_pda, false),
        AccountMeta::new(env.pool_registry, false),
        AccountMeta::new(env.salvage_receipt, false),
        AccountMeta::new(env.lp_holder_pool_vault, false),
        AccountMeta::new(env.protocol_treasury, false),
        AccountMeta::new(env.salvor, true),
        AccountMeta::new(opts.pool_account, false),
        AccountMeta::new_readonly(
            opts.amm_program_override.unwrap_or(RAYDIUM_V4_PROGRAM_ID),
            false,
        ),
        AccountMeta::new_readonly(JUPITER_V6_PROGRAM_ID, false),
        AccountMeta::new(env.vault_authority, false),
        AccountMeta::new(env.vault_sol_holding, false),
        AccountMeta::new(opts.salvor_lp_ata, false),
        AccountMeta::new(env.vault_base_ata, false),
        AccountMeta::new(opts.memecoin_ata, false),
        AccountMeta::new(opts.lp_mint, false),
        AccountMeta::new_readonly(opts.memecoin_mint, false),
        AccountMeta::new_readonly(WSOL_MINT, false),
        AccountMeta::new_readonly(spl_token_id(), false),
        AccountMeta::new_readonly(spl_ata_id(), false),
        AccountMeta::new_readonly(system_program::ID, false),
        AccountMeta::new_readonly(instructions_sysvar::id(), false),
        AccountMeta::new_readonly(slot_hashes_sysvar::id(), false),
    ];
    for (k, w) in env.remaining().iter().zip(env.remaining_writable()) {
        metas.push(if w {
            AccountMeta::new(*k, false)
        } else {
            AccountMeta::new_readonly(*k, false)
        });
    }
    if let Some(r) = route {
        for (k, w) in &r.accounts {
            metas.push(if *w {
                AccountMeta::new(*k, false)
            } else {
                AccountMeta::new_readonly(*k, false)
            });
        }
    }
    Instruction::new_with_bytes(vault_id(), &data, metas)
}

/// Sign a live `GY_SNAP1` snapshot attestation against the VM's current
/// `SlotHashes` sysvar and submit `[ed25519_verify_ix, salvage_ix]`.
async fn send_salvage(
    client: &mut BanksClient,
    salvor: &Keypair,
    env: &PoolEnv,
    opts: &SalvageOpts,
) -> Result<(), BanksClientError> {
    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(client).await;
    let msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &opts.lp_mint,
        &[7u8; 32],
        env.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );
    let snap_ix = snap_support::snapshot_attestation_ix(salvor, &msg, 1);
    let ix = salvage_ix(env, opts, &msg);
    send(client, salvor, &[snap_ix, ix]).await
}

// =====================================================================
// Execution + assertion helpers
// =====================================================================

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

/// The pool's memecoin-side reserve (the side that is NOT WSOL).
fn memecoin_reserve(env: &PoolEnv) -> u64 {
    if env.base_is_coin_side {
        env.pc_reserve
    } else {
        env.coin_reserve
    }
}

/// Exact dry-run of the withdraw leg: boots a fresh VM with the conversion
/// leg disabled (dust = u64::MAX, empty route — the Phase 2.1 shape) and
/// reads the post-withdraw pool reserves. The VM is deterministic, so the
/// real test's withdraw produces byte-identical deltas; the salvor's
/// off-chain quote (in_amount + floor) is derived from the same numbers.
/// Returns None when the fork fixtures are absent — NEVER fabricated
/// zeroes (a (0, 0, 0) fallback would turn a setup failure into a fake
/// zero-value measurement downstream).
/// Returns Some((memecoin_received, wsol_reserve_after, memecoin_reserve_after)).
async fn dry_run_withdraw(env: &PoolEnv, salvor: &Keypair) -> Option<(u64, u64, u64)> {
    let boot = build_genesis(u64::MAX, vec![])?;
    // The dry-run must target the SAME pool: rebuild a boot limited to it.
    // (Genesis contains both pools; only the env under test is exercised.)
    let _ = salvor;
    let (mut client, boot) = start(boot).await;
    let env = if boot.env1.pool == env.pool {
        &boot.env1
    } else {
        boot.env2
            .as_ref()
            .expect("orientation pool fixtures missing")
    };
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: 0,
        slippage_override: None,
        route: None,
    };
    send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_or_else(|e| panic!("dry-run salvage failed: {e:?}"));

    let coin_after = token_amount(&acct(&mut client, &env.coin_vault).await);
    let pc_after = token_amount(&acct(&mut client, &env.pc_vault).await);
    let (wsol_after, mem_after) = if env.base_is_coin_side {
        (coin_after, pc_after)
    } else {
        (pc_after, coin_after)
    };
    let p_mem = memecoin_reserve(env) - mem_after;
    assert!(p_mem > 0, "dry-run withdraw paid zero memecoin");
    Some((p_mem, wsol_after, mem_after))
}

/// The pool-implied WSOL conversion of `memecoin_in` at the post-withdraw
/// reserve ratio (identical to the vault's on-chain computation).
fn implied_wsol(memecoin_in: u64, wsol_reserve: u64, memecoin_reserve: u64) -> u128 {
    (memecoin_in as u128) * (wsol_reserve as u128) / (memecoin_reserve as u128)
}

/// The floor the harness submits: the implied conversion tightened by the
/// protocol cap, exactly what the on-chain ceiling requires.
fn harness_floor(implied: u128) -> u64 {
    ((implied * (BPS_DEN - HARNESS_CAP_BPS)) / BPS_DEN) as u64
}

// =====================================================================
// Tests — the full pipeline (the Phase 3 exit condition)
// =====================================================================

/// LP -> Raydium withdraw -> memecoin -> Jupiter -> WSOL -> SOL unwrap ->
/// 40/40/20, in ONE transaction, against real mainnet bytecode and real
/// pool state, for BOTH pool orientations. Asserts exact conservation.
async fn run_full_pipeline(env_sel: &PoolEnv) {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    // Salvor's off-chain quote: exact withdraw output + post-withdraw
    // reserves from a deterministic dry-run.
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(env_sel, &boot.salvor).await else {
        skip_or_fail!(
            "withdraw-leg measurement rig unavailable (fork fixtures missing) — run scripts/build_fork_harness.sh"
        );
    };
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    let floor = harness_floor(implied);

    let (mut client, boot) = start(boot).await;
    let env = if boot.env1.pool == env_sel.pool {
        &boot.env1
    } else {
        boot.env2
            .as_ref()
            .expect("orientation pool fixtures missing")
    };

    let route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(route),
    };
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
    send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_or_else(|e| panic!("full-pipeline salvage failed: {e:?}"));

    // -------- LP burn is real and exact
    let supply_after = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply_after, env.lp_supply - env.lp_burn_plan);

    // -------- reserve deltas. The route swaps through the SAME pool the
    // withdraw came from, so the memecoin-side reserve ROUNDS BACK to its
    // fixture value (withdraw out == swap in, the AMM fee is a coin-side
    // effect), while the WSOL-side reserve decreased by withdraw + swap.
    let coin_after = token_amount(&acct(&mut client, &env.coin_vault).await);
    let pc_after = token_amount(&acct(&mut client, &env.pc_vault).await);
    let memecoin_reserve_before = memecoin_reserve(env);
    let memecoin_after = if env.base_is_coin_side {
        pc_after
    } else {
        coin_after
    };
    assert_eq!(
        memecoin_after, memecoin_reserve_before,
        "same-pool route: memecoin reserve must round-trip exactly"
    );
    let base_delta = if env.base_is_coin_side {
        env.coin_reserve - coin_after
    } else {
        env.pc_reserve - pc_after
    };
    assert!(base_delta > 0);

    // -------- the memecoin was FULLY converted (dust = 0 on the happy path)
    let memecoin_left = token_amount(&acct(&mut client, &env.vault_memecoin_ata).await);
    assert_eq!(memecoin_left, 0, "memecoin ATA must be fully drained");

    // -------- the base ATA was closed (unwrap) and everything distributed
    expect_closed(&mut client, &env.vault_base_ata, "vault_base_ata").await;

    // -------- 40/40/20 settlement on the TOTAL recovery (withdraw + swap)
    let rent0 = Rent::default().minimum_balance(0);
    // P1.4(c): vault_sol_holding drains cleanly to 0 lamports after
    // distributing proceeds and reclaiming the WSOL ATA rent to `salvor`.
    expect_closed(&mut client, &env.vault_sol_holding, "vault_sol_holding").await;

    // Receipt layout (borsh, after 8-byte discriminator): pool_address (32),
    // salvor (32), lp_holder_amount (8), salvor_amount (8), protocol_amount
    // (8), total_proceeds (8).
    let receipt = acct(&mut client, &env.salvage_receipt).await;
    assert_eq!(receipt.owner, vault_id());
    let rd = &receipt.data;
    assert_eq!(&rd[8..40], env.pool.as_ref());
    let lp_holder_amount = read_u64(rd, 72);
    let salvor_amount = read_u64(rd, 80);
    let protocol_amount = read_u64(rd, 88);
    let total = read_u64(rd, 96);

    // The swap output is derived exactly: the vault's total recovery is
    // withdraw-WSOL + swap-WSOL, and the WSOL reserve delta equals exactly
    // that sum (the memecoin leg round-tripped). The withdraw-only part W
    // comes from the dry-run, so swap_out = total − W.
    let w_withdraw: u64 = if env.base_is_coin_side {
        env.coin_reserve - wsol_after
    } else {
        env.pc_reserve - wsol_after
    };
    let swap_out = (total as u128)
        .checked_sub(w_withdraw as u128)
        .expect("total must exceed the withdraw-side base payout");
    assert!(swap_out > 0, "Jupiter leg must have produced output");
    // Sanity rail (generous): the AMM's effective swap price can deviate
    // from the raw reserve ratio through its OpenBook open-orders inventory,
    // but never by an order of magnitude. The PROTOCOL-enforced bounds are
    // the floor below and the exact 40/40/20 conservation above.
    assert!(
        swap_out <= implied * 2,
        "swap output {} implausibly exceeds the implied conversion {}",
        swap_out,
        implied
    );
    assert!(swap_out >= floor as u128);

    // 40/40/20 recomputed from the total must match the receipt exactly.
    let exp_salvor = (total as u128 * 4_000 / 10_000) as u64;
    let exp_lp = (total as u128 * 4_000 / 10_000) as u64;
    let exp_protocol = total - exp_salvor - exp_lp;
    assert_eq!(salvor_amount, exp_salvor);
    assert_eq!(lp_holder_amount, exp_lp);
    assert_eq!(protocol_amount, exp_protocol);

    let treasury = acct(&mut client, &env.protocol_treasury).await;
    assert_eq!(treasury.lamports, rent0 + exp_protocol);
    let lp_pool = acct(&mut client, &env.lp_holder_pool_vault).await;
    assert_eq!(lp_pool.lamports, rent0 + exp_lp);
}

#[tokio::test]
async fn full_pipeline_converts_memecoin_to_sol() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    run_full_pipeline(&boot.env1).await;
}

#[tokio::test]
async fn inverted_orientation_pool_converts_memecoin() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let Some(env2) = &boot.env2 else {
        // The orientation pool is a legitimately OPTIONAL fixture
        // configuration (the fetcher writes it only when an inverted
        // pool could be loaded from mainnet) — skippable in BOTH
        // workflows, but always loudly.
        eprintln!(
            "SKIP (optional): orientation pool absent from manifest — inverted-orientation pipeline NOT exercised this run"
        );
        return;
    };
    run_full_pipeline(env2).await;
}

// =====================================================================
// Tests — orientation derivation (CPI-010)
// =====================================================================

#[tokio::test]
async fn pool_without_wsol_side_rejected_before_any_cpi() {
    // Patch pool 1's coin mint to a random key: neither side is WSOL.
    // Like every other test in this suite, this must SKIP cleanly (not
    // panic) when the fork fixtures are absent — the documented
    // fixture-less behavior (tests/README.md).
    let Some(manifest) = load_manifest() else {
        skip_or_fail!(
            "fork fixture manifest missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (pool_key, mut pool_acct) = load_real_account(&manifest["accounts"], "pool");
    let bogus = Pubkey::new_unique();
    pool_acct.data[400..432].copy_from_slice(bogus.as_ref());
    let Some(boot) = build_genesis(0, vec![(pool_key, pool_acct)]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: 0,
        slippage_override: None,
        route: None,
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_UNSUPPORTED_BASE_TOKEN,
        "a pool with no WSOL side must revert UnsupportedBaseToken (7019) pre-CPI",
    );
    // Nothing moved.
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply);
    assert_eq!(
        token_amount(&acct(&mut client, &env.coin_vault).await),
        env.coin_reserve
    );
}

#[tokio::test]
async fn foreign_memecoin_mint_rejected() {
    // The submitted memecoin mint is not the pool's non-WSOL mint: the
    // vault must bind the accounts to the pool's own bytes. The fake mint
    // account is injected so the pre-handler ATA creation succeeds and the
    // HANDLER's binding check is what fires.
    let fake_mint = Pubkey::new_unique();
    let Some(boot) = build_genesis(0, vec![(fake_mint, forged_mint(6))]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let fake_ata = Pubkey::find_program_address(
        &[
            env.vault_authority.as_ref(),
            spl_token_id().as_ref(),
            fake_mint.as_ref(),
        ],
        &spl_ata_id(),
    )
    .0;
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: fake_mint,
        memecoin_ata: fake_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: 0,
        slippage_override: None,
        route: None,
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "foreign memecoin mint must fail pre-flight",
    );
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply, "no state may move");
}

#[tokio::test]
async fn foreign_lp_mint_rejected() {
    // The submitted LP mint is not the pool's LP mint. The fake mint AND a
    // matching (zero-balance) salvor LP account are injected so Anchor's
    // account validation passes and the HANDLER's binding check fires.
    let salvor = Keypair::new();
    let fake_lp_mint = Pubkey::new_unique();
    let fake_lp_ata = Pubkey::find_program_address(
        &[
            salvor.pubkey().as_ref(),
            spl_token_id().as_ref(),
            fake_lp_mint.as_ref(),
        ],
        &spl_ata_id(),
    )
    .0;
    let Some(boot) = build_genesis_with(
        0,
        vec![
            (fake_lp_mint, forged_mint(8)),
            (
                fake_lp_ata,
                forged_token_account(&fake_lp_mint, &salvor.pubkey(), 0),
            ),
        ],
        salvor,
    ) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: fake_lp_mint,
        salvor_lp_ata: fake_lp_ata,
        min_quote_output_lamports: 0,
        slippage_override: None,
        route: None,
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "foreign LP mint must fail pre-flight",
    );
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply, "no state may move");
}

// =====================================================================
// Tests — slippage ceiling (SLIP-001)
// =====================================================================

#[tokio::test]
async fn zero_floor_rejected_by_slippage_ceiling() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: 0, // infinitely permissive floor
        slippage_override: None,
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    assert!(
        implied > 0,
        "test precondition: the implied conversion must be non-zero"
    );
    expect_custom(
        err,
        ERR_SLIPPAGE_EXCEEDED,
        "a zero floor must be rejected by the protocol slippage ceiling",
    );
    // Atomic: the withdraw already executed inside the reverted tx — the
    // LP supply and reserves are untouched.
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply);
    assert_eq!(
        token_amount(&acct(&mut client, &env.coin_vault).await),
        env.coin_reserve
    );
}

#[tokio::test]
async fn override_tightens_slippage_ceiling() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    // A floor that satisfies the default 300 bps cap exactly.
    let floor = harness_floor(implied);
    // ...but with the per-tx override at 100 bps the ceiling requires
    // floor >= implied * 9900 / 10000 > floor — must revert.
    assert!((implied * (BPS_DEN - 100) / BPS_DEN) as u64 > floor);

    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: Some(100),
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_SLIPPAGE_EXCEEDED,
        "the per-tx override must tighten the ceiling",
    );
}

// =====================================================================
// Tests — the swap leg under adversarial routes
// =====================================================================

#[tokio::test]
async fn insufficient_output_reverts_atomically() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    // The ceiling accepts any floor ABOVE the implied conversion minus the
    // cap — so an impossible 10x floor passes the ceiling but must fail the
    // post-swap output check.
    let impossible_floor = (implied * 10) as u64;

    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: impossible_floor,
        slippage_override: None,
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_SLIPPAGE_EXCEEDED,
        "an unachievable floor must fail the post-swap output check",
    );
    // Atomic revert: the REAL swap that just ran inside the failed tx left
    // no trace — reserves and LP supply are exactly the fixture values.
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply);
    assert_eq!(
        token_amount(&acct(&mut client, &env.coin_vault).await),
        env.coin_reserve
    );
    assert_eq!(
        token_amount(&acct(&mut client, &env.pc_vault).await),
        env.pc_reserve
    );
}

#[tokio::test]
async fn hijacked_route_destination_rejected() {
    // The route credits an ATTACKER's WSOL account while the vault watches
    // its own: the swap-leg floor must see a zero delta and revert — the
    // attacker keeps nothing (the tx reverted).
    let attacker = Keypair::new();
    let attacker_wsol_ata = Pubkey::find_program_address(
        &[
            attacker.pubkey().as_ref(),
            spl_token_id().as_ref(),
            WSOL_MINT.as_ref(),
        ],
        &spl_ata_id(),
    )
    .0;
    let Some(boot) = build_genesis(
        0,
        vec![(
            attacker_wsol_ata,
            forged_token_account(&WSOL_MINT, &attacker.pubkey(), 0),
        )],
    ) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let floor = harness_floor(implied_wsol(p_mem, wsol_after, mem_after));

    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let route = jupiter_route(env, p_mem, 0, 0, Some(attacker_wsol_ata), vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_SLIPPAGE_EXCEEDED,
        "a route paying an attacker destination must fail the floor check",
    );
    // The attacker received nothing — the whole transaction reverted.
    assert_eq!(
        token_amount(&acct(&mut client, &attacker_wsol_ata).await),
        0,
        "hijacked destination must stay empty"
    );
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply);
}

#[tokio::test]
async fn bad_route_data_rejected() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let floor = harness_floor(implied_wsol(p_mem, wsol_after, mem_after));
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let mut route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    route.data[0] ^= 0xff; // corrupted discriminator — the aggregator rejects
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    // Raw callee code surfacing (see failed_jupiter test): the stand-in's
    // discriminator rejection is 6002.
    expect_custom(err, 6002, "a rejected route must revert the salvage");
}

#[tokio::test]
async fn failed_jupiter_transaction_rejected() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let floor = harness_floor(implied_wsol(p_mem, wsol_after, mem_after));
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    // fail_mode = 1: the aggregator itself fails mid-route.
    let route = jupiter_route(env, p_mem, 0, 1, None, vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    // The runtime surfaces the CALLEE's raw custom code (same behaviour the
    // Phase 2.1 suite documents for raw AMM codes): the stand-in's simulated
    // failure 6003 is what the transaction reports. The vault's own
    // `JupiterSwapFailed` mapping is internal belt-and-braces.
    expect_custom(
        err,
        6003,
        "a failing aggregator must revert the salvage atomically",
    );
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply, "atomic revert leaves no trace");
}

#[tokio::test]
async fn route_referencing_protected_accounts_rejected() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let floor = harness_floor(implied_wsol(p_mem, wsol_after, mem_after));
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    // A route whose account list includes the LP-holder pool vault — no
    // legitimate route touches the vault's settlement state.
    let route = jupiter_route(
        env,
        p_mem,
        0,
        0,
        None,
        vec![(env.lp_holder_pool_vault, true)],
    );
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_PREFLIGHT_FAILED,
        "a route referencing a vault custody account must fail pre-flight",
    );
    let supply = mint_supply(&acct(&mut client, &env.lp_mint).await);
    assert_eq!(supply, env.lp_supply, "no state may move");
}

// =====================================================================
// Tests — Roadmap v2.0 Phase 1 Batch 2 (P1.4 & P1.5 security fixes)
// =====================================================================

/// Build a valid native-SOL Wrapped SOL (WSOL) SPL Token account with
/// `is_native = Some(rent_ta)` and `lamports = rent_ta + amount` so SPL
/// Token's `transfer` and `close_account` unwrap the exact `amount + rent_ta`.
fn forged_wsol_token_account(owner: &Pubkey, amount: u64) -> Account {
    let rent_ta = Rent::default().minimum_balance(165);
    let mut data = vec![0u8; 165];
    data[0..32].copy_from_slice(WSOL_MINT.as_ref());
    data[32..64].copy_from_slice(owner.as_ref());
    data[TA_AMOUNT..TA_AMOUNT + 8].copy_from_slice(&amount.to_le_bytes());
    data[108] = 1; // AccountState::Initialized
    data[109..113].copy_from_slice(&1u32.to_le_bytes()); // is_native = COption::Some
    data[113..121].copy_from_slice(&rent_ta.to_le_bytes());
    Account {
        lamports: rent_ta + amount,
        data,
        owner: spl_token_id(),
        executable: false,
        rent_epoch: u64::MAX,
    }
}

/// P1.4(a): Pre-funding the singleton `vault_base_token_account` (WSOL ATA)
/// BEFORE `salvage_pool` MUST NOT satisfy `min_quote_output_lamports` when
/// the Jupiter swap delivers insufficient WSOL. Positive control: an honest
/// route with the same pre-funded ATA still settles cleanly and distributes
/// all WSOL 40/40/20.
#[tokio::test]
async fn p1_4a_prefunded_wsol_cannot_bypass_jupiter_slippage_floor() {
    let Some(probe_boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) =
        dry_run_withdraw(&probe_boot.env1, &probe_boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    let floor = harness_floor(implied);
    assert!(floor > 0, "test precondition: floor must be positive");
    let prefund = floor.saturating_mul(2);

    // ---- Negative vector: pre-fund vault WSOL ATA with 2x floor, then
    // submit a hijacked route delivering 0 WSOL to vault_base_ata. Under the
    // old `vault_base.amount - removal.base_received` math, `prefund >= floor`
    // bypassed SlippageExceeded; under P1.4(a) `jupiter_swap`'s exact delta
    // (0) MUST revert 7007.
    let attacker = Keypair::new();
    let attacker_wsol_ata = Pubkey::find_program_address(
        &[
            attacker.pubkey().as_ref(),
            spl_token_id().as_ref(),
            WSOL_MINT.as_ref(),
        ],
        &spl_ata_id(),
    )
    .0;
    let vault_base_ata = probe_boot.env1.vault_base_ata;
    let vault_authority = probe_boot.env1.vault_authority;

    let Some(boot) = build_genesis(
        0,
        vec![
            (
                vault_base_ata,
                forged_wsol_token_account(&vault_authority, prefund),
            ),
            (
                attacker_wsol_ata,
                forged_wsol_token_account(&attacker.pubkey(), 0),
            ),
        ],
    ) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let bad_route = jupiter_route(env, p_mem, 0, 0, Some(attacker_wsol_ata), vec![]);
    let bad_opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(bad_route),
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &bad_opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_SLIPPAGE_EXCEEDED,
        "P1.4(a): pre-funded WSOL ATA must not bypass jupiter_swap delta floor",
    );
    assert_eq!(
        token_amount(&acct(&mut client, &attacker_wsol_ata).await),
        0,
        "reverted tx must deliver zero tokens to attacker"
    );
    assert_eq!(
        mint_supply(&acct(&mut client, &env.lp_mint).await),
        env.lp_supply,
        "atomic rollback leaves LP supply untouched"
    );

    // ---- Positive control: honest Jupiter route with the same pre-funded
    // WSOL ATA succeeds, closes vault_base_ata, drains vault_sol_holding to 0,
    // and distributes total WSOL (withdraw + swap + prefund) 40/40/20.
    let good_route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    let good_opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(good_route),
    };
    send_salvage(&mut client, &boot.salvor, env, &good_opts)
        .await
        .unwrap_or_else(|e| panic!("P1.4(a) positive control failed: {e:?}"));
    expect_closed(&mut client, &env.vault_base_ata, "vault_base_ata").await;
    expect_closed(&mut client, &env.vault_sol_holding, "vault_sol_holding").await;
    let receipt = acct(&mut client, &env.salvage_receipt).await;
    let total = read_u64(&receipt.data, 96);
    assert!(
        total > prefund,
        "total proceeds ({total}) must include withdraw + swap + pre-funded WSOL ({prefund})"
    );
}

/// P1.4(b): Cross-pool `vault_authority` token isolation during Jupiter CPI.
///   Vector 1 (cross-mint): a route containing another pool's unswept
///     `vault_authority`-owned token account MUST revert `PreflightFailed` (7013).
///   Vector 2 (same-mint): pre-existing unswept dust in `vault_memecoin_ata`
///     from an earlier pool sharing the same mint MUST NOT be spent by the
///     swap route (reverts `7013`), while an honest route spending only this
///     pool's `p_mem` succeeds and preserves the pre-existing dust untouched.
#[tokio::test]
async fn p1_4b_foreign_vault_authority_token_account_in_route_rejected() {
    let Some(probe_boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) =
        dry_run_withdraw(&probe_boot.env1, &probe_boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let floor = harness_floor(implied_wsol(p_mem, wsol_after, mem_after));

    // ---- Vector 1: foreign vault_authority-owned ATA for another mint.
    let foreign_mint = Pubkey::new_unique();
    let vault_authority = probe_boot.env1.vault_authority;
    let foreign_vault_ata = Pubkey::find_program_address(
        &[
            vault_authority.as_ref(),
            spl_token_id().as_ref(),
            foreign_mint.as_ref(),
        ],
        &spl_ata_id(),
    )
    .0;
    let foreign_dust: u64 = 1_000_000;
    let Some(boot1) = build_genesis(
        0,
        vec![
            (foreign_mint, forged_mint(6)),
            (
                foreign_vault_ata,
                forged_token_account(&foreign_mint, &vault_authority, foreign_dust),
            ),
        ],
    ) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client1, boot1) = start(boot1).await;
    let env1 = &boot1.env1;
    let bad_route = jupiter_route(env1, p_mem, 0, 0, None, vec![(foreign_vault_ata, true)]);
    let opts1 = SalvageOpts {
        lp_amount: env1.lp_burn_plan,
        pool_account: env1.pool,
        amm_program_override: None,
        memecoin_mint: env1.memecoin_mint,
        memecoin_ata: env1.vault_memecoin_ata,
        lp_mint: env1.lp_mint,
        salvor_lp_ata: env1.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(bad_route),
    };
    let err1 = send_salvage(&mut client1, &boot1.salvor, env1, &opts1)
        .await
        .unwrap_err();
    expect_custom(
        err1,
        ERR_PREFLIGHT_FAILED,
        "P1.4(b): foreign vault_authority-owned token account in route must revert 7013",
    );
    assert_eq!(
        token_amount(&acct(&mut client1, &foreign_vault_ata).await),
        foreign_dust,
        "foreign pool's unswept dust must remain untouched"
    );

    // ---- Vector 2: same-mint pre-existing dust on vault_memecoin_ata.
    let pre_dust: u64 = (p_mem / 10).max(1);
    let memecoin_mint = probe_boot.env1.memecoin_mint;
    let vault_memecoin_ata = probe_boot.env1.vault_memecoin_ata;
    let Some(boot2) = build_genesis(
        0,
        vec![(
            vault_memecoin_ata,
            forged_token_account(&memecoin_mint, &vault_authority, pre_dust),
        )],
    ) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client2, boot2) = start(boot2).await;
    let env2 = &boot2.env1;

    // 2A: route attempts to spend `p_mem + pre_dust` (dipping into prior pool's dust) -> 7013.
    let steal_route = jupiter_route(env2, p_mem + pre_dust, 0, 0, None, vec![]);
    let steal_opts = SalvageOpts {
        lp_amount: env2.lp_burn_plan,
        pool_account: env2.pool,
        amm_program_override: None,
        memecoin_mint: env2.memecoin_mint,
        memecoin_ata: env2.vault_memecoin_ata,
        lp_mint: env2.lp_mint,
        salvor_lp_ata: env2.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(steal_route),
    };
    let err2 = send_salvage(&mut client2, &boot2.salvor, env2, &steal_opts)
        .await
        .unwrap_err();
    expect_custom(
        err2,
        ERR_PREFLIGHT_FAILED,
        "P1.4(b): Jupiter route spending pre-existing same-mint vault dust must revert 7013",
    );
    assert_eq!(
        token_amount(&acct(&mut client2, &env2.vault_memecoin_ata).await),
        pre_dust
    );

    // 2B: honest route spending only `p_mem` succeeds, preserves `pre_dust`,
    // and records `receipt.dust_memecoin_lamports == 0` for this salvage.
    let honest_route = jupiter_route(env2, p_mem, 0, 0, None, vec![]);
    let honest_opts = SalvageOpts {
        lp_amount: env2.lp_burn_plan,
        pool_account: env2.pool,
        amm_program_override: None,
        memecoin_mint: env2.memecoin_mint,
        memecoin_ata: env2.vault_memecoin_ata,
        lp_mint: env2.lp_mint,
        salvor_lp_ata: env2.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(honest_route),
    };
    send_salvage(&mut client2, &boot2.salvor, env2, &honest_opts)
        .await
        .unwrap_or_else(|e| panic!("P1.4(b) same-mint positive control failed: {e:?}"));
    assert_eq!(
        token_amount(&acct(&mut client2, &env2.vault_memecoin_ata).await),
        pre_dust,
        "pre-existing same-mint dust must remain intact for sweep_dust"
    );
    let receipt = acct(&mut client2, &env2.salvage_receipt).await;
    assert_eq!(
        read_u64(&receipt.data, 152),
        0,
        "this salvage retained 0 net dust"
    );
}

/// P1.4(c): Exact single-lamport accounting proving `vault_sol_holding_account`
/// drains cleanly to 0 lamports and `salvor` reclaims the closed WSOL ATA rent
/// without locking up 890,880 + 2,039,280 lamports (~0.00293 SOL) per salvage.
#[tokio::test]
async fn p1_4c_vault_sol_holding_and_wsol_ata_rent_reclaimed_to_salvor() {
    let Some(boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) = dry_run_withdraw(&boot.env1, &boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let floor = harness_floor(implied_wsol(p_mem, wsol_after, mem_after));

    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let salvor_before = acct(&mut client, &boot.salvor.pubkey()).await.lamports;

    let route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        pool_account: env.pool,
        amm_program_override: None,
        memecoin_mint: env.memecoin_mint,
        memecoin_ata: env.vault_memecoin_ata,
        lp_mint: env.lp_mint,
        salvor_lp_ata: env.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(route),
    };
    send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .unwrap_or_else(|e| panic!("P1.4(c) salvage failed: {e:?}"));

    expect_closed(&mut client, &env.vault_base_ata, "vault_base_ata").await;
    expect_closed(&mut client, &env.vault_sol_holding, "vault_sol_holding").await;

    let receipt = acct(&mut client, &env.salvage_receipt).await;
    let salvor_share = read_u64(&receipt.data, 80);
    let rent0 = Rent::default().minimum_balance(0);
    let rent_ta = Rent::default().minimum_balance(165);
    let registry_rent = Rent::default()
        .minimum_balance(8 + <grave_vault::state::PoolRegistry as anchor_lang::Space>::INIT_SPACE);
    let receipt_rent = Rent::default().minimum_balance(
        8 + <grave_vault::state::SalvageReceipt as anchor_lang::Space>::INIT_SPACE,
    );
    // 2 signatures: salvor signer + 1 Ed25519 snapshot attestation precompile (P1.3).
    const TX_FEE: u64 = 10_000;

    let salvor_after = acct(&mut client, &boot.salvor.pubkey()).await.lamports;
    let expected_salvor_after = salvor_before
        - TX_FEE
        - registry_rent
        - receipt_rent
        - rent0 // lp_holder_pool_vault
        - rent_ta // vault_memecoin_ata (WSOL ATA rent reclaimed; holding rent = 0)
        + salvor_share;
    assert_eq!(
        salvor_after, expected_salvor_after,
        "P1.4(c): salvor must reclaim WSOL ATA rent and lock 0 rent in vault_sol_holding"
    );
}

/// P1.5: `jupiter_dust_threshold_lamports` is evaluated against pool-implied
/// WSOL value (`memecoin_received * wsol_reserve / memecoin_reserve`), NOT raw
/// `memecoin_received` units. Proven live on SOL/USDC (9-dec WSOL vs 6-dec
/// USDC) both strictly between `p_mem` and `implied_wsol`, and at the exact
/// 1-lamport boundary `[implied, implied + 1]`.
#[tokio::test]
async fn p1_5_dust_threshold_evaluated_in_implied_wsol_lamports() {
    let Some(probe_boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) =
        dry_run_withdraw(&probe_boot.env1, &probe_boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    let implied_u64 = u64::try_from(implied).expect("implied WSOL fits in u64");
    let floor = harness_floor(implied);
    assert_ne!(
        implied_u64, p_mem,
        "test precondition: SOL/USDC implied WSOL ({implied_u64}) must differ from raw USDC units ({p_mem})"
    );

    // ---- Case 1: threshold strictly between raw `p_mem` and `implied_u64`.
    if implied_u64 > p_mem {
        // Under the old raw-unit comparison, `threshold = p_mem + 1` wrongly
        // SKIPPED the swap. Under P1.5 (`implied_u64 >= p_mem + 1`), the swap
        // MUST execute: an empty route reverts 7013 (did NOT skip) and a real
        // route converts all memecoin cleanly.
        let mid_threshold = p_mem + 1;
        let Some(boot_mid) = build_genesis(mid_threshold, vec![]) else {
            skip_or_fail!("required fork fixture ELF(s) missing");
        };
        let (mut client, boot_mid) = start(boot_mid).await;
        let env = &boot_mid.env1;

        let empty_opts = SalvageOpts {
            lp_amount: env.lp_burn_plan,
            pool_account: env.pool,
            amm_program_override: None,
            memecoin_mint: env.memecoin_mint,
            memecoin_ata: env.vault_memecoin_ata,
            lp_mint: env.lp_mint,
            salvor_lp_ata: env.salvor_lp_ata,
            min_quote_output_lamports: 0,
            slippage_override: None,
            route: None,
        };
        let err = send_salvage(&mut client, &boot_mid.salvor, env, &empty_opts)
            .await
            .unwrap_err();
        expect_custom(
            err,
            ERR_PREFLIGHT_FAILED,
            "P1.5: implied_wsol >= threshold must attempt Jupiter swap even when raw p_mem < threshold",
        );

        let route = jupiter_route(env, p_mem, 0, 0, None, vec![]);
        let swap_opts = SalvageOpts {
            lp_amount: env.lp_burn_plan,
            pool_account: env.pool,
            amm_program_override: None,
            memecoin_mint: env.memecoin_mint,
            memecoin_ata: env.vault_memecoin_ata,
            lp_mint: env.lp_mint,
            salvor_lp_ata: env.salvor_lp_ata,
            min_quote_output_lamports: floor,
            slippage_override: None,
            route: Some(route),
        };
        send_salvage(&mut client, &boot_mid.salvor, env, &swap_opts)
            .await
            .unwrap_or_else(|e| panic!("P1.5 swap at mid_threshold failed: {e:?}"));
        assert_eq!(
            token_amount(&acct(&mut client, &env.vault_memecoin_ata).await),
            0,
            "memecoin must be fully converted when implied_wsol >= threshold"
        );
    } else {
        // Reverse ratio (implied_u64 < p_mem): `threshold = implied_u64 + 1`
        // MUST skip swap even though raw `p_mem >= threshold`.
        let Some(boot_mid) = build_genesis(implied_u64 + 1, vec![]) else {
            skip_or_fail!("required fork fixture ELF(s) missing");
        };
        let (mut client, boot_mid) = start(boot_mid).await;
        let env = &boot_mid.env1;
        let skip_opts = SalvageOpts {
            lp_amount: env.lp_burn_plan,
            pool_account: env.pool,
            amm_program_override: None,
            memecoin_mint: env.memecoin_mint,
            memecoin_ata: env.vault_memecoin_ata,
            lp_mint: env.lp_mint,
            salvor_lp_ata: env.salvor_lp_ata,
            min_quote_output_lamports: 0,
            slippage_override: None,
            route: None,
        };
        send_salvage(&mut client, &boot_mid.salvor, env, &skip_opts)
            .await
            .unwrap_or_else(|e| panic!("P1.5 dust-skip below implied_wsol failed: {e:?}"));
        assert_eq!(
            token_amount(&acct(&mut client, &env.vault_memecoin_ata).await),
            p_mem
        );
    }

    // ---- Case 2: exact 1-lamport boundary: threshold == implied_u64 swaps;
    // threshold == implied_u64 + 1 skips cleanly.
    let Some(boot_eq) = build_genesis(implied_u64, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client_eq, boot_eq) = start(boot_eq).await;
    let env_eq = &boot_eq.env1;
    let eq_route = jupiter_route(env_eq, p_mem, 0, 0, None, vec![]);
    let eq_opts = SalvageOpts {
        lp_amount: env_eq.lp_burn_plan,
        pool_account: env_eq.pool,
        amm_program_override: None,
        memecoin_mint: env_eq.memecoin_mint,
        memecoin_ata: env_eq.vault_memecoin_ata,
        lp_mint: env_eq.lp_mint,
        salvor_lp_ata: env_eq.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(eq_route),
    };
    send_salvage(&mut client_eq, &boot_eq.salvor, env_eq, &eq_opts)
        .await
        .unwrap_or_else(|e| panic!("P1.5 exact boundary swap failed: {e:?}"));
    assert_eq!(
        token_amount(&acct(&mut client_eq, &env_eq.vault_memecoin_ata).await),
        0
    );

    let Some(boot_above) = build_genesis(implied_u64 + 1, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client_above, boot_above) = start(boot_above).await;
    let env_above = &boot_above.env1;
    let above_opts = SalvageOpts {
        lp_amount: env_above.lp_burn_plan,
        pool_account: env_above.pool,
        amm_program_override: None,
        memecoin_mint: env_above.memecoin_mint,
        memecoin_ata: env_above.vault_memecoin_ata,
        lp_mint: env_above.lp_mint,
        salvor_lp_ata: env_above.salvor_lp_ata,
        min_quote_output_lamports: 0,
        slippage_override: None,
        route: None,
    };
    send_salvage(
        &mut client_above,
        &boot_above.salvor,
        env_above,
        &above_opts,
    )
    .await
    .unwrap_or_else(|e| panic!("P1.5 implied+1 dust skip failed: {e:?}"));
    assert_eq!(
        token_amount(&acct(&mut client_above, &env_above.vault_memecoin_ata).await),
        p_mem
    );
}

/// P1.4(a) (HIGH-01): Unsynced native SOL lamports sent directly to the
/// singleton WSOL ATA (`vault_base_ata`, with `amount == 0` and
/// `lamports == rent_ta + unsynced_sol`) MUST:
///   1. NOT satisfy `min_quote_output_lamports` when the Jupiter swap delivers
///      insufficient WSOL (reverts `SlippageExceeded` 7007), AND
///   2. Fold into `total_recovered_wsol` via `sync_native_wsol` so stray SOL
///      distributes 40/40/20 rather than leaking 100% to `salvor` via
///      `holding_reclaim`.
#[tokio::test]
async fn p1_4a_unsynced_native_sol_on_wsol_ata_cannot_bypass_floor_or_leak_to_salvor() {
    let Some(probe_boot) = build_genesis(0, vec![]) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let Some((p_mem, wsol_after, mem_after)) =
        dry_run_withdraw(&probe_boot.env1, &probe_boot.salvor).await
    else {
        skip_or_fail!("withdraw-leg measurement rig unavailable (fork fixtures missing)");
    };
    let implied = implied_wsol(p_mem, wsol_after, mem_after);
    let floor = harness_floor(implied);
    assert!(floor > 0, "test precondition: floor must be positive");
    let unsynced_sol = floor.saturating_mul(2);

    let vault_base_ata = probe_boot.env1.vault_base_ata;
    let vault_authority = probe_boot.env1.vault_authority;
    let w_withdraw: u64 = if probe_boot.env1.base_is_coin_side {
        probe_boot.env1.coin_reserve - wsol_after
    } else {
        probe_boot.env1.pc_reserve - wsol_after
    };

    // Build a native WSOL ATA with `amount == 0` and `unsynced_sol` extra
    // lamports sitting unsynced on top of `rent_ta`.
    let make_unsynced_wsol_ata = || {
        let mut a = forged_wsol_token_account(&vault_authority, 0);
        a.lamports += unsynced_sol;
        a
    };

    // ---- Vector 1 (negative): hijacked route delivering 0 WSOL must revert
    // 7007 even with `unsynced_sol = 2 * floor` sitting on `vault_base_ata`.
    let attacker = Keypair::new();
    let attacker_wsol_ata = Pubkey::find_program_address(
        &[
            attacker.pubkey().as_ref(),
            spl_token_id().as_ref(),
            WSOL_MINT.as_ref(),
        ],
        &spl_ata_id(),
    )
    .0;
    let Some(boot1) = build_genesis(
        0,
        vec![
            (vault_base_ata, make_unsynced_wsol_ata()),
            (
                attacker_wsol_ata,
                forged_wsol_token_account(&attacker.pubkey(), 0),
            ),
        ],
    ) else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client1, boot1) = start(boot1).await;
    let env1 = &boot1.env1;
    let bad_route = jupiter_route(env1, p_mem, 0, 0, Some(attacker_wsol_ata), vec![]);
    let bad_opts = SalvageOpts {
        lp_amount: env1.lp_burn_plan,
        pool_account: env1.pool,
        amm_program_override: None,
        memecoin_mint: env1.memecoin_mint,
        memecoin_ata: env1.vault_memecoin_ata,
        lp_mint: env1.lp_mint,
        salvor_lp_ata: env1.salvor_lp_ata,
        min_quote_output_lamports: floor,
        slippage_override: None,
        route: Some(bad_route),
    };
    let err = send_salvage(&mut client1, &boot1.salvor, env1, &bad_opts)
        .await
        .unwrap_err();
    expect_custom(
        err,
        ERR_SLIPPAGE_EXCEEDED,
        "HIGH-01: unsynced native SOL on vault_base_ata must not bypass slippage floor",
    );
    assert_eq!(
        token_amount(&acct(&mut client1, &attacker_wsol_ata).await),
        0
    );
    assert_eq!(
        mint_supply(&acct(&mut client1, &env1.lp_mint).await),
        env1.lp_supply
    );

    // ---- Vector 2 (no-leak on dust-skip): with conversion skipped (u64::MAX),
    // `sync_native_wsol` folds `unsynced_sol` into `total_recovered_wsol` so
    // it distributes 40/40/20 instead of leaking 100% to `salvor` via
    // `holding_reclaim`.
    let Some(boot2) = build_genesis(u64::MAX, vec![(vault_base_ata, make_unsynced_wsol_ata())])
    else {
        skip_or_fail!("required fork fixture ELF(s) missing");
    };
    let (mut client2, boot2) = start(boot2).await;
    let env2 = &boot2.env1;
    let salvor_before = acct(&mut client2, &boot2.salvor.pubkey()).await.lamports;
    let skip_opts = SalvageOpts {
        lp_amount: env2.lp_burn_plan,
        pool_account: env2.pool,
        amm_program_override: None,
        memecoin_mint: env2.memecoin_mint,
        memecoin_ata: env2.vault_memecoin_ata,
        lp_mint: env2.lp_mint,
        salvor_lp_ata: env2.salvor_lp_ata,
        min_quote_output_lamports: 0,
        slippage_override: None,
        route: None,
    };
    send_salvage(&mut client2, &boot2.salvor, env2, &skip_opts)
        .await
        .unwrap_or_else(|e| panic!("HIGH-01 dust-skip salvage failed: {e:?}"));

    expect_closed(&mut client2, &env2.vault_base_ata, "vault_base_ata").await;
    expect_closed(&mut client2, &env2.vault_sol_holding, "vault_sol_holding").await;

    let expected_total = w_withdraw + unsynced_sol;
    let exp_salvor = (expected_total as u128 * 4_000 / BPS_DEN) as u64;
    let exp_lp = (expected_total as u128 * 4_000 / BPS_DEN) as u64;
    let exp_protocol = expected_total - exp_salvor - exp_lp;

    let receipt = acct(&mut client2, &env2.salvage_receipt).await;
    assert_eq!(
        read_u64(&receipt.data, 96),
        expected_total,
        "HIGH-01: unsynced SOL must be folded into total_proceeds_lamports"
    );
    assert_eq!(read_u64(&receipt.data, 72), exp_lp);
    assert_eq!(read_u64(&receipt.data, 80), exp_salvor);
    assert_eq!(read_u64(&receipt.data, 88), exp_protocol);

    let rent0 = Rent::default().minimum_balance(0);
    let registry_rent = Rent::default()
        .minimum_balance(8 + <grave_vault::state::PoolRegistry as anchor_lang::Space>::INIT_SPACE);
    let receipt_rent = Rent::default().minimum_balance(
        8 + <grave_vault::state::SalvageReceipt as anchor_lang::Space>::INIT_SPACE,
    );
    // 2 signatures: salvor signer + 1 Ed25519 snapshot attestation precompile (P1.3).
    const TX_FEE: u64 = 10_000;

    assert_eq!(
        acct(&mut client2, &env2.protocol_treasury).await.lamports,
        rent0 + exp_protocol
    );
    assert_eq!(
        acct(&mut client2, &env2.lp_holder_pool_vault)
            .await
            .lamports,
        rent0 + exp_lp
    );
    // `vault_base_ata` was pre-created in genesis (rent_ta reclaimed to salvor)
    // and `vault_memecoin_ata` was created by salvor (-rent_ta), so the two
    // `rent_ta` terms cancel exactly, proving ZERO of `unsynced_sol` leaked
    // to `salvor` beyond `exp_salvor`.
    let salvor_after = acct(&mut client2, &boot2.salvor.pubkey()).await.lamports;
    let expected_salvor_after =
        salvor_before - TX_FEE - registry_rent - receipt_rent - rent0 + exp_salvor;
    assert_eq!(
        salvor_after, expected_salvor_after,
        "HIGH-01: unsynced SOL must distribute 40/40/20, never leak to salvor via holding_reclaim"
    );
}
