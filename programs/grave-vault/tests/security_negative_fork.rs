// SPDX-License-Identifier: Apache-2.0
//
// Phase 7 security-hardening fork harness (vault side): on-chain negative
// paths that the unit tests and the earlier suites do not cover.
//
// Executes `salvage_pool`, `claim_lp_proceeds`, `update_protocol_config`,
// `emergency_pause`, and `initialize` against the REAL mainnet Raydium V4 /
// OpenBook / SPL-token bytecode inside an in-process Solana VM
// (`solana-program-test`), seeded with byte-for-byte mainnet state of the
// canonical SOL/USDC V4 pool
// 58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2.
//
// The adversarial shapes proven here (the roadmap's malicious-account,
// CPI-account-substitution, PDA-collision/authority, replay, and
// emergency-pause rows):
//
//   1. Authority: a wrong signer on `update_protocol_config` or
//      `emergency_pause` reverts 7000 (`Unauthorized` — the `has_one`
//      binding); the rightful authority's call succeeds (positive control).
//   2. Pause: `emergency_pause(true)` gates the FIRST salvage of a pool
//      with 7003 (`ProtocolPaused`) and the transaction is atomic — the
//      PoolRegistry / SalvageReceipt / lazy-init PDAs exist nowhere after
//      the revert; `claim_lp_proceeds` stays live by Charter (proven in
//      the Phase 4 suite); unpausing restores salvage; a replayed salvage
//      of the SAME pool then dies on the PoolRegistry `init` constraint
//      with the sealed root byte-identical (one-shot settlement).
//   3. CPI account substitution: substituting the AMM authority slot
//      (remaining_accounts[0]) with an attacker-owned key reverts 7013
//      (`PreflightFailed`) before any CPI — the Raydium adapter pins
//      remaining[0] to the REAL `RAYDIUM_V4_AMM_AUTHORITY` by address
//      equality; the honest salvage succeeds afterwards.
//   4. Malicious account (cert forgery at the ownership layer): an
//      EligibilityCert PDA account with byte-identical CERT DATA but an
//      ATTACKER-OWNED account owner is repelled by Anchor's ownership
//      constraint — the data alone proves nothing.
//   5. Initialize takeover: re-running `initialize` on an existing
//      ProtocolConfig PDA fails on the `init` constraint — the
//      first-caller-wins window closes at genesis; authority cannot be
//      stolen by re-initialization.
//   6. Claim PDA collisions: a claim against a pool that was never
//      salvaged (no PoolRegistry) fails; a claim submitting a
//      `claim_record` PDA derived for a DIFFERENT pool fails on the seed
//      constraint; both with zero registry movement.
//
// The harness forges exactly three things (documented shortcuts, same
// contract as the earlier suites): the EligibilityCert PDA (serialised
// with GraveScanner's own type), the salvor's LP balance, and the
// salvor's lamports. The conversion leg is skipped via the D6 dust
// threshold (`u64::MAX` — everything is dust), so no Jupiter stand-in is
// needed and the settlement path is the withdraw-leg WSOL only.
//
// Fixtures via `scripts/fetch_v4_fork_fixtures.mjs` (gitignored; tests SKIP
// without them). `grave_vault.so` and `grave_scanner.so` must be in
// tests/fixtures (scripts/build_fork_harness.sh builds both).

// solana-sdk 3.0 removed the `system_program` facade module entirely
// (agave split-crate era); its address now comes from solana-sdk-ids.
// `bpf_loader` remains on the facade but deprecated — hence the allow.
#![allow(deprecated)] // bpf_loader facade re-export

use std::str::FromStr;

use anchor_lang::AccountDeserialize;
use anchor_lang::AccountSerialize;
use grave_vault::constants::{
    JUPITER_V6_PROGRAM_ID, RAYDIUM_V4_AMM_AUTHORITY, RAYDIUM_V4_PROGRAM_ID, VAULT_AUTHORITY_SEED,
    WSOL_MINT,
};
use solana_program_test::{
    processor, BanksClient, BanksClientError, ProgramTest, ProgramTestContext,
};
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
const ERR_UNAUTHORIZED: u32 = 7000;
const ERR_PROTOCOL_PAUSED: u32 = 7003;
const ERR_SLIPPAGE_EXCEEDED: u32 = 7007;
const ERR_PREFLIGHT_FAILED: u32 = 7013;
const ERR_TIMELOCK_NOT_ELAPSED: u32 = 7014;
const ERR_INVARIANT_VIOLATION: u32 = 7022;
const ERR_SNAPSHOT_ATTESTATION_MISSING: u32 = 7023;
const ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS: u32 = 7024;
const ERR_SNAPSHOT_ORACLE_MISMATCH: u32 = 7025;
const ERR_SNAPSHOT_ATTESTATION_BINDING_MISMATCH: u32 = 7026;
const ERR_SNAPSHOT_ATTESTATION_STALE: u32 = 7027;
const ERR_SNAPSHOT_ATTESTATION_SLOT_HASH_MISMATCH: u32 = 7028;
const ERR_SNAPSHOT_ATTESTATION_SLOT_INVALID: u32 = 7029;
const ERR_INSUFFICIENT_LP_BURN: u32 = 7030;
const ERR_INSUFFICIENT_TREASURY_BALANCE: u32 = 7031;
const ERR_AUTHORITY_TRANSFER_PENDING: u32 = 7032;
const ERR_NO_PENDING_AUTHORITY_TRANSFER: u32 = 7033;

// Anchored timestamps: genesis clock is "now", so certs expiring in 2100 are
// valid regardless of test time.
const TS_VALID_UNTIL_2100: i64 = 4_102_444_800;

// AmmInfo offset of `lp_amount` (the pool's tracked LP balance).
const AMM_LP_AMOUNT_OFF: usize = 720;
// SPL token account amount offset (165-byte classic token account).
const TA_AMOUNT: usize = 64;
// SPL mint supply offset.
const MINT_SUPPLY: usize = 36;

// Base transaction fee in program-test (one signature) — informational.
const _FEE: u64 = 5_000;

/// A genesis-funded wallet (fees + rent).
fn funded_wallet(lamports: u64) -> (Keypair, (Pubkey, Account)) {
    let kp = Keypair::new();
    let pubkey = kp.pubkey();
    (
        kp,
        (
            pubkey,
            Account {
                lamports,
                data: vec![],
                owner: system_program::ID,
                executable: false,
                rent_epoch: u64::MAX,
            },
        ),
    )
}

// =====================================================================
// Fixture loading (shared plumbing in common/fork_support.rs)
// =====================================================================

fn pk(s: &str) -> Pubkey {
    Pubkey::from_str(s).unwrap()
}

/// Real mainnet account from a manifest section: (pubkey, Account).
fn load_real_account(section: &serde_json::Value, name: &str) -> (Pubkey, Account) {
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
// Pool environment (pool 1; withdraw-leg only — no conversion)
// =====================================================================

#[derive(Clone)]
struct PoolEnv {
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
    lp_supply: u64,
    lp_burn_plan: u64,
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
    fn load(section: &serde_json::Value, salvor: &Keypair) -> Self {
        let accounts = &section["accounts"];
        let (pool, pool_acct) = load_real_account(accounts, "pool");
        let (coin_vault, _) = load_real_account(accounts, "coin_vault");
        let (pc_vault, _) = load_real_account(accounts, "pc_vault");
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
            lp_supply,
            lp_burn_plan,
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

/// Serialise the forged cert PDA + salvor LP balance. `cert_owner` decides
/// who owns the cert PDA ACCOUNT — the scanner program for the honest
/// shape, an attacker keypair for the ownership-forgery test.
fn add_forged_pool_side(
    pt: &mut ProgramTest,
    env: &PoolEnv,
    salvor: &Keypair,
    cert_owner: &Pubkey,
) {
    let cert = grave_scanner::state::EligibilityCert {
        amm_program_id: RAYDIUM_V4_PROGRAM_ID,
        pool_address: env.pool,
        writer: salvor.pubkey(),
        anchor_epoch: 0,
        cert_epoch: 0,
        issued_at: TS_VALID_UNTIL_2100 - 3600,
        expires_at: TS_VALID_UNTIL_2100,
        criteria_bitmap: 0x3F,
        reissue_generation: 1,
        bump: env.cert_bump,
        _reserved: [0u8; 56],
    };
    let mut cert_data = Vec::new();
    cert.try_serialize(&mut cert_data).unwrap();
    pt.add_account(
        env.cert_pda,
        Account {
            lamports: Rent::default().minimum_balance(cert_data.len()),
            data: cert_data,
            owner: *cert_owner,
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
    salvor: Keypair,
}

/// Bootstraps the VM with pool 1's real state, the vault, the real AMM /
/// market / token ELFs. `cert_owner` allows forging an attacker-owned cert
/// account (same bytes, wrong owner). Returns None (SKIP) when required
/// fixtures are absent.
fn build_genesis(
    extra: Vec<(Pubkey, Account)>,
    salvor: Keypair,
    cert_owner: &Pubkey,
) -> Option<Boot> {
    let manifest = load_manifest()?;
    let env1 = PoolEnv::load(&manifest, &salvor);

    let mut pt = ProgramTest::default();
    pt.prefer_bpf(true);
    pt.set_compute_max_units(1_400_000);
    pt.set_transaction_account_lock_limit(64);

    // EVERY required ELF is checked; a genesis with a program silently
    // absent is never booted (it would fail later with misleading errors).
    // (adv_fk02 drives GraveScanner's `initialize` directly, so the scanner
    // ELF is required too — build_fork_harness.sh always builds it first.)
    if !fork_support::required_elfs_registered(
        &mut pt,
        &[
            ("grave_vault.so", vault_id()),
            ("grave_scanner.so", scanner_id()),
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
    add_forged_pool_side(&mut pt, &env1, &salvor, cert_owner);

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
        salvor,
    })
}

/// Runs `initialize` (protocol defaults: 40/40/20; dust = u64::MAX so the
/// conversion leg is always skipped and no Jupiter stand-in is needed),
/// optionally lowers `min_lp_burn_bps` to `1` (0.01%) for the legacy 1-bp
/// fixture suites, and warps 1 slot so `SlotHashes` holds a positive slot.
async fn start_inner(mut boot: Boot, set_min_burn_1bp: bool) -> (BanksClient, Boot) {
    let payer = boot.salvor.pubkey();
    let mut data = anchor_disc("initialize").to_vec();
    data.extend_from_slice(payer.as_ref()); // authority
    data.extend_from_slice(&0u16.to_le_bytes()); // lp share (default)
    data.extend_from_slice(&0u16.to_le_bytes()); // salvor share (default)
    data.extend_from_slice(&0u16.to_le_bytes()); // protocol share (default)
    data.extend_from_slice(&0u64.to_le_bytes()); // priority fee ceiling
    data.extend_from_slice(&0u16.to_le_bytes()); // max slippage bps (0 = 300)
    data.extend_from_slice(&u64::MAX.to_le_bytes()); // dust threshold (skip conversion)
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
    if set_min_burn_1bp {
        snap_support::vault_timelocked_update_min_lp_burn_bps(
            &mut ctx,
            vault_id(),
            1,
            &boot.salvor,
        )
        .await;
    }
    let client = ctx.banks_client.clone();
    boot._ctx = Some(ctx);
    (client, boot)
}

async fn start(boot: Boot) -> (BanksClient, Boot) {
    start_inner(boot, true).await
}

/// Starts the VM keeping the untouched `DEFAULT_MIN_LP_BURN_BPS = 100` (1.00%)
/// floor (used by the P1.3 live attestation / burn-floor tests).
async fn start_with_defaults(boot: Boot) -> (BanksClient, Boot) {
    start_inner(boot, false).await
}

// =====================================================================
// Instruction builders (raw Anchor wire format — no generated client)
// =====================================================================

/// Anchor global instruction discriminator = sha256("global:<name>")[..8].
fn anchor_disc(name: &str) -> [u8; 8] {
    let h = hash(format!("global:{name}").as_bytes()).to_bytes();
    [h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]
}

struct SalvageOpts {
    lp_amount: u64,
    /// remaining_accounts[0] — the REAL AMM authority by default; the
    /// CPI-substitution test swaps in an attacker key.
    cpi_authority: Option<Pubkey>,
    merkle_root: [u8; 32],
}

fn salvage_ix(env: &PoolEnv, opts: &SalvageOpts, snapshot_msg: &[u8; 192]) -> Instruction {
    let mut data = anchor_disc("salvage_pool").to_vec();
    data.extend_from_slice(RAYDIUM_V4_PROGRAM_ID.as_ref());
    data.extend_from_slice(env.pool.as_ref());
    data.extend_from_slice(&opts.merkle_root); // lp_snapshot_merkle_root
    data.extend_from_slice(&env.lp_supply.to_le_bytes()); // lp_total_supply_at_snapshot
    data.extend_from_slice(&0u64.to_le_bytes()); // min_quote_output_lamports (no swap)
    data.extend_from_slice(&opts.lp_amount.to_le_bytes());
    data.extend_from_slice(snapshot_msg); // P1.3: fixed offset 128..320
    data.extend_from_slice(&0u32.to_le_bytes()); // empty route
    data.push(0); // no slippage override
    data.push(0); // no route accounts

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
        AccountMeta::new(env.pool, false),
        AccountMeta::new_readonly(RAYDIUM_V4_PROGRAM_ID, false),
        AccountMeta::new_readonly(JUPITER_V6_PROGRAM_ID, false), // pinned; never CPI'd (no route)
        AccountMeta::new(env.vault_authority, false),
        AccountMeta::new(env.vault_sol_holding, false),
        AccountMeta::new(env.salvor_lp_ata, false),
        AccountMeta::new(env.vault_base_ata, false),
        AccountMeta::new(env.vault_memecoin_ata, false),
        AccountMeta::new(env.lp_mint, false),
        AccountMeta::new_readonly(env.memecoin_mint, false),
        AccountMeta::new_readonly(WSOL_MINT, false),
        AccountMeta::new_readonly(spl_token_id(), false),
        AccountMeta::new_readonly(spl_ata_id(), false),
        AccountMeta::new_readonly(system_program::ID, false),
        AccountMeta::new_readonly(instructions_sysvar::id(), false),
        AccountMeta::new_readonly(slot_hashes_sysvar::id(), false),
    ];
    let cpi_authority = opts.cpi_authority.unwrap_or(RAYDIUM_V4_AMM_AUTHORITY);
    for (i, (k, w)) in env
        .remaining()
        .iter()
        .zip(env.remaining_writable())
        .enumerate()
    {
        let key = if i == 0 { cpi_authority } else { *k };
        metas.push(if w {
            AccountMeta::new(key, false)
        } else {
            AccountMeta::new_readonly(key, false)
        });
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
        &env.lp_mint,
        &opts.merkle_root,
        env.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );
    let snap_ix = snap_support::snapshot_attestation_ix(salvor, &msg, 1);
    let ix = salvage_ix(env, opts, &msg);
    send(client, salvor, &[snap_ix, ix]).await
}

/// `claim_lp_proceeds`: pool, balance, Merkle proof — with EXPLICIT registry
/// / claim-record keys so the tests can submit colliding PDAs.
fn claim_ix(
    registry: &Pubkey,
    claim_record: &Pubkey,
    lp_holder_pool_vault: &Pubkey,
    pool: &Pubkey,
    holder: &Pubkey,
    balance_at_snapshot: u64,
    proof: &[[u8; 32]],
) -> Instruction {
    let mut data = anchor_disc("claim_lp_proceeds").to_vec();
    data.extend_from_slice(pool.as_ref());
    data.extend_from_slice(&balance_at_snapshot.to_le_bytes());
    data.extend_from_slice(&(proof.len() as u32).to_le_bytes());
    for p in proof {
        data.extend_from_slice(p);
    }
    let metas = vec![
        AccountMeta::new(*registry, false),
        AccountMeta::new(*claim_record, false),
        AccountMeta::new(*lp_holder_pool_vault, false),
        AccountMeta::new(*holder, true),
        AccountMeta::new_readonly(system_program::ID, false),
    ];
    Instruction::new_with_bytes(vault_id(), &data, metas)
}

/// `update_protocol_config`: all-Option params. `Some` fields are encoded
/// positionally; every field set to `None` makes the call a no-op — enough
/// to prove the authority binding either accepts or rejects.
fn update_config_ix(_config: &Pubkey, authority: &Pubkey) -> Instruction {
    snap_support::vault_queue_config_update_ix(
        vault_id(),
        authority,
        &snap_support::vault_min_lp_burn_params(1),
    )
}

/// `emergency_pause`: bool + (protocol_config, authority).
fn pause_ix(config: &Pubkey, authority: &Pubkey, paused: bool) -> Instruction {
    let mut data = anchor_disc("emergency_pause").to_vec();
    data.push(u8::from(paused));
    Instruction::new_with_bytes(
        vault_id(),
        &data,
        vec![
            AccountMeta::new(*config, false),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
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

async fn maybe_acct(client: &mut BanksClient, k: &Pubkey) -> Option<Account> {
    client.get_account(*k).await.unwrap()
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

fn expect_any_failure(err: BanksClientError, ctx: &str) {
    match err {
        BanksClientError::TransactionError(TransactionError::InstructionError(..)) => {}
        other => panic!("{ctx}: expected a transaction failure, got {other:?}"),
    }
}

/// The sealed root straight from the PoolRegistry (raw borsh offset:
/// disc 8 + amm_program_id 32 + pool_address 32 + salvor 32 = 104; layout
/// drift is caught by the state unit tests, and here byte-equality across
/// a failed replay is what matters).
async fn sealed_root(client: &mut BanksClient, registry: &Pubkey) -> [u8; 32] {
    let a = acct(client, registry).await;
    const ROOT_OFF: usize = 8 + 32 + 32 + 32;
    let mut root = [0u8; 32];
    root.copy_from_slice(&a.data[ROOT_OFF..ROOT_OFF + 32]);
    root
}

fn protocol_config_pda() -> Pubkey {
    Pubkey::find_program_address(&[b"protocol_config"], &vault_id()).0
}

fn claim_record_pda(pool: &Pubkey, holder: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[b"claim_record", pool.as_ref(), holder.as_ref()],
        &vault_id(),
    )
    .0
}

// =====================================================================
// Tests — one adversarial shape per test, one VM per test
// =====================================================================

/// Roadmap row "authority testing" (vault): a wrong signer on the two
/// authority-gated instructions reverts 7000; the rightful authority's
/// calls succeed (positive control).
#[tokio::test]
async fn unauthorized_authority_signers_revert() {
    let attacker = funded_wallet(LAMPORTS_PER_SOL);
    let Some(boot) = build_genesis(vec![attacker.1], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let attacker = attacker.0;
    let config = protocol_config_pda();

    // Wrong signer on update_protocol_config -> 7000.
    let err = send(
        &mut client,
        &attacker,
        &[update_config_ix(&config, &attacker.pubkey())],
    )
    .await
    .expect_err("attacker must not update config");
    expect_custom(err, ERR_UNAUTHORIZED, "update_protocol_config wrong signer");

    // Wrong signer on emergency_pause -> 7000.
    let err = send(
        &mut client,
        &attacker,
        &[pause_ix(&config, &attacker.pubkey(), true)],
    )
    .await
    .expect_err("attacker must not pause");
    expect_custom(err, ERR_UNAUTHORIZED, "emergency_pause wrong signer");

    // Positive control: the authority can call both.
    send(
        &mut client,
        &boot.salvor,
        &[update_config_ix(&config, &boot.salvor.pubkey())],
    )
    .await
    .expect("authority update_protocol_config must succeed");
    // The attacker's refusals left the vault unpaused, so the authority's
    // positive control toggles BOTH ways — a same-state call would trip the
    // 7022 no-op invariant, and a real transition must not.
    send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &boot.salvor.pubkey(), true)],
    )
    .await
    .expect("authority emergency_pause (pause) must succeed");
    send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &boot.salvor.pubkey(), false)],
    )
    .await
    .expect("authority emergency_pause (unpause) must succeed");
}

/// Roadmap rows "emergency-pause testing" + "replay testing": pause gates
/// the first salvage ATOMICALLY (no PDA survives the revert), unpause
/// restores it, and a replayed salvage dies on the PoolRegistry init
/// constraint with the sealed root byte-identical.
#[tokio::test]
async fn pause_gates_salvage_atomically_and_salvage_is_oneshot() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let config = protocol_config_pda();
    let opts = || SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: [7u8; 32],
    };

    // Paused: the FIRST salvage of the pool reverts 7003.
    send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &boot.salvor.pubkey(), true)],
    )
    .await
    .expect("pause must succeed");
    let err = send_salvage(&mut client, &boot.salvor, env, &opts())
        .await
        .expect_err("salvage must be gated while paused");
    expect_custom(err, ERR_PROTOCOL_PAUSED, "salvage while paused");

    // Atomicity: the revert left NO pool-scoped PDA behind.
    for pda in [
        env.pool_registry,
        env.salvage_receipt,
        env.lp_holder_pool_vault,
    ] {
        assert!(
            maybe_acct(&mut client, &pda).await.is_none(),
            "PDA {pda} must not exist after the paused salvage reverted"
        );
    }

    // Unpause: the same salvage now succeeds.
    send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &boot.salvor.pubkey(), false)],
    )
    .await
    .expect("unpause must succeed");
    send_salvage(&mut client, &boot.salvor, env, &opts())
        .await
        .expect("salvage after unpause must succeed");
    let root = sealed_root(&mut client, &env.pool_registry).await;
    assert_eq!(root, [7u8; 32]);

    // Replay: a second salvage of the same pool dies on the PoolRegistry
    // `init` constraint; the sealed root is byte-identical afterwards.
    let err = send_salvage(&mut client, &boot.salvor, env, &opts())
        .await
        .expect_err("salvage replay must fail");
    expect_any_failure(err, "salvage replay");
    let root_after = sealed_root(&mut client, &env.pool_registry).await;
    assert_eq!(root_after, root, "replay must not touch the sealed root");
}

/// Reads the vault config's `emergency_paused` flag.
async fn vault_paused_flag(client: &mut BanksClient, config: &Pubkey) -> bool {
    grave_vault::state::ProtocolConfig::try_deserialize(&mut &acct(client, config).await.data[..])
        .expect("config must deserialize")
        .emergency_paused
}

/// P5-11 (GraveVault side): a no-op emergency-pause toggle — requested
/// state equals current state, either direction — reverts refuses-first
/// with the vault `InvariantViolation` (7022; 7003 is the unrelated
/// `ProtocolPaused` salvage gate) instead of double-emitting
/// `ProtocolPauseChanged`, and the refused toggle leaves the pause flag
/// unchanged. Mirrors the GraveScanner 6006 pin in scanner_windows_fork.rs.
#[tokio::test]
async fn vault_noop_pause_toggles_revert_refuses_first_7022() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let config = protocol_config_pda();
    let authority = boot.salvor.pubkey();

    // Boot state: unpaused. An unpause request is a no-op toggle → 7022.
    assert!(!vault_paused_flag(&mut client, &config).await);
    let err = send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &authority, false)],
    )
    .await
    .expect_err("unpause-while-unpaused must revert 7022");
    expect_custom(err, ERR_INVARIANT_VIOLATION, "no-op unpause");
    assert!(
        !vault_paused_flag(&mut client, &config).await,
        "the flag must be unchanged after the refused unpause"
    );

    // The real transition succeeds ...
    send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &authority, true)],
    )
    .await
    .expect("pause must succeed");
    assert!(vault_paused_flag(&mut client, &config).await);

    // ... and the mirrored no-op (pause-while-paused) reverts 7022 too.
    let err = send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &authority, true)],
    )
    .await
    .expect_err("pause-while-paused must revert 7022");
    expect_custom(err, ERR_INVARIANT_VIOLATION, "no-op pause");
    assert!(
        vault_paused_flag(&mut client, &config).await,
        "the flag must be unchanged after the refused pause"
    );

    // Positive control: the real unpause still works afterwards.
    send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &authority, false)],
    )
    .await
    .expect("unpause must succeed");
    assert!(!vault_paused_flag(&mut client, &config).await);
}

/// Roadmap row "CPI account substitution testing": the AMM authority slot
/// (remaining_accounts[0]) pinned by the Raydium adapter to the REAL
/// authority PDA — an attacker key in that slot reverts 7013 pre-CPI, and
/// the honest submission succeeds afterwards (atomicity).
#[tokio::test]
async fn cpi_authority_substitution_rejected() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    // The attacker never signs anything here — their key only sits in the
    // substituted CPI-authority slot.
    let attacker = Keypair::new();

    let hijacked = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: Some(attacker.pubkey()),
        merkle_root: [7u8; 32],
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &hijacked)
        .await
        .expect_err("substituted CPI authority must be rejected");
    expect_custom(err, ERR_PREFLIGHT_FAILED, "substituted amm authority");

    // The hijacked attempt left no registry behind; the honest path works.
    assert!(maybe_acct(&mut client, &env.pool_registry).await.is_none());
    let honest = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: [7u8; 32],
    };
    send_salvage(&mut client, &boot.salvor, env, &honest)
        .await
        .expect("honest salvage after the hijack attempt must succeed");
}

/// Roadmap row "malicious-account testing" (ownership layer): an
/// EligibilityCert PDA account with BYTE-IDENTICAL data but an
/// attacker-owned account owner is repelled by Anchor's ownership
/// constraint — serialized cert data proves nothing without the right
/// owner. The positive control (correct owner) runs in every other test.
#[tokio::test]
async fn fake_cert_ownership_rejected() {
    let attacker = Keypair::new();
    let Some(boot) = build_genesis(vec![], Keypair::new(), &attacker.pubkey()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;

    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: [7u8; 32],
    };
    let err = send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .expect_err("attacker-owned cert account must be rejected");
    expect_any_failure(err, "cert ownership forgery");

    // Zero movement: no pool-scoped PDA exists after the failed salvage.
    for pda in [
        env.pool_registry,
        env.salvage_receipt,
        env.lp_holder_pool_vault,
    ] {
        assert!(
            maybe_acct(&mut client, &pda).await.is_none(),
            "PDA {pda} must not exist after the forged-cert revert"
        );
    }
}

/// Roadmap row "PDA collision/authority testing" (initialize): re-running
/// `initialize` on an existing ProtocolConfig PDA fails on the `init`
/// constraint — the authority recorded at genesis cannot be stolen by
/// re-initialization.
#[tokio::test]
async fn initialize_takeover_repelled() {
    let attacker = funded_wallet(LAMPORTS_PER_SOL);
    let Some(boot) = build_genesis(vec![attacker.1], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let attacker = attacker.0;

    // Fund the attacker so THEY can pay for the attempt.
    let attacker_ix = {
        let mut data = anchor_disc("initialize").to_vec();
        data.extend_from_slice(attacker.pubkey().as_ref()); // authority = attacker
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&0i64.to_le_bytes());
        Instruction::new_with_bytes(
            vault_id(),
            &data,
            vec![
                AccountMeta::new(protocol_config_pda(), false),
                AccountMeta::new(attacker.pubkey(), true),
                AccountMeta::new_readonly(system_program::ID, false),
                AccountMeta::new(snap_support::protocol_treasury_pda(vault_id()), false),
            ],
        )
    };
    let err = send(&mut client, &attacker, &[attacker_ix])
        .await
        .expect_err("re-initialize must fail");
    expect_any_failure(err, "initialize takeover");

    // The config still belongs to the genesis authority.
    let cfg = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &protocol_config_pda()).await.data[..],
    )
    .expect("config must deserialize");
    assert_eq!(cfg.authority, boot.salvor.pubkey(), "authority unchanged");
}

/// Roadmap rows "PDA collision/authority testing" + "replay testing"
/// (claims): a claim against a never-salvaged pool fails (no registry);
/// a claim submitting a claim_record PDA derived for a DIFFERENT pool
/// fails on the seed constraint; the honest pool's cumulative accounting
/// is untouched by both.
#[tokio::test]
async fn claim_pda_collisions_rejected() {
    let holder = funded_wallet(LAMPORTS_PER_SOL);
    let Some(boot) = build_genesis(vec![holder.1], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let holder = holder.0;

    // Salvage pool 1 so its registry exists (root [7u8;32], balance 0
    // claims are irrelevant — every shape here dies at the constraints).
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: [7u8; 32],
    };
    send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .expect("salvage must succeed");
    let claimed_before = {
        let registry = grave_vault::state::PoolRegistry::try_deserialize(
            &mut &acct(&mut client, &env.pool_registry).await.data[..],
        )
        .expect("registry must deserialize");
        registry.lp_holder_pool_claimed_lamports
    };

    // (a) Never-salvaged pool: its registry PDA does not exist.
    let foreign_pool = Pubkey::new_from_array([9u8; 32]);
    let foreign_registry =
        Pubkey::find_program_address(&[b"pool_registry", foreign_pool.as_ref()], &vault_id()).0;
    let foreign_vault =
        Pubkey::find_program_address(&[b"lp_holder_pool", foreign_pool.as_ref()], &vault_id()).0;
    let ix_a = claim_ix(
        &foreign_registry,
        &claim_record_pda(&foreign_pool, &holder.pubkey()),
        &foreign_vault,
        &foreign_pool,
        &holder.pubkey(),
        1_000,
        &[[3u8; 32]],
    );
    let err = send(&mut client, &holder, &[ix_a])
        .await
        .expect_err("claim on unsalvaged pool must fail");
    expect_any_failure(err, "unsalvaged-pool claim");

    // (b) Cross-pool claim record: honest registry, but the ClaimRecord
    // PDA is derived for the foreign pool — seed constraint rejects.
    let ix_b = claim_ix(
        &env.pool_registry,
        &claim_record_pda(&foreign_pool, &holder.pubkey()),
        &env.lp_holder_pool_vault,
        &env.pool,
        &holder.pubkey(),
        1_000,
        &[[3u8; 32]],
    );
    let err = send(&mut client, &holder, &[ix_b])
        .await
        .expect_err("cross-pool claim record must fail");
    expect_any_failure(err, "cross-pool claim record");

    // Zero movement: cumulative claimed untouched by both attempts.
    let registry = grave_vault::state::PoolRegistry::try_deserialize(
        &mut &acct(&mut client, &env.pool_registry).await.data[..],
    )
    .expect("registry must deserialize");
    assert_eq!(
        registry.lp_holder_pool_claimed_lamports, claimed_before,
        "failed claims must not move cumulative accounting"
    );
}

// =====================================================================
// Phase 12 adversary additions (fork-level) — economic-security attacks
// against the LIVE programs in the in-process VM (ADV-FK-* ids,
// catalogued in docs/ADVERSARY.md). One attack per test, one VM per
// test, mirroring the suite's house style. These extend the battery in
// docs/ADVERSARY.md; the skip-if-no-fixtures contract is unchanged.
// =====================================================================

const ERR_INVALID_SNAPSHOT_DATA: u32 = 7018;
const ERR_INVALID_SHARE_SPLIT: u32 = 7004;
const ERR_SHARE_CEILING: u32 = 7005;
const ERR_CERT_TTL_BELOW_MIN: u32 = 6019;

/// ADV-FK-01 (malicious LP accounts): the salvor's
/// `lp_total_supply_at_snapshot` is pinned against the LIVE lp_mint
/// supply — even when the oracle signed a stale/forged supply (supply + 1),
/// on-chain validation must still revert 7018 before any token moves.
#[tokio::test]
async fn adv_fk01_forged_snapshot_supply_rejected_7018() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;

    // Sign a snapshot attestation carrying `forged = supply + 1` so P1.3's
    // signature + binding checks pass, isolating the live `lp_mint.supply`
    // pin (`InvalidSnapshotData = 7018`).
    let forged = env.lp_supply.checked_add(1).expect("supply+1 fits u64");
    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;
    let msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &[7u8; 32],
        forged,
        1,
        issued_slot,
        &slot_hash,
    );
    let snap_ix = snap_support::snapshot_attestation_ix(&boot.salvor, &msg, 1);

    // Patch `params.lp_total_supply_at_snapshot` (offset 104..112) to match
    // the signed stale supply `forged`.
    let mut ix = salvage_ix(
        env,
        &SalvageOpts {
            lp_amount: env.lp_burn_plan,
            cpi_authority: None,
            merkle_root: [7u8; 32],
        },
        &msg,
    );
    ix.data[104..112].copy_from_slice(&forged.to_le_bytes());

    let err = send(&mut client, &boot.salvor, &[snap_ix, ix])
        .await
        .expect_err("forged snapshot supply must be refused");
    expect_custom(
        err,
        ERR_INVALID_SNAPSHOT_DATA,
        "forged lp_total_supply_at_snapshot",
    );

    // Atomicity: the refusal left no pool-scoped PDA behind.
    for pda in [
        env.pool_registry,
        env.salvage_receipt,
        env.lp_holder_pool_vault,
    ] {
        assert!(
            maybe_acct(&mut client, &pda).await.is_none(),
            "PDA {pda} must not exist after the 7018 refusal"
        );
    }
}

/// ADV-FK-02 (expired/garbled certificates at the source): GraveScanner
/// refuses to configure a cert TTL below the 600 s hard floor — a
/// short-TTL cert would let a salvage slip through a stale eligibility
/// window. Positive control: exactly the floor is accepted.
#[tokio::test]
async fn adv_fk02_scanner_cert_ttl_below_floor_rejected_6019() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let payer = boot.salvor.pubkey();
    let mut boot = boot;
    let (mut client, _payer, _bh) = boot.pt.take().unwrap().start().await;

    let scanner_initialize = |ttl: i64| {
        let mut data = anchor_disc("initialize").to_vec();
        data.extend_from_slice(payer.as_ref()); // authority
        data.extend_from_slice(&0u64.to_le_bytes()); // inactivity (default)
        data.extend_from_slice(&0u16.to_le_bytes()); // collapse bps (default)
        data.extend_from_slice(&0u64.to_le_bytes()); // min TVL (default)
        data.extend_from_slice(&0u64.to_le_bytes()); // staleness (default)
        data.extend_from_slice(&0u64.to_le_bytes()); // lp dust (default)
        data.extend_from_slice(&ttl.to_le_bytes()); // cert TTL
        Instruction::new_with_bytes(
            scanner_id(),
            &data,
            vec![
                AccountMeta::new(
                    Pubkey::find_program_address(&[b"protocol_config"], &scanner_id()).0,
                    false,
                ),
                AccountMeta::new(payer, true),
                AccountMeta::new_readonly(system_program::ID, false),
            ],
        )
    };

    // One second below the floor is refused...
    let err = send(&mut client, &boot.salvor, &[scanner_initialize(599)])
        .await
        .expect_err("cert TTL 599 must be refused");
    expect_custom(err, ERR_CERT_TTL_BELOW_MIN, "cert_ttl_seconds 599");
    // ...and the refusal left no config PDA behind.
    let scanner_config = Pubkey::find_program_address(&[b"protocol_config"], &scanner_id()).0;
    assert!(
        maybe_acct(&mut client, &scanner_config).await.is_none(),
        "scanner config PDA must not exist after the 6019 refusal"
    );

    // Positive control: exactly the 600 s floor initializes cleanly.
    send(&mut client, &boot.salvor, &[scanner_initialize(600)])
        .await
        .expect("cert TTL 600 must initialize");
}

/// ADV-FK-03 (economic config attacks): GraveVault refuses to
/// initialize with a share split that does not sum to 10_000 bps
/// (7004) and refuses a protocol share above the 20% Charter ceiling
/// (7005) — settlement math can never be pointed at a config that
/// mints or misroutes proceeds.
#[tokio::test]
async fn adv_fk03_vault_share_config_violations_rejected_7004_7005() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let payer = boot.salvor.pubkey();
    let mut boot = boot;
    let (mut client, _payer, _bh) = boot.pt.take().unwrap().start().await;
    let config = protocol_config_pda();

    let vault_initialize = |lp: u16, salvor: u16, protocol: u16| {
        let mut data = anchor_disc("initialize").to_vec();
        data.extend_from_slice(payer.as_ref());
        data.extend_from_slice(&lp.to_le_bytes());
        data.extend_from_slice(&salvor.to_le_bytes());
        data.extend_from_slice(&protocol.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes()); // fee ceiling (default)
        data.extend_from_slice(&0u16.to_le_bytes()); // slippage (default)
        data.extend_from_slice(&u64::MAX.to_le_bytes()); // dust (skip swap leg)
        data.extend_from_slice(&0i64.to_le_bytes()); // timelock (default)
        Instruction::new_with_bytes(
            vault_id(),
            &data,
            vec![
                AccountMeta::new(config, false),
                AccountMeta::new(payer, true),
                AccountMeta::new_readonly(system_program::ID, false),
                AccountMeta::new(snap_support::protocol_treasury_pda(vault_id()), false),
            ],
        )
    };

    // Sum ≠ 10_000 → 7004, config PDA still unborn. The probe keeps the
    // protocol share below the 2_000 ceiling: `initialize` enforces the
    // Charter ceiling (7005) first, so a split breaching both would report
    // 7005 and mask the sum invariant under test.
    let err = send(
        &mut client,
        &boot.salvor,
        &[vault_initialize(5_000, 3_000, 1_999)],
    )
    .await
    .expect_err("share sum 9_999 must be refused");
    expect_custom(err, ERR_INVALID_SHARE_SPLIT, "share sum violation");
    assert!(
        maybe_acct(&mut client, &config).await.is_none(),
        "vault config PDA must not exist after the 7004 refusal"
    );

    // Protocol share above the Charter ceiling (2500 > 2000) → 7005.
    let err = send(
        &mut client,
        &boot.salvor,
        &[vault_initialize(4_000, 3_500, 2_500)],
    )
    .await
    .expect_err("protocol share 2500 must be refused");
    expect_custom(err, ERR_SHARE_CEILING, "protocol share above ceiling");
    assert!(
        maybe_acct(&mut client, &config).await.is_none(),
        "vault config PDA must not exist after the 7005 refusal"
    );

    // Positive control: the 40/40/20 split initializes cleanly.
    send(
        &mut client,
        &boot.salvor,
        &[vault_initialize(4_000, 4_000, 2_000)],
    )
    .await
    .expect("40/40/20 must initialize");
}

// =====================================================================
// P1.3 (OD-3 Option A / DR-014): Live SBF VM Snapshot Attestation &
// Minimum LP Burn Floor Matrix (error codes 7022..=7030)
// =====================================================================

fn expect_custom_at(err: BanksClientError, want_ix: u8, want_code: u32, ctx: &str) {
    match err {
        BanksClientError::TransactionError(TransactionError::InstructionError(
            ix_idx,
            InstructionError::Custom(code),
        )) => {
            assert_eq!(
                ix_idx, want_ix,
                "{ctx}: expected custom {want_code} at ix {want_ix}, got ix {ix_idx} (code {code})"
            );
            assert_eq!(
                code, want_code,
                "{ctx}: expected custom {want_code}, got {code}"
            );
        }
        other => panic!("{ctx}: expected custom {want_code} at ix {want_ix}, got {other:?}"),
    }
}

/// Sign `msg` with `oracle` and send `[ed25519_verify_ix, salvage_ix]`.
async fn send_salvage_custom(
    client: &mut BanksClient,
    payer: &Keypair,
    oracle: &Keypair,
    env: &PoolEnv,
    opts: &SalvageOpts,
    msg: &[u8; 192],
) -> Result<(), BanksClientError> {
    let snap_ix = snap_support::snapshot_attestation_ix(oracle, msg, 1);
    let ix = salvage_ix(env, opts, msg);
    send(client, payer, &[snap_ix, ix]).await
}

/// Build a valid 0-lamport SystemProgram::Transfer(payer -> payer) instruction
/// as a benign spacer instruction for testing adjacency requirements.
fn system_noop_ix(payer: &Pubkey) -> Instruction {
    let mut data = Vec::with_capacity(12);
    data.extend_from_slice(&2u32.to_le_bytes()); // Transfer discriminator
    data.extend_from_slice(&0u64.to_le_bytes()); // 0 lamports
    Instruction::new_with_bytes(
        system_program::ID,
        &data,
        vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(*payer, false),
        ],
    )
}

/// Build an `update_protocol_config` instruction setting raw `Option` values
/// for `snapshot_oracle` and `min_lp_burn_bps`.
fn vault_update_p1_3_ix(
    _config: &Pubkey,
    authority: &Pubkey,
    snapshot_oracle: Option<Pubkey>,
    min_lp_burn_bps: Option<u16>,
) -> Instruction {
    let mut params = vec![0u8; 7]; // 7 legacy Option fields = None
    match snapshot_oracle {
        Some(pk) => {
            params.push(1);
            params.extend_from_slice(pk.as_ref());
        }
        None => params.push(0),
    }
    match min_lp_burn_bps {
        Some(bps) => {
            params.push(1);
            params.extend_from_slice(&bps.to_le_bytes());
        }
        None => params.push(0),
    }
    snap_support::vault_queue_config_update_ix(vault_id(), authority, &params)
}

fn vault_cpi_spoof_wrapper_process(
    _program_id: &Pubkey,
    accounts: &[anchor_lang::solana_program::account_info::AccountInfo],
    data: &[u8],
) -> anchor_lang::solana_program::entrypoint::ProgramResult {
    if accounts.is_empty() || data.len() < 2 {
        return Err(
            anchor_lang::solana_program::program_error::ProgramError::InvalidInstructionData,
        );
    }
    let decoy_len = u16::from_le_bytes([data[0], data[1]]) as usize;
    if decoy_len > data.len() {
        return Err(
            anchor_lang::solana_program::program_error::ProgramError::InvalidInstructionData,
        );
    }
    let target_program = *accounts[0].key;
    let metas: Vec<AccountMeta> = accounts[1..]
        .iter()
        .map(|a| {
            if a.is_writable {
                AccountMeta::new(*a.key, a.is_signer)
            } else {
                AccountMeta::new_readonly(*a.key, a.is_signer)
            }
        })
        .collect();
    let cpi_ix = Instruction {
        program_id: target_program,
        accounts: metas,
        data: data[decoy_len..].to_vec(),
    };
    anchor_lang::solana_program::program::invoke(&cpi_ix, accounts)
}

fn wrap_vault_cpi_spoof_ix(
    wrapper_id: Pubkey,
    decoy_msg_offset: usize,
    decoy_signed_msg: &[u8; 192],
    inner_vault_ix: &Instruction,
) -> Instruction {
    let decoy_len = decoy_msg_offset + decoy_signed_msg.len();
    let mut data = vec![0u8; decoy_len];
    data[0..2].copy_from_slice(&(decoy_len as u16).to_le_bytes());
    data[decoy_msg_offset..decoy_len].copy_from_slice(decoy_signed_msg);
    data.extend_from_slice(&inner_vault_ix.data);

    let mut accounts = Vec::with_capacity(1 + inner_vault_ix.accounts.len());
    accounts.push(AccountMeta::new_readonly(inner_vault_ix.program_id, false));
    accounts.extend(inner_vault_ix.accounts.clone());

    Instruction {
        program_id: wrapper_id,
        accounts,
        data,
    }
}

fn assert_no_pool_pdas_sync(
    registry: Option<Account>,
    receipt: Option<Account>,
    lp_vault: Option<Account>,
    label: &str,
) {
    assert!(registry.is_none(), "{label}: pool_registry must not exist");
    assert!(receipt.is_none(), "{label}: salvage_receipt must not exist");
    assert!(
        lp_vault.is_none(),
        "{label}: lp_holder_pool_vault must not exist"
    );
}

async fn assert_no_pool_pdas(client: &mut BanksClient, env: &PoolEnv, label: &str) {
    let registry = maybe_acct(client, &env.pool_registry).await;
    let receipt = maybe_acct(client, &env.salvage_receipt).await;
    let lp_vault = maybe_acct(client, &env.lp_holder_pool_vault).await;
    assert_no_pool_pdas_sync(registry, receipt, lp_vault, label);
}

/// P1.3 (`7022`): config validation refuses zero `authority` at `initialize`,
/// zero/over-ceiling `min_lp_burn_bps`, and default `snapshot_oracle` at
/// `update_protocol_config`, leaving state untouched until valid inputs pass.
#[tokio::test]
async fn p1_3_config_validation_rejected_7022() {
    let Some(mut boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let config = protocol_config_pda();
    let payer = boot.salvor.pubkey();

    let init_ix = |authority: Pubkey| {
        let mut data = anchor_disc("initialize").to_vec();
        data.extend_from_slice(authority.as_ref());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&u64::MAX.to_le_bytes());
        data.extend_from_slice(&0i64.to_le_bytes());
        Instruction::new_with_bytes(
            vault_id(),
            &data,
            vec![
                AccountMeta::new(config, false),
                AccountMeta::new(payer, true),
                AccountMeta::new_readonly(system_program::ID, false),
                AccountMeta::new(snap_support::protocol_treasury_pda(vault_id()), false),
            ],
        )
    };

    // Subtest A: initialize with default authority -> 7022, config unborn.
    let mut ctx = boot.pt.take().unwrap().start_with_context().await;
    let slot = snap_support::read_clock_slot(&mut ctx.banks_client).await;
    ctx.warp_to_slot(slot + 1).expect("warp to usable slot");
    let mut client = ctx.banks_client.clone();
    let err = send(&mut client, &boot.salvor, &[init_ix(Pubkey::default())])
        .await
        .expect_err("initialize with default authority must fail");
    expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, "default authority init");
    assert!(maybe_acct(&mut client, &config).await.is_none());

    // Subtest B: valid initialize preserves defaults (100 bps, oracle = authority).
    send(&mut client, &boot.salvor, &[init_ix(payer)])
        .await
        .expect("valid initialize must succeed");

    for (label, oracle, bps) in [
        ("min_lp_burn_bps == 0", None, Some(0)),
        ("min_lp_burn_bps == 10_001", None, Some(10_001)),
        (
            "snapshot_oracle == Pubkey::default()",
            Some(Pubkey::default()),
            None,
        ),
    ] {
        let ix = vault_update_p1_3_ix(&config, &payer, oracle, bps);
        let err = send(&mut client, &boot.salvor, &[ix])
            .await
            .expect_err(label);
        expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, label);
    }

    let cfg = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &config).await.data[..],
    )
    .expect("config must deserialize");
    assert_eq!(cfg.min_lp_burn_bps, 100);
    assert_eq!(cfg.snapshot_oracle, payer);

    // Positive controls: boundary values 1 and 10_000 queue cleanly (cancel between).
    send(
        &mut client,
        &boot.salvor,
        &[vault_update_p1_3_ix(&config, &payer, None, Some(1))],
    )
    .await
    .expect("queue min_lp_burn_bps == 1 must succeed");
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_cancel_config_update_ix(
            vault_id(),
            &payer,
        )],
    )
    .await
    .expect("cancel queued update must succeed");
    send(
        &mut client,
        &boot.salvor,
        &[vault_update_p1_3_ix(&config, &payer, None, Some(10_000))],
    )
    .await
    .expect("queue min_lp_burn_bps == 10_000 must succeed");
}

/// P1.3 (`7023`): missing or non-adjacent `ed25519_program` precompile fails
/// closed before any PDA creation.
#[tokio::test]
async fn p1_3_missing_precompile_rejected_7023() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;
    let msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &[7u8; 32],
        env.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: [7u8; 32],
    };
    let ix = salvage_ix(env, &opts, &msg);

    // (a) No preceding instruction at all (current_index == 0).
    let err = send(&mut client, &boot.salvor, std::slice::from_ref(&ix))
        .await
        .expect_err("salvage without precompile must fail");
    expect_custom_at(err, 0, ERR_SNAPSHOT_ATTESTATION_MISSING, "no precompile");

    // (b) Valid precompile at ix 0, but spacer ix at ix 1 breaks adjacency.
    let precompile_ix = snap_support::snapshot_attestation_ix(&boot.salvor, &msg, 2);
    let spacer = system_noop_ix(&boot.salvor.pubkey());
    let err = send(&mut client, &boot.salvor, &[precompile_ix, spacer, ix])
        .await
        .expect_err("salvage with non-adjacent precompile must fail");
    expect_custom_at(
        err,
        2,
        ERR_SNAPSHOT_ATTESTATION_MISSING,
        "non-adjacent precompile",
    );

    assert_no_pool_pdas(&mut client, env, "missing precompile").await;
}

/// P1.3 (`7024`): live SBF CPI-wrapper spoof defense (via `processor!`) and
/// malformed canonical `ed25519_program` precompile offsets/counts.
#[tokio::test]
async fn p1_3_cpi_wrapper_spoof_and_malformed_offsets_rejected_7024() {
    let Some(mut boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let wrapper_id = Pubkey::new_unique();
    {
        let pt = boot.pt.as_mut().unwrap();
        pt.prefer_bpf(false);
        pt.add_program(
            "vault_cpi_spoof_wrapper",
            wrapper_id,
            processor!(vault_cpi_spoof_wrapper_process),
        );
        pt.prefer_bpf(true);
    }
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;

    let real_msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &[0x11u8; 32],
        env.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );
    let forged_msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &[0xAAu8; 32],
        env.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );

    // (a) CPI-wrapper spoof with forged Merkle root in inner CPI payload.
    let forged_vault_ix = salvage_ix(
        env,
        &SalvageOpts {
            lp_amount: env.lp_burn_plan,
            cpi_authority: None,
            merkle_root: [0xAAu8; 32],
        },
        &forged_msg,
    );
    let spoof_precompile = snap_support::snapshot_attestation_ix(&boot.salvor, &real_msg, 1);
    let spoof_wrapper_forged =
        wrap_vault_cpi_spoof_ix(wrapper_id, 128, &real_msg, &forged_vault_ix);
    let err = send(
        &mut client,
        &boot.salvor,
        &[spoof_precompile, spoof_wrapper_forged],
    )
    .await
    .expect_err("CPI-wrapper spoof (forged msg) must fail");
    expect_custom_at(
        err,
        1,
        ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS,
        "CPI wrapper forged msg",
    );

    // (b) CPI-wrapper spoof even when inner payload is IDENTICAL to signed msg.
    let identical_vault_ix = salvage_ix(
        env,
        &SalvageOpts {
            lp_amount: env.lp_burn_plan,
            cpi_authority: None,
            merkle_root: [0x11u8; 32],
        },
        &real_msg,
    );
    let spoof_precompile_id = snap_support::snapshot_attestation_ix(&boot.salvor, &real_msg, 1);
    let spoof_wrapper_id = wrap_vault_cpi_spoof_ix(wrapper_id, 128, &real_msg, &identical_vault_ix);
    let err = send(
        &mut client,
        &boot.salvor,
        &[spoof_precompile_id, spoof_wrapper_id],
    )
    .await
    .expect_err("CPI-wrapper spoof (identical msg) must fail");
    expect_custom_at(
        err,
        1,
        ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS,
        "CPI wrapper identical msg",
    );

    // (c) Direct top-level salvage_pool with precompile verifying inline message
    //     at msg_ix_index == 0xFFFF (CUR_INSTRUCTION_INDEX) instead of ix 1.
    let inline_precompile = {
        let sig: [u8; 64] = boot
            .salvor
            .sign_message(&real_msg)
            .as_ref()
            .try_into()
            .unwrap();
        let mut d = Vec::with_capacity(112 + 192);
        d.push(1u8);
        d.push(0u8);
        d.extend_from_slice(&48u16.to_le_bytes()); // sig offset
        d.extend_from_slice(&0xFFFFu16.to_le_bytes()); // sig ix = self
        d.extend_from_slice(&16u16.to_le_bytes()); // pk offset
        d.extend_from_slice(&0xFFFFu16.to_le_bytes()); // pk ix = self
        d.extend_from_slice(&112u16.to_le_bytes()); // msg offset (inline)
        d.extend_from_slice(&192u16.to_le_bytes()); // msg size
        d.extend_from_slice(&0xFFFFu16.to_le_bytes()); // msg ix = self (bad!)
        d.extend_from_slice(boot.salvor.pubkey().as_ref());
        d.extend_from_slice(&sig);
        d.extend_from_slice(&real_msg);
        Instruction::new_with_bytes(snap_support::ed25519_id(), &d, vec![])
    };
    let err = send(
        &mut client,
        &boot.salvor,
        &[inline_precompile, identical_vault_ix.clone()],
    )
    .await
    .expect_err("inline msg_ix_index must fail");
    expect_custom_at(
        err,
        1,
        ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS,
        "inline msg_ix_index",
    );

    // (d) Direct top-level with shifted msg_offset (129) and size (191) —
    //     valid runtime signature over that slice so precompile PASSES.
    let shifted_sig: [u8; 64] = boot
        .salvor
        .sign_message(&identical_vault_ix.data[129..320])
        .as_ref()
        .try_into()
        .unwrap();
    let shifted_precompile = snap_support::ed25519_verify_ix(
        &shifted_sig,
        &boot.salvor.pubkey().to_bytes(),
        129,
        191,
        1,
    );
    let err = send(
        &mut client,
        &boot.salvor,
        &[shifted_precompile, identical_vault_ix.clone()],
    )
    .await
    .expect_err("shifted msg_offset/size must fail");
    expect_custom_at(
        err,
        1,
        ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS,
        "shifted msg_offset/size",
    );

    // (e) Direct top-level with num_signatures == 2 (both valid so runtime passes).
    let two_sig_precompile = {
        let sig: [u8; 64] = boot
            .salvor
            .sign_message(&real_msg)
            .as_ref()
            .try_into()
            .unwrap();
        let mut d = Vec::with_capacity(2 + 28 + 96);
        d.push(2u8); // num_signatures == 2 (bad!)
        d.push(0u8);
        for _ in 0..2 {
            d.extend_from_slice(&62u16.to_le_bytes()); // sig offset = 2 + 28 + 32
            d.extend_from_slice(&0xFFFFu16.to_le_bytes());
            d.extend_from_slice(&30u16.to_le_bytes()); // pk offset = 2 + 28
            d.extend_from_slice(&0xFFFFu16.to_le_bytes());
            d.extend_from_slice(&128u16.to_le_bytes());
            d.extend_from_slice(&192u16.to_le_bytes());
            d.extend_from_slice(&1u16.to_le_bytes());
        }
        d.extend_from_slice(boot.salvor.pubkey().as_ref());
        d.extend_from_slice(&sig);
        Instruction::new_with_bytes(snap_support::ed25519_id(), &d, vec![])
    };
    let err = send(
        &mut client,
        &boot.salvor,
        &[two_sig_precompile, identical_vault_ix.clone()],
    )
    .await
    .expect_err("num_signatures == 2 must fail");
    expect_custom_at(
        err,
        1,
        ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS,
        "num_signatures == 2",
    );

    // (f) Non-canonical pk_offset (17 instead of 16, valid runtime precompile).
    let noncanon_pk_precompile = {
        let sig: [u8; 64] = boot
            .salvor
            .sign_message(&real_msg)
            .as_ref()
            .try_into()
            .unwrap();
        let mut d = Vec::with_capacity(113);
        d.push(1u8);
        d.push(0u8);
        d.extend_from_slice(&49u16.to_le_bytes()); // sig offset shifted +1
        d.extend_from_slice(&0xFFFFu16.to_le_bytes());
        d.extend_from_slice(&17u16.to_le_bytes()); // pk offset shifted +1 (non-canonical)
        d.extend_from_slice(&0xFFFFu16.to_le_bytes());
        d.extend_from_slice(&128u16.to_le_bytes());
        d.extend_from_slice(&192u16.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.push(0u8); // padding byte before pk
        d.extend_from_slice(boot.salvor.pubkey().as_ref());
        d.extend_from_slice(&sig);
        Instruction::new_with_bytes(snap_support::ed25519_id(), &d, vec![])
    };
    let err = send(
        &mut client,
        &boot.salvor,
        &[noncanon_pk_precompile, identical_vault_ix],
    )
    .await
    .expect_err("non-canonical pk_offset must fail");
    expect_custom_at(
        err,
        1,
        ERR_INVALID_SNAPSHOT_ATTESTATION_OFFSETS,
        "non-canonical pk_offset",
    );

    assert_no_pool_pdas(&mut client, env, "CPI spoof and malformed offsets").await;
}

/// P1.3 (`7025`): wrong signer is rejected, and live `snapshot_oracle`
/// rotation via `update_protocol_config` immediately invalidates the old
/// oracle and accepts the new oracle.
#[tokio::test]
async fn p1_3_oracle_mismatch_and_live_rotation_7025() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, mut boot) = start(boot).await;
    let env = &boot.env1;
    let rogue = Keypair::new();
    let new_oracle = Keypair::new();
    let root = [0x33u8; 32];
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: root,
    };

    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;
    let msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &root,
        env.lp_supply,
        1,
        issued_slot,
        &slot_hash,
    );

    // Rogue signer -> 7025.
    let err = send_salvage_custom(&mut client, &boot.salvor, &rogue, env, &opts, &msg)
        .await
        .expect_err("rogue oracle must fail");
    expect_custom_at(err, 1, ERR_SNAPSHOT_ORACLE_MISMATCH, "rogue oracle");

    // Rotate snapshot_oracle via timelocked queue + 72h + execute.
    {
        let ctx = boot._ctx.as_mut().expect("context kept alive on Boot");
        snap_support::vault_timelocked_update_snapshot_oracle(
            ctx,
            vault_id(),
            &new_oracle.pubkey(),
            &boot.salvor,
        )
        .await;
        client = ctx.banks_client.clone();
    }

    let cfg = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &protocol_config_pda()).await.data[..],
    )
    .expect("config must deserialize");
    assert_eq!(cfg.snapshot_oracle, new_oracle.pubkey());

    // Old oracle (`boot.salvor`) is now rejected with 7025.
    let err = send_salvage_custom(&mut client, &boot.salvor, &boot.salvor, env, &opts, &msg)
        .await
        .expect_err("old oracle after rotation must fail");
    expect_custom_at(err, 1, ERR_SNAPSHOT_ORACLE_MISMATCH, "old oracle rotated");
    assert_no_pool_pdas(&mut client, env, "old oracle rejected").await;

    // New oracle succeeds (tx payer remains `boot.salvor`).
    send_salvage_custom(&mut client, &boot.salvor, &new_oracle, env, &opts, &msg)
        .await
        .expect("new oracle must succeed");
    assert_eq!(sealed_root(&mut client, &env.pool_registry).await, root);
}

/// P1.3 (`7026`): forged Merkle root, zero Merkle root, wrong domain tag,
/// mismatched pool/LP mint/AMM, and out-of-range attested `min_lp_burn_amount`
/// all revert with `SnapshotAttestationBindingMismatch` (7026).
#[tokio::test]
async fn p1_3_binding_mismatches_rejected_7026() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let env = &boot.env1;
    let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;
    let root_a = [0x44u8; 32];
    let root_b = [0x55u8; 32];

    let base_msg = |amm: &Pubkey, pool: &Pubkey, lp: &Pubkey, root: &[u8; 32], min_burn: u64| {
        snap_support::snapshot_msg(
            amm,
            pool,
            lp,
            root,
            env.lp_supply,
            min_burn,
            issued_slot,
            &slot_hash,
        )
    };

    let mut bad_domain_msg = base_msg(&RAYDIUM_V4_PROGRAM_ID, &env.pool, &env.lp_mint, &root_a, 1);
    bad_domain_msg[0..8].copy_from_slice(b"GY_SNAP2");

    let cases: Vec<(&str, [u8; 32], [u8; 192])> = vec![
        (
            "forged merkle root",
            root_b,
            base_msg(&RAYDIUM_V4_PROGRAM_ID, &env.pool, &env.lp_mint, &root_a, 1),
        ),
        (
            "zero merkle root",
            [0u8; 32],
            base_msg(
                &RAYDIUM_V4_PROGRAM_ID,
                &env.pool,
                &env.lp_mint,
                &[0u8; 32],
                1,
            ),
        ),
        ("wrong domain tag", root_a, bad_domain_msg),
        (
            "wrong lp_mint",
            root_a,
            base_msg(
                &RAYDIUM_V4_PROGRAM_ID,
                &env.pool,
                &Pubkey::new_unique(),
                &root_a,
                1,
            ),
        ),
        (
            "wrong pool_address",
            root_a,
            base_msg(
                &RAYDIUM_V4_PROGRAM_ID,
                &Pubkey::new_unique(),
                &env.lp_mint,
                &root_a,
                1,
            ),
        ),
        (
            "wrong amm_program_id",
            root_a,
            base_msg(&Pubkey::new_unique(), &env.pool, &env.lp_mint, &root_a, 1),
        ),
        (
            "attested min_lp_burn_amount == 0",
            root_a,
            base_msg(&RAYDIUM_V4_PROGRAM_ID, &env.pool, &env.lp_mint, &root_a, 0),
        ),
        (
            "attested min_lp_burn_amount > lp_supply",
            root_a,
            base_msg(
                &RAYDIUM_V4_PROGRAM_ID,
                &env.pool,
                &env.lp_mint,
                &root_a,
                env.lp_supply.checked_add(1).unwrap(),
            ),
        ),
        (
            "mismatched lp_total_supply_at_snapshot",
            root_a,
            snap_support::snapshot_msg(
                &RAYDIUM_V4_PROGRAM_ID,
                &env.pool,
                &env.lp_mint,
                &root_a,
                env.lp_supply.checked_add(1).unwrap(),
                1,
                issued_slot,
                &slot_hash,
            ),
        ),
    ];

    for (label, param_root, msg) in cases {
        let opts = SalvageOpts {
            lp_amount: env.lp_burn_plan,
            cpi_authority: None,
            merkle_root: param_root,
        };
        let err = send_salvage_custom(&mut client, &boot.salvor, &boot.salvor, env, &opts, &msg)
            .await
            .expect_err(label);
        expect_custom_at(err, 1, ERR_SNAPSHOT_ATTESTATION_BINDING_MISMATCH, label);
    }

    assert_no_pool_pdas(&mut client, env, "binding mismatches").await;
}

/// P1.3 (`7027`, `7028`, `7029`): `issued_slot == 0` / future slot -> `7029`,
/// tampered `slot_hash` -> `7028`, and slot aged out of `SlotHashes` -> `7027`.
#[tokio::test]
async fn p1_3_slot_hashes_freshness_7027_7028_7029() {
    let Some(boot) = build_genesis(vec![], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, mut boot) = start(boot).await;
    let env = &boot.env1;
    let root = [0x66u8; 32];
    let opts = SalvageOpts {
        lp_amount: env.lp_burn_plan,
        cpi_authority: None,
        merkle_root: root,
    };

    let (old_slot, old_hash) = snap_support::newest_slot_hash(&mut client).await;
    let now_slot = snap_support::read_clock_slot(&mut client).await;

    // 7029: issued_slot == 0.
    let zero_slot_msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &root,
        env.lp_supply,
        1,
        0,
        &old_hash,
    );
    let err = send_salvage_custom(
        &mut client,
        &boot.salvor,
        &boot.salvor,
        env,
        &opts,
        &zero_slot_msg,
    )
    .await
    .expect_err("issued_slot == 0 must fail");
    expect_custom_at(err, 1, ERR_SNAPSHOT_ATTESTATION_SLOT_INVALID, "slot 0");

    // 7029: future issued_slot.
    let future_slot_msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &root,
        env.lp_supply,
        1,
        now_slot + 10,
        &old_hash,
    );
    let err = send_salvage_custom(
        &mut client,
        &boot.salvor,
        &boot.salvor,
        env,
        &opts,
        &future_slot_msg,
    )
    .await
    .expect_err("future issued_slot must fail");
    expect_custom_at(err, 1, ERR_SNAPSHOT_ATTESTATION_SLOT_INVALID, "future slot");

    // 7028: tampered slot_hash for a live issued_slot.
    let mut bad_hash = old_hash;
    bad_hash[0] ^= 0xFF;
    let bad_hash_msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &root,
        env.lp_supply,
        1,
        old_slot,
        &bad_hash,
    );
    let err = send_salvage_custom(
        &mut client,
        &boot.salvor,
        &boot.salvor,
        env,
        &opts,
        &bad_hash_msg,
    )
    .await
    .expect_err("tampered slot_hash must fail");
    expect_custom_at(
        err,
        1,
        ERR_SNAPSHOT_ATTESTATION_SLOT_HASH_MISMATCH,
        "tampered slot_hash",
    );

    // 7027: age `old_slot` out of `SlotHashes` by stepping slot-by-slot.
    let ctx = boot._ctx.as_mut().expect("context kept alive on Boot");
    let mut aged_out = false;
    for s in (now_slot + 1)..=(now_slot + 530) {
        ctx.warp_to_slot(s).expect("warp slot forward");
        if s >= now_slot + 512 {
            let sh = ctx
                .banks_client
                .get_account(slot_hashes_sysvar::id())
                .await
                .unwrap()
                .expect("SlotHashes sysvar missing");
            if grave_vault::attestation::slot_hash_lookup(&sh.data, old_slot).is_none() {
                aged_out = true;
                break;
            }
        }
    }
    assert!(aged_out, "old_slot {old_slot} must age out of SlotHashes");
    let mut client = ctx.banks_client.clone();
    assert!(old_slot < snap_support::read_clock_slot(&mut client).await);

    let stale_msg = snap_support::snapshot_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &env.pool,
        &env.lp_mint,
        &root,
        env.lp_supply,
        1,
        old_slot,
        &old_hash,
    );
    let err = send_salvage_custom(
        &mut client,
        &boot.salvor,
        &boot.salvor,
        env,
        &opts,
        &stale_msg,
    )
    .await
    .expect_err("stale issued_slot must fail");
    expect_custom_at(err, 1, ERR_SNAPSHOT_ATTESTATION_STALE, "stale slot");
    assert_no_pool_pdas(&mut client, env, "freshness rejections").await;

    // Positive control: fresh SlotHashes entry after warp succeeds.
    send_salvage(&mut client, &boot.salvor, env, &opts)
        .await
        .expect("fresh attestation after warp must succeed");
    assert_eq!(sealed_root(&mut client, &env.pool_registry).await, root);
}

/// P1.3 (`7030`): enforces both the untouched default `min_lp_burn_bps = 100`
/// (1.00%) ceiling floor AND oracle-attested `min_lp_burn_amount` when higher,
/// closing 1-LP-unit griefing at exact single-unit boundaries.
#[tokio::test]
async fn p1_3_min_lp_burn_floor_default_and_attested_7030() {
    let Some(manifest) = load_manifest() else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (_, pool_acct) = load_real_account(&manifest["accounts"], "pool");
    let amm_lp_amount = read_u64(&pool_acct.data, AMM_LP_AMOUNT_OFF);
    let (_, lp_mint_acct) = load_real_account(&manifest["accounts"], "lp_mint");
    let lp_supply = mint_supply(&lp_mint_acct);
    let default_floor = ((lp_supply as u128 * 100).div_ceil(10_000) as u64).max(1);
    let attested_floor = default_floor.checked_add(500).unwrap();
    assert!(
        attested_floor < amm_lp_amount,
        "attested_floor {attested_floor} must be < amm_lp_amount {amm_lp_amount}"
    );
    let salvor_lp_fund = attested_floor + 1_000;

    // Subtest A: untouched default 100 bps floor (consumes start_with_defaults).
    {
        let salvor = Keypair::new();
        let env_tmp = PoolEnv::load(&manifest, &salvor);
        let extra = vec![(
            env_tmp.salvor_lp_ata,
            forged_token_account(&env_tmp.lp_mint, &salvor.pubkey(), salvor_lp_fund),
        )];
        let Some(boot) = build_genesis(extra, salvor, &scanner_id()) else {
            skip_or_fail!("required fork fixture ELF(s) missing");
        };
        let (mut client, boot) = start_with_defaults(boot).await;
        let env = &boot.env1;

        let cfg = grave_vault::state::ProtocolConfig::try_deserialize(
            &mut &acct(&mut client, &protocol_config_pda()).await.data[..],
        )
        .expect("config must deserialize");
        assert_eq!(cfg.min_lp_burn_bps, 100, "default floor must stay 100 bps");

        let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;
        let root = [0x77u8; 32];
        let msg = snap_support::snapshot_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &env.pool,
            &env.lp_mint,
            &root,
            env.lp_supply,
            1,
            issued_slot,
            &slot_hash,
        );

        // 1-LP-unit griefing -> 7030.
        let err = send_salvage_custom(
            &mut client,
            &boot.salvor,
            &boot.salvor,
            env,
            &SalvageOpts {
                lp_amount: 1,
                cpi_authority: None,
                merkle_root: root,
            },
            &msg,
        )
        .await
        .expect_err("1-LP-unit griefing must fail under default 100 bps floor");
        expect_custom_at(err, 1, ERR_INSUFFICIENT_LP_BURN, "1-LP-unit griefing");

        // Exact single-unit below default 100 bps floor -> 7030.
        let err = send_salvage_custom(
            &mut client,
            &boot.salvor,
            &boot.salvor,
            env,
            &SalvageOpts {
                lp_amount: default_floor - 1,
                cpi_authority: None,
                merkle_root: root,
            },
            &msg,
        )
        .await
        .expect_err("default_floor - 1 must fail");
        expect_custom_at(err, 1, ERR_INSUFFICIENT_LP_BURN, "default_floor - 1");
        assert_no_pool_pdas(&mut client, env, "default floor rejected").await;

        // Exact threshold -> PASS.
        send_salvage_custom(
            &mut client,
            &boot.salvor,
            &boot.salvor,
            env,
            &SalvageOpts {
                lp_amount: default_floor,
                cpi_authority: None,
                merkle_root: root,
            },
            &msg,
        )
        .await
        .expect("exact default_floor must succeed");
        assert_eq!(sealed_root(&mut client, &env.pool_registry).await, root);
    }

    // Subtest B: oracle-attested min_lp_burn_amount > default 100 bps floor.
    {
        let salvor = Keypair::new();
        let env_tmp = PoolEnv::load(&manifest, &salvor);
        let extra = vec![(
            env_tmp.salvor_lp_ata,
            forged_token_account(&env_tmp.lp_mint, &salvor.pubkey(), salvor_lp_fund),
        )];
        let Some(boot) = build_genesis(extra, salvor, &scanner_id()) else {
            skip_or_fail!("required fork fixture ELF(s) missing");
        };
        let (mut client, boot) = start_with_defaults(boot).await;
        let env = &boot.env1;

        let (issued_slot, slot_hash) = snap_support::newest_slot_hash(&mut client).await;
        let root = [0x88u8; 32];
        let msg = snap_support::snapshot_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &env.pool,
            &env.lp_mint,
            &root,
            env.lp_supply,
            attested_floor,
            issued_slot,
            &slot_hash,
        );

        // Satisfies config bps (default_floor) but fails attested floor -> 7030.
        let err = send_salvage_custom(
            &mut client,
            &boot.salvor,
            &boot.salvor,
            env,
            &SalvageOpts {
                lp_amount: default_floor,
                cpi_authority: None,
                merkle_root: root,
            },
            &msg,
        )
        .await
        .expect_err("default_floor below attested_floor must fail");
        expect_custom_at(
            err,
            1,
            ERR_INSUFFICIENT_LP_BURN,
            "default_floor < attested_floor",
        );

        // Exact single-unit below attested_floor -> 7030.
        let err = send_salvage_custom(
            &mut client,
            &boot.salvor,
            &boot.salvor,
            env,
            &SalvageOpts {
                lp_amount: attested_floor - 1,
                cpi_authority: None,
                merkle_root: root,
            },
            &msg,
        )
        .await
        .expect_err("attested_floor - 1 must fail");
        expect_custom_at(err, 1, ERR_INSUFFICIENT_LP_BURN, "attested_floor - 1");
        assert_no_pool_pdas(&mut client, env, "attested floor rejected").await;

        // Exact attested_floor -> PASS.
        send_salvage_custom(
            &mut client,
            &boot.salvor,
            &boot.salvor,
            env,
            &SalvageOpts {
                lp_amount: attested_floor,
                cpi_authority: None,
                merkle_root: root,
            },
            &msg,
        )
        .await
        .expect("exact attested_floor must succeed");
        assert_eq!(sealed_root(&mut client, &env.pool_registry).await, root);
    }
}

// =====================================================================
// P1.7 (OD-4 Option A / DR-015): Live SBF VM Treasury Pre-Seed / Withdraw,
// 2-Step Authority Transfer, 72h Timelock Queue/Execute/Cancel & Floors
// =====================================================================

async fn send_signers(
    client: &mut BanksClient,
    payer: &Keypair,
    signers: &[&Keypair],
    ixs: &[Instruction],
) -> Result<(), BanksClientError> {
    let bh = client.get_latest_blockhash().await.unwrap();
    let mut all: Vec<&Keypair> = vec![payer];
    for s in signers {
        if s.pubkey() != payer.pubkey() {
            all.push(*s);
        }
    }
    let tx = Transaction::new_signed_with_payer(ixs, Some(&payer.pubkey()), &all, bh);
    client.process_transaction(tx).await
}

/// P1.7 (`OBS-04` + `7031`): `initialize` tops up `protocol_treasury` to the
/// 0-byte rent-exempt minimum (even if pre-dusted with 1 lamport); after a
/// salvage, `withdraw_protocol_treasury` enforces authority (`7000`),
/// amount/destination bounds (`7022`), the rent-exempt floor (`7031`), and
/// leaves `lp_holder_pool_vault` completely untouched.
#[tokio::test]
async fn p1_7_obs04_treasury_preseeded_and_withdraw_7031() {
    let treasury = snap_support::protocol_treasury_pda(vault_id());
    let attacker = funded_wallet(LAMPORTS_PER_SOL);
    let dest = Keypair::new().pubkey();
    // Pre-dust protocol_treasury with 1 lamport to prove initialize tops up
    // only the deficit (rent0 - 1) and lands at exact rent0.
    let dust_acct = Account {
        lamports: 1,
        data: vec![],
        owner: system_program::ID,
        executable: false,
        rent_epoch: u64::MAX,
    };
    let Some(boot) = build_genesis(
        vec![attacker.1, (treasury, dust_acct)],
        Keypair::new(),
        &scanner_id(),
    ) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, boot) = start(boot).await;
    let attacker = attacker.0;
    let env = &boot.env1;
    let rent0 = Rent::default().minimum_balance(0);

    assert_eq!(
        acct(&mut client, &treasury).await.lamports,
        rent0,
        "OBS-04: initialize must top up pre-dusted protocol_treasury to exact rent0"
    );

    // Execute a real salvage so protocol_treasury receives protocol_share.
    send_salvage(
        &mut client,
        &boot.salvor,
        env,
        &SalvageOpts {
            lp_amount: env.lp_burn_plan,
            cpi_authority: None,
            merkle_root: [0x91u8; 32],
        },
    )
    .await
    .expect("salvage must succeed");

    let treasury_after_salvage = acct(&mut client, &treasury).await.lamports;
    let protocol_share = treasury_after_salvage
        .checked_sub(rent0)
        .expect("treasury must hold at least rent0");
    assert!(
        protocol_share > 0,
        "salvage must deposit positive protocol_share"
    );
    let lp_vault_before = acct(&mut client, &env.lp_holder_pool_vault).await.lamports;

    // Wrong signer -> 7000.
    let err = send(
        &mut client,
        &attacker,
        &[snap_support::vault_withdraw_protocol_treasury_ix(
            vault_id(),
            &attacker.pubkey(),
            &dest,
            1,
        )],
    )
    .await
    .expect_err("non-authority treasury withdraw must fail");
    expect_custom_at(err, 0, ERR_UNAUTHORIZED, "treasury withdraw wrong signer");

    // Zero amount and self dest -> 7022; default dest (SystemProgram ID,
    // NativeLoader-owned) is rejected even earlier by Anchor's SystemAccount
    // constraint with AccountNotSystemOwned (3011).
    for (label, d, amt, want) in [
        ("zero amount", dest, 0, ERR_INVARIANT_VIOLATION),
        ("default dest", Pubkey::default(), 1, 3011),
        ("self dest", treasury, 1, ERR_INVARIANT_VIOLATION),
    ] {
        let err = send(
            &mut client,
            &boot.salvor,
            &[snap_support::vault_withdraw_protocol_treasury_ix(
                vault_id(),
                &boot.salvor.pubkey(),
                &d,
                amt,
            )],
        )
        .await
        .expect_err(label);
        expect_custom_at(err, 0, want, label);
    }

    // 1 lamport above max_withdrawable (would dip below rent0) -> 7031.
    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_withdraw_protocol_treasury_ix(
            vault_id(),
            &boot.salvor.pubkey(),
            &dest,
            protocol_share + 1,
        )],
    )
    .await
    .expect_err("withdraw below rent0 must fail");
    expect_custom_at(
        err,
        0,
        ERR_INSUFFICIENT_TREASURY_BALANCE,
        "withdraw below rent0",
    );

    // Exact max_withdrawable -> PASS, leaves rent0 and leaves LP bucket untouched.
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_withdraw_protocol_treasury_ix(
            vault_id(),
            &boot.salvor.pubkey(),
            &dest,
            protocol_share,
        )],
    )
    .await
    .expect("exact max_withdrawable must succeed");
    assert_eq!(acct(&mut client, &dest).await.lamports, protocol_share);
    assert_eq!(acct(&mut client, &treasury).await.lamports, rent0);
    assert_eq!(
        acct(&mut client, &env.lp_holder_pool_vault).await.lamports,
        lp_vault_before,
        "Charter: lp_holder_pool_vault must be untouched by treasury withdrawal"
    );

    // At floor, even 1 lamport fails -> 7031.
    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_withdraw_protocol_treasury_ix(
            vault_id(),
            &boot.salvor.pubkey(),
            &dest,
            1,
        )],
    )
    .await
    .expect_err("withdraw at rent floor must fail");
    expect_custom_at(
        err,
        0,
        ERR_INSUFFICIENT_TREASURY_BALANCE,
        "withdraw at rent floor",
    );
}

/// P1.7 (`GOV-001` — `7014`, `7032`, `7033`): full 2-step `pending_authority`
/// transfer lifecycle with 72h on-chain timelock and immediate `emergency_pause`.
#[tokio::test]
async fn p1_7_vault_two_step_authority_and_timelock_7014_7032_7033() {
    let new_auth = funded_wallet(LAMPORTS_PER_SOL);
    let stranger = funded_wallet(LAMPORTS_PER_SOL);
    let Some(boot) = build_genesis(vec![new_auth.1, stranger.1], Keypair::new(), &scanner_id())
    else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut client, mut boot) = start_with_defaults(boot).await;
    let new_auth = new_auth.0;
    let stranger = stranger.0;
    let config = protocol_config_pda();

    // None pending -> 7033.
    let err = send(
        &mut client,
        &new_auth,
        &[snap_support::accept_authority_ix(
            vault_id(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect_err("accept with none pending must fail");
    expect_custom_at(
        err,
        0,
        ERR_NO_PENDING_AUTHORITY_TRANSFER,
        "accept none pending",
    );

    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::cancel_authority_transfer_ix(
            vault_id(),
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect_err("cancel with none pending must fail");
    expect_custom_at(
        err,
        0,
        ERR_NO_PENDING_AUTHORITY_TRANSFER,
        "cancel none pending",
    );

    // Default or self -> 7022; wrong signer -> 7000.
    for (label, target) in [
        ("default new_authority", Pubkey::default()),
        ("self new_authority", boot.salvor.pubkey()),
    ] {
        let err = send(
            &mut client,
            &boot.salvor,
            &[snap_support::propose_authority_ix(
                vault_id(),
                &boot.salvor.pubkey(),
                &target,
            )],
        )
        .await
        .expect_err(label);
        expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, label);
    }
    let err = send(
        &mut client,
        &stranger,
        &[snap_support::propose_authority_ix(
            vault_id(),
            &stranger.pubkey(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect_err("wrong signer propose must fail");
    expect_custom_at(err, 0, ERR_UNAUTHORIZED, "wrong signer propose");

    // Propose -> pending set with eta = now + 72h.
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::propose_authority_ix(
            vault_id(),
            &boot.salvor.pubkey(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect("propose_authority must succeed");

    let cfg = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &config).await.data[..],
    )
    .unwrap();
    assert_eq!(cfg.pending_authority, new_auth.pubkey());

    // Duplicate propose -> 7032.
    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::propose_authority_ix(
            vault_id(),
            &boot.salvor.pubkey(),
            &stranger.pubkey(),
        )],
    )
    .await
    .expect_err("duplicate propose must fail");
    expect_custom_at(err, 0, ERR_AUTHORITY_TRANSFER_PENDING, "duplicate propose");

    // Wrong signer accept -> 7000; early accept by pending -> 7014.
    let err = send(
        &mut client,
        &stranger,
        &[snap_support::accept_authority_ix(
            vault_id(),
            &stranger.pubkey(),
        )],
    )
    .await
    .expect_err("wrong signer accept must fail");
    expect_custom_at(err, 0, ERR_UNAUTHORIZED, "wrong signer accept");

    {
        let ctx = boot._ctx.as_mut().unwrap();
        let now = snap_support::read_clock_ts(ctx).await;
        snap_support::advance_clock_seconds(ctx, cfg.pending_authority_eta - now - 1).await;
        client = ctx.banks_client.clone();
    }
    let err = send(
        &mut client,
        &new_auth,
        &[snap_support::accept_authority_ix(
            vault_id(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect_err("accept at eta - 1 must fail");
    expect_custom_at(err, 0, ERR_TIMELOCK_NOT_ELAPSED, "accept at eta - 1");

    // Cancel clears pending state; re-propose and accept at eta.
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::cancel_authority_transfer_ix(
            vault_id(),
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect("cancel must succeed");
    let cfg_cancelled = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &config).await.data[..],
    )
    .unwrap();
    assert_eq!(cfg_cancelled.pending_authority, Pubkey::default());
    assert_eq!(cfg_cancelled.pending_authority_eta, 0);

    send(
        &mut client,
        &boot.salvor,
        &[snap_support::propose_authority_ix(
            vault_id(),
            &boot.salvor.pubkey(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect("re-propose must succeed");
    {
        let ctx = boot._ctx.as_mut().unwrap();
        snap_support::advance_clock_seconds(ctx, snap_support::TIMELOCK_72H_SECONDS).await;
        client = ctx.banks_client.clone();
    }
    send(
        &mut client,
        &new_auth,
        &[snap_support::accept_authority_ix(
            vault_id(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect("accept at eta must succeed");
    let cfg_final = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &config).await.data[..],
    )
    .unwrap();
    assert_eq!(cfg_final.authority, new_auth.pubkey());
    assert_eq!(cfg_final.pending_authority, Pubkey::default());
    assert_eq!(cfg_final.pending_authority_eta, 0);

    // Old authority locked out; new authority can emergency_pause immediately.
    let err = send(
        &mut client,
        &boot.salvor,
        &[pause_ix(&config, &boot.salvor.pubkey(), true)],
    )
    .await
    .expect_err("old authority must be rejected");
    expect_custom_at(err, 0, ERR_UNAUTHORIZED, "old authority pause");

    send(
        &mut client,
        &new_auth,
        &[pause_ix(&config, &new_auth.pubkey(), true)],
    )
    .await
    .expect("new authority must emergency_pause immediately");
}

/// P1.7 (`GOV-001` + Mainnet floors): queue/execute/cancel config timelock,
/// initialize bounds, and authority-transfer stale-proposal invalidation.
#[tokio::test]
async fn p1_7_vault_config_timelock_queue_execute_cancel_and_floors() {
    let new_auth = funded_wallet(LAMPORTS_PER_SOL);
    let Some(mut boot) = build_genesis(vec![new_auth.1], Keypair::new(), &scanner_id()) else {
        skip_or_fail!(
            "required fork fixture ELF(s) missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let new_auth = new_auth.0;
    let config = protocol_config_pda();
    let payer = boot.salvor.pubkey();

    let init_custom = |slippage: u16, timelock: i64| {
        let mut data = anchor_disc("initialize").to_vec();
        data.extend_from_slice(payer.as_ref());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&slippage.to_le_bytes());
        data.extend_from_slice(&u64::MAX.to_le_bytes());
        data.extend_from_slice(&timelock.to_le_bytes());
        Instruction::new_with_bytes(
            vault_id(),
            &data,
            vec![
                AccountMeta::new(config, false),
                AccountMeta::new(payer, true),
                AccountMeta::new_readonly(system_program::ID, false),
                AccountMeta::new(snap_support::protocol_treasury_pda(vault_id()), false),
            ],
        )
    };

    let mut ctx = boot.pt.take().unwrap().start_with_context().await;
    let slot = snap_support::read_clock_slot(&mut ctx.banks_client).await;
    ctx.warp_to_slot(slot + 1).expect("warp to usable slot");
    let mut client = ctx.banks_client.clone();

    // Initialize floor checks.
    let err = send(&mut client, &boot.salvor, &[init_custom(1_001, 0)])
        .await
        .expect_err("slippage > 1_000 must fail");
    expect_custom_at(err, 0, ERR_SLIPPAGE_EXCEEDED, "init slippage 1_001");
    let err = send(&mut client, &boot.salvor, &[init_custom(0, 259_199)])
        .await
        .expect_err("timelock < 72h must fail");
    expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, "init timelock 259_199");
    let err = send(&mut client, &boot.salvor, &[init_custom(0, 2_592_001)])
        .await
        .expect_err("timelock > 30d must fail");
    expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, "init timelock 2_592_001");

    // Valid initialize.
    send(&mut client, &boot.salvor, &[init_custom(0, 0)])
        .await
        .expect("valid init must succeed");

    // Queue rejections: all-None (7022), slippage 0/1_001 (7007), timelock out-of-range (7022), wrong signer (7000).
    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_queue_config_update_ix(
            vault_id(),
            &payer,
            &[0u8; 9],
        )],
    )
    .await
    .expect_err("noop queue must fail");
    expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, "noop queue");

    for bad_slip in [0u16, 1_001] {
        let mut p = vec![0u8; 4]; // 3 shares + priority_fee
        p.push(1);
        p.extend_from_slice(&bad_slip.to_le_bytes());
        p.extend_from_slice(&[0u8; 4]); // dust, timelock, oracle, min_lp_burn
        let err = send(
            &mut client,
            &boot.salvor,
            &[snap_support::vault_queue_config_update_ix(
                vault_id(),
                &payer,
                &p,
            )],
        )
        .await
        .expect_err("bad slippage queue must fail");
        expect_custom_at(err, 0, ERR_SLIPPAGE_EXCEEDED, "bad slippage queue");
    }

    for bad_tl in [259_199i64, 2_592_001i64] {
        let mut p = vec![0u8; 6]; // 3 shares + priority_fee + slippage + dust
        p.push(1);
        p.extend_from_slice(&bad_tl.to_le_bytes());
        p.extend_from_slice(&[0u8; 2]); // oracle, min_lp_burn
        let err = send(
            &mut client,
            &boot.salvor,
            &[snap_support::vault_queue_config_update_ix(
                vault_id(),
                &payer,
                &p,
            )],
        )
        .await
        .expect_err("bad timelock queue must fail");
        expect_custom_at(err, 0, ERR_INVARIANT_VIOLATION, "bad timelock queue");
    }

    let err = send(
        &mut client,
        &new_auth,
        &[snap_support::vault_queue_config_update_ix(
            vault_id(),
            &new_auth.pubkey(),
            &snap_support::vault_min_lp_burn_params(250),
        )],
    )
    .await
    .expect_err("wrong signer queue must fail");
    expect_custom_at(err, 0, ERR_UNAUTHORIZED, "wrong signer queue");

    // Valid queue -> duplicate fails -> early execute 7014 -> cancel closes PDA.
    let pending_pda = snap_support::pending_config_update_pda(vault_id());
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_queue_config_update_ix(
            vault_id(),
            &payer,
            &snap_support::vault_min_lp_burn_params(250),
        )],
    )
    .await
    .expect("queue must succeed");
    assert!(maybe_acct(&mut client, &pending_pda).await.is_some());

    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_queue_config_update_ix(
            vault_id(),
            &payer,
            &snap_support::vault_min_lp_burn_params(300),
        )],
    )
    .await
    .expect_err("duplicate queue must fail");
    expect_any_failure(err, "duplicate queue init collision");

    snap_support::advance_clock_seconds(&mut ctx, snap_support::TIMELOCK_72H_SECONDS - 1).await;
    client = ctx.banks_client.clone();
    let err = send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_execute_config_update_ix(
            vault_id(),
            &payer,
        )],
    )
    .await
    .expect_err("execute at eta - 1 must fail");
    expect_custom_at(err, 0, ERR_TIMELOCK_NOT_ELAPSED, "execute at eta - 1");

    send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_cancel_config_update_ix(
            vault_id(),
            &payer,
        )],
    )
    .await
    .expect("cancel must succeed");
    assert!(maybe_acct(&mut client, &pending_pda).await.is_none());

    // Re-queue, advance +72h, execute -> applies cleanly and closes PDA.
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_queue_config_update_ix(
            vault_id(),
            &payer,
            &snap_support::vault_min_lp_burn_params(250),
        )],
    )
    .await
    .unwrap();
    snap_support::advance_clock_seconds(&mut ctx, snap_support::TIMELOCK_72H_SECONDS).await;
    client = ctx.banks_client.clone();
    send(
        &mut client,
        &boot.salvor,
        &[snap_support::vault_execute_config_update_ix(
            vault_id(),
            &payer,
        )],
    )
    .await
    .expect("execute at eta must succeed");
    assert!(maybe_acct(&mut client, &pending_pda).await.is_none());
    let cfg_exec = grave_vault::state::ProtocolConfig::try_deserialize(
        &mut &acct(&mut client, &config).await.data[..],
    )
    .unwrap();
    assert_eq!(cfg_exec.min_lp_burn_bps, 250);

    // Authority-transfer invalidation: old authority queues update, transfers
    // authority to new_auth, new_auth cannot execute stale proposal (7000) but
    // CAN cancel it cleanly.
    send_signers(
        &mut client,
        &boot.salvor,
        &[&boot.salvor],
        &[
            snap_support::vault_queue_config_update_ix(
                vault_id(),
                &payer,
                &snap_support::vault_min_lp_burn_params(500),
            ),
            snap_support::propose_authority_ix(vault_id(), &payer, &new_auth.pubkey()),
        ],
    )
    .await
    .expect("queue + propose must succeed");
    snap_support::advance_clock_seconds(&mut ctx, snap_support::TIMELOCK_72H_SECONDS).await;
    client = ctx.banks_client.clone();
    send(
        &mut client,
        &new_auth,
        &[snap_support::accept_authority_ix(
            vault_id(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect("accept authority must succeed");
    let err = send(
        &mut client,
        &new_auth,
        &[snap_support::vault_execute_config_update_ix(
            vault_id(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect_err("stale proposal from prior authority must fail");
    expect_custom_at(err, 0, ERR_UNAUTHORIZED, "stale proposal execute");
    send(
        &mut client,
        &new_auth,
        &[snap_support::vault_cancel_config_update_ix(
            vault_id(),
            &new_auth.pubkey(),
        )],
    )
    .await
    .expect("new authority must cancel stale proposal");
    assert!(maybe_acct(&mut client, &pending_pda).await.is_none());
}
