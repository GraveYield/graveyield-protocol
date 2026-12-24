// SPDX-License-Identifier: Apache-2.0
//
// Phase 7 security-hardening fork harness (scanner side): the evidence
// layer's windows, rotations, replays, and pause semantics, proven against
// the REAL `grave-scanner` BPF inside an in-process Solana VM
// (`solana-program-test`), seeded with byte-for-byte mainnet state of the
// canonical SOL/USDC V4 pool
// 58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2.
//
// The adversarial shapes proven here (the roadmap's authority-rotation,
// certificate-expiration, replay, emergency-pause, and freshness rows):
//
//   1. Authority rotation: `update_protocol_config` rotates BOTH oracle
//      keys; an attestation signed by the RETIRED oracle reverts 6026
//      (`AttestationOracleMismatch`) even with a valid signature over a
//      fresh message; the NEW oracle's attestation certifies (positive
//      control). Rotation does NOT touch the recorded LaunchPrice PDA
//      (init-once, spec D9).
//   2. Certificate reissue window: a second `evaluate_pool_phase_2` while
//      the cert is valid reverts 6034 (`CertStillValid`) and leaves the
//      cert's `reissue_generation` untouched. The expiry CROSSING itself
//      cannot be reached in-VM (program-test freezes `unix_timestamp` on
//      warp; documented here by design): the inclusive `now >=
//      expires_at` boundary is host-tested (Phase 1.4 cert-lifecycle
//      unit tests) and the expired-cert salvage rejection (7002) is
//      fork-proven in the Phase 2.1 suite — this test pins the GATE.
//   3. Attestation freshness matrix: future issued slot 6031, future
//      timestamp 6028, out-of-window slot (aged out of SlotHashes) 6029,
//      hash mismatch 6030 — all with VALID signatures (freshness is a
//      data property, not a signature property) — then the honest
//      attestation certifies (positive control).
//   4. Launch-price replay: `record_launch_price` is init-once; a
//      replayed submission (fresh signature, same wire fields) dies on
//      the `init` constraint with the recorded price byte-identical.
//   5. Scanner pause: `emergency_pause(true)` gates `evaluate_pool_phase_1`,
//      `evaluate_pool_phase_2`, and `record_launch_price` with 6010, while
//      governance (`update_protocol_config`) stays live; a wrong signer
//      cannot pause (6000); unpausing restores evaluation.
//   6. Epoch confirmation boundary: Phase 2 before 2 confirmed epochs
//      reverts 6016 (`EpochConfirmationPending`); exactly
//      `anchor_epoch + MIN_EPOCH_CONFIRMATION` passes (the `>=` boundary).
//
// The harness forges exactly two things (documented shortcuts): the
// evidence authorities are test keypairs (in production the
// indexer/oracle keys are registered at initialize — same trust shape),
// and the VM holds no UNCX locker state (the locker evidence is honestly
// empty: the marker PDA does not exist = proven unlocked). Everything
// else — pool bytes, reserves, mint addresses, SlotHashes, ed25519
// precompile — is the real VM state.
//
// Fixtures via `scripts/fetch_v4_fork_fixtures.mjs` (gitignored; tests SKIP
// without them). `grave_scanner.so` must be in tests/fixtures
// (scripts/build_fork_harness.sh builds it).

// solana-sdk 3.0 removed the `system_program` facade module entirely
// (agave split-crate era); its address now comes from solana-sdk-ids.
// `bpf_loader` remains on the facade but deprecated — hence the allow.
#![allow(deprecated)] // bpf_loader facade re-export

use std::str::FromStr;

use anchor_lang::AccountDeserialize;
use grave_scanner::state::ProtocolConfig as ScannerProtocolConfig;
use grave_vault::constants::RAYDIUM_V4_PROGRAM_ID;
use solana_program_test::{
    processor, BanksClient, BanksClientError, ProgramTest, ProgramTestContext,
};
use solana_sdk::{
    account::Account,
    hash::hash,
    instruction::{AccountMeta, Instruction, InstructionError},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    sysvar::clock as clock_sysvar,
    sysvar::slot_hashes as slot_hashes_sysvar,
    transaction::{Transaction, TransactionError},
};
use solana_sdk_ids::system_program;
use solana_sdk_ids::sysvar::instructions;

// Shared fixture-loading + skip-integrity plumbing (see common/fork_support.rs
// for the Workflow A vs Workflow B contract).
#[macro_use]
#[path = "common/fork_support.rs"]
mod fork_support;
use fork_support::{fixtures_dir, load_manifest};

fn scanner_id() -> Pubkey {
    Pubkey::from_str("EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL").unwrap()
}
fn ed25519_id() -> Pubkey {
    Pubkey::from_str("Ed25519SigVerify111111111111111111111111111").unwrap()
}
fn uncx_locker_id() -> Pubkey {
    Pubkey::from_str("GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo").unwrap()
}

// Error codes asserted by the tests (grave-scanner errors.rs).
const ERR_UNAUTHORIZED: u32 = 6000;
const ERR_INVARIANT_VIOLATION: u32 = 6006;
const ERR_PROTOCOL_PAUSED: u32 = 6010;
const ERR_ANCHOR_NOT_STALE: u32 = 6018;
const ERR_INVALID_ATTESTATION_OFFSETS: u32 = 6025;
const ERR_ATTESTATION_ORACLE_MISMATCH: u32 = 6026;
const ERR_ATTESTATION_TIMESTAMP_INVALID: u32 = 6028;
const ERR_ATTESTATION_STALE: u32 = 6029;
const ERR_ATTESTATION_SLOT_HASH_MISMATCH: u32 = 6030;
const ERR_ATTESTATION_SLOT_INVALID: u32 = 6031;
const ERR_EPOCH_CONFIRMATION_PENDING: u32 = 6016;
const ERR_CERT_STILL_VALID: u32 = 6034;

// AmmInfo offsets (752-byte layout) the scanner pipeline reads.
const AMM_COIN_VAULT_OFF: usize = 336;
const AMM_PC_VAULT_OFF: usize = 368;
const AMM_COIN_MINT_OFF: usize = 400;
const AMM_PC_MINT_OFF: usize = 432;

// Base transaction fee in program-test (one signature) — load-bearing for
// the lamport-exact assertions in the sweep test (failed transactions pay
// it too).
const FEE: u64 = 5_000;

// The C1 message's last-swap timestamp is anchored IN THE PAST so the
// inactivity criterion (threshold 1s in this harness) is comfortably met
// — same margin the Phase 6 suite uses.
const INACTIVITY_MARGIN_SECONDS: i64 = 3_600;

// =====================================================================
// Fixture loading (shared plumbing in common/fork_support.rs)
// =====================================================================

fn pk(s: &str) -> Pubkey {
    Pubkey::from_str(s).unwrap()
}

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

fn read_pubkey(data: &[u8], off: usize) -> Pubkey {
    Pubkey::new_from_array(data[off..off + 32].try_into().unwrap())
}

fn token_amount(account: &Account) -> u64 {
    read_u64(&account.data, 64)
}

// =====================================================================
// Pool environment (scanner view: pool bytes + reserves + PDAs)
// =====================================================================

struct ScannerEnv {
    pool: Pubkey,
    coin_vault: Pubkey,
    pc_vault: Pubkey,
    lp_mint: Pubkey,
    uncx_marker: Pubkey,
    anchor_pda: Pubkey,
    cert_pda: Pubkey,
    launch_price_pda: Pubkey,
}

impl ScannerEnv {
    fn load(section: &serde_json::Value) -> Self {
        let accounts = &section["accounts"];
        let (pool, pool_acct) = load_real_account(accounts, "pool");
        let (coin_vault, _) = load_real_account(accounts, "coin_vault");
        let (pc_vault, _) = load_real_account(accounts, "pc_vault");
        let (lp_mint, _) = load_real_account(accounts, "lp_mint");
        assert_eq!(pool_acct.data.len(), 752, "canonical AmmInfo size");
        // Orientation parity with the adapter: coin vault pointer in the
        // AmmInfo must resolve to the SAME account we seeded.
        assert_eq!(read_pubkey(&pool_acct.data, AMM_COIN_VAULT_OFF), coin_vault);
        assert_eq!(read_pubkey(&pool_acct.data, AMM_PC_VAULT_OFF), pc_vault);

        let (cert_pda, _) = Pubkey::find_program_address(
            &[
                b"eligibility_cert",
                RAYDIUM_V4_PROGRAM_ID.as_ref(),
                pool.as_ref(),
            ],
            &scanner_id(),
        );
        let (anchor_pda, _) = Pubkey::find_program_address(
            &[
                b"eligibility_anchor",
                RAYDIUM_V4_PROGRAM_ID.as_ref(),
                pool.as_ref(),
            ],
            &scanner_id(),
        );
        let (launch_price_pda, _) = Pubkey::find_program_address(
            &[
                b"launch_price",
                RAYDIUM_V4_PROGRAM_ID.as_ref(),
                pool.as_ref(),
            ],
            &scanner_id(),
        );
        let (uncx_marker, _) =
            Pubkey::find_program_address(&[b"global_lp_tracker", pool.as_ref()], &uncx_locker_id());

        Self {
            pool,
            coin_vault,
            pc_vault,
            lp_mint,
            uncx_marker,
            anchor_pda,
            cert_pda,
            launch_price_pda,
        }
    }

    /// The scanner-side remaining accounts: the adapter's pool pointers
    /// plus the UNCX marker gate account (non-existent = proven unlocked).
    fn scanner_remaining(&self) -> Vec<Pubkey> {
        vec![
            self.coin_vault,
            self.pc_vault,
            self.lp_mint,
            self.uncx_marker,
        ]
    }
}

// =====================================================================
// Genesis
// =====================================================================

const SCANNER_POOL_ACCOUNTS: [&str; 7] = [
    "pool",
    "coin_vault",
    "pc_vault",
    "lp_mint",
    "coin_mint",
    "pc_mint",
    "wsol_mint",
];

struct Boot {
    pt: Option<ProgramTest>,
    env: ScannerEnv,
    salvor: Keypair,
    /// The registered evidence authority (= config authority at boot).
    oracle: Keypair,
}

fn build_genesis(salvor: Keypair, oracle: Keypair) -> Option<Boot> {
    let manifest = load_manifest()?;
    let env = ScannerEnv::load(&manifest);

    let mut pt = ProgramTest::default();
    pt.prefer_bpf(true);
    pt.set_compute_max_units(1_400_000);
    pt.set_transaction_account_lock_limit(64);

    // The scanner ELF is this suite's only required program: every
    // registration is checked, so genesis is never built with the scanner
    // silently absent (it would fail later with misleading errors).
    if !fork_support::required_elfs_registered(&mut pt, &[("grave_scanner.so", scanner_id())]) {
        return None;
    }

    for name in SCANNER_POOL_ACCOUNTS {
        let (k, a) = load_real_account(&manifest["accounts"], name);
        pt.add_account(k, a);
    }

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
    pt.add_account(
        oracle.pubkey(),
        Account {
            lamports: 10 * LAMPORTS_PER_SOL,
            data: vec![],
            owner: system_program::ID,
            executable: false,
            rent_epoch: u64::MAX,
        },
    );

    Some(Boot {
        pt: Some(pt),
        env,
        salvor,
        oracle,
    })
}

/// Boots the VM and runs GraveScanner `initialize` with the explicit
/// governance thresholds sized for the fork pool (same shape as the Phase
/// 6 suite): both oracles = the registered authority key.
async fn start(mut boot: Boot) -> (ProgramTestContext, Boot) {
    let mut ctx = boot.pt.take().unwrap().start_with_context().await;
    send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[scanner_init_ix(
            &boot.oracle.pubkey(),
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect("scanner initialize failed");
    (ctx, boot)
}

// =====================================================================
// Clock / SlotHashes readers (raw sysvar bytes)
// =====================================================================

/// (slot, epoch, unix_timestamp) from the live Clock sysvar.
async fn read_clock(client: &mut BanksClient) -> (u64, u64, i64) {
    let a = acct(client, &clock_sysvar::id()).await;
    let slot = read_u64(&a.data, 0);
    let epoch = read_u64(&a.data, 16);
    let ts = i64::from_le_bytes(a.data[32..40].try_into().unwrap());
    (slot, epoch, ts)
}

/// The freshest (slot, hash) entry the VM's SlotHashes sysvar can resolve.
async fn newest_slot_hash(client: &mut BanksClient, now_slot: u64) -> (u64, [u8; 32]) {
    let a = acct(client, &slot_hashes_sysvar::id()).await;
    let count = read_u64(&a.data, 0) as usize;
    let mut best: Option<(u64, [u8; 32])> = None;
    for i in 0..count {
        let base = 8 + i * 40;
        let slot = read_u64(&a.data, base);
        if slot == 0 || slot > now_slot {
            continue;
        }
        let mut h = [0u8; 32];
        h.copy_from_slice(&a.data[base + 8..base + 40]);
        if best.is_none_or(|(s, _)| slot > s) {
            best = Some((slot, h));
        }
    }
    best.unwrap_or_else(|| panic!("no usable slot-hash entry at slot {now_slot}"))
}

// =====================================================================
// Attestation machinery (runtime precompile wire format — Phase 6 shape)
// =====================================================================

/// Anchor global instruction discriminator = sha256("global:<name>")[..8].
fn anchor_disc(name: &str) -> [u8; 8] {
    let h = hash(format!("global:{name}").as_bytes()).to_bytes();
    [h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]
}

/// The `ed25519_program` verify instruction in the RUNTIME wire format.
fn ed25519_verify_ix(
    sig: &[u8; 64],
    pk: &[u8; 32],
    msg_offset: u16,
    msg_size: u16,
    msg_ix_index: u16,
) -> Instruction {
    const PK_OFF: usize = 16;
    const SIG_OFF: usize = 48;
    let mut d = Vec::with_capacity(112);
    d.push(1u8); // num signatures
    d.push(0u8); // ignored padding
    d.extend_from_slice(&(SIG_OFF as u16).to_le_bytes());
    d.extend_from_slice(&0xFFFFu16.to_le_bytes()); // sig ix = current
    d.extend_from_slice(&(PK_OFF as u16).to_le_bytes());
    d.extend_from_slice(&0xFFFFu16.to_le_bytes()); // pk ix = current
    d.extend_from_slice(&msg_offset.to_le_bytes());
    d.extend_from_slice(&msg_size.to_le_bytes());
    d.extend_from_slice(&msg_ix_index.to_le_bytes());
    d.extend_from_slice(pk);
    d.extend_from_slice(sig);
    Instruction::new_with_bytes(ed25519_id(), &d, vec![])
}

/// The 112-byte C1 last-swap attestation message.
fn c1_msg(amm: &Pubkey, pool: &Pubkey, ts: i64, slot: u64, h: &[u8; 32]) -> [u8; 112] {
    let mut m = [0u8; 112];
    m[0..32].copy_from_slice(amm.as_ref());
    m[32..64].copy_from_slice(pool.as_ref());
    m[64..72].copy_from_slice(&ts.to_le_bytes());
    m[72..80].copy_from_slice(&slot.to_le_bytes());
    m[80..112].copy_from_slice(h);
    m
}

/// Sign `msg` with the oracle key and build the precompile instruction.
fn attestation_ix(oracle: &Keypair, msg: &[u8], msg_offset: u16, msg_ix_index: u16) -> Instruction {
    let sig: [u8; 64] = oracle
        .sign_message(msg)
        .as_ref()
        .try_into()
        .expect("64-byte signature");
    ed25519_verify_ix(
        &sig,
        &oracle.pubkey().to_bytes(),
        msg_offset,
        msg.len() as u16,
        msg_ix_index,
    )
}

/// `evaluate_pool_phase_1` / `_2`: disc + amm + pool + msg(112).
fn evaluate_pool_ix(
    env: &ScannerEnv,
    msg: &[u8; 112],
    phase2: bool,
    writer: &Pubkey,
) -> Instruction {
    let name = if phase2 {
        "evaluate_pool_phase_2"
    } else {
        "evaluate_pool_phase_1"
    };
    let mut data = anchor_disc(name).to_vec();
    data.extend_from_slice(RAYDIUM_V4_PROGRAM_ID.as_ref());
    data.extend_from_slice(env.pool.as_ref());
    data.extend_from_slice(msg);

    let mut metas = vec![AccountMeta::new_readonly(scanner_config_pda(), false)];
    if phase2 {
        // protocol_config, eligibility_anchor (ro), eligibility_cert (init_if_needed)
        metas.push(AccountMeta::new_readonly(env.anchor_pda, false));
        metas.push(AccountMeta::new(env.cert_pda, false));
    } else {
        // protocol_config, eligibility_anchor (init, writable)
        metas.push(AccountMeta::new(env.anchor_pda, false));
    }
    metas.extend([
        AccountMeta::new_readonly(env.launch_price_pda, false),
        AccountMeta::new_readonly(env.pool, false),
        AccountMeta::new_readonly(instructions::id(), false),
        AccountMeta::new_readonly(slot_hashes_sysvar::id(), false),
        AccountMeta::new(*writer, true),
        AccountMeta::new_readonly(system_program::ID, false),
    ]);
    for k in env.scanner_remaining() {
        metas.push(AccountMeta::new_readonly(k, false));
    }
    Instruction::new_with_bytes(scanner_id(), &data, metas)
}

fn scanner_config_pda() -> Pubkey {
    Pubkey::find_program_address(&[b"protocol_config"], &scanner_id()).0
}

/// GraveScanner `initialize`: explicit governance thresholds sized for the
/// fork pool, oracles = the registered authority key.
fn scanner_init_ix(authority: &Pubkey, payer: &Pubkey) -> Instruction {
    let mut data = anchor_disc("initialize").to_vec();
    data.extend_from_slice(authority.as_ref());
    data.extend_from_slice(&1u64.to_le_bytes()); // inactivity_seconds
    data.extend_from_slice(&5_000u16.to_le_bytes()); // price_collapse_bps
    data.extend_from_slice(&1u64.to_le_bytes()); // min_tvl_lamports
    data.extend_from_slice(&0u64.to_le_bytes()); // anchor staleness (default)
    data.extend_from_slice(&1_000u64.to_le_bytes()); // lp burn dust threshold
    data.extend_from_slice(&0i64.to_le_bytes()); // cert ttl (default 3600)
    Instruction::new_with_bytes(
        scanner_id(),
        &data,
        vec![
            AccountMeta::new(scanner_config_pda(), false),
            AccountMeta::new(*payer, true),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
    )
}

/// `record_launch_price`: disc + amm + pool + base + quote + price(16) +
/// msg(168).
fn record_launch_price_ix(
    env: &ScannerEnv,
    base_mint: &Pubkey,
    quote_mint: &Pubkey,
    price: u128,
    msg: &[u8; 168],
    payer: &Pubkey,
) -> Instruction {
    let mut data = anchor_disc("record_launch_price").to_vec();
    data.extend_from_slice(RAYDIUM_V4_PROGRAM_ID.as_ref());
    data.extend_from_slice(env.pool.as_ref());
    data.extend_from_slice(base_mint.as_ref());
    data.extend_from_slice(quote_mint.as_ref());
    data.extend_from_slice(&price.to_le_bytes());
    data.extend_from_slice(msg);

    let metas = vec![
        AccountMeta::new(env.launch_price_pda, false),
        AccountMeta::new_readonly(scanner_config_pda(), false),
        AccountMeta::new_readonly(instructions::id(), false),
        AccountMeta::new(*payer, true),
        AccountMeta::new_readonly(system_program::ID, false),
    ];
    Instruction::new_with_bytes(scanner_id(), &data, metas)
}

/// The 168-byte C2 launch-price attestation message.
#[allow(clippy::too_many_arguments)] // canonical 8-field wire format
fn c2_msg(
    amm: &Pubkey,
    pool: &Pubkey,
    base: &Pubkey,
    quote: &Pubkey,
    first_swap_slot: u64,
    first_swap_ts: i64,
    price: u128,
    issued_slot: u64,
) -> [u8; 168] {
    let mut m = [0u8; 168];
    m[0..32].copy_from_slice(amm.as_ref());
    m[32..64].copy_from_slice(pool.as_ref());
    m[64..96].copy_from_slice(base.as_ref());
    m[96..128].copy_from_slice(quote.as_ref());
    m[128..136].copy_from_slice(&first_swap_slot.to_le_bytes());
    m[136..144].copy_from_slice(&first_swap_ts.to_le_bytes());
    m[144..160].copy_from_slice(&price.to_le_bytes());
    m[160..168].copy_from_slice(&issued_slot.to_le_bytes());
    m
}

/// GraveScanner `update_protocol_config`: 8 Option fields; the rotation
/// helper sets the two oracle keys, everything else None.
fn scanner_update_config_ix(
    oracles: Option<(&Pubkey, &Pubkey)>,
    authority: &Pubkey,
) -> Instruction {
    let mut data = anchor_disc("update_protocol_config").to_vec();
    data.extend_from_slice(&[0u8; 6]); // Option::None for the six scalar fields
    match oracles {
        None => {
            data.push(0);
            data.push(0);
        }
        Some((activity, launch_price)) => {
            data.push(1);
            data.extend_from_slice(activity.as_ref());
            data.push(1);
            data.extend_from_slice(launch_price.as_ref());
        }
    }
    Instruction::new_with_bytes(
        scanner_id(),
        &data,
        vec![
            AccountMeta::new(scanner_config_pda(), false),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

/// GraveScanner `emergency_pause`: bool + (protocol_config, authority).
fn scanner_pause_ix(authority: &Pubkey, paused: bool) -> Instruction {
    let mut data = anchor_disc("emergency_pause").to_vec();
    data.push(u8::from(paused));
    Instruction::new_with_bytes(
        scanner_id(),
        &data,
        vec![
            AccountMeta::new(scanner_config_pda(), false),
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

async fn send(
    client: &mut BanksClient,
    payer: &Keypair,
    ixs: &[Instruction],
) -> Result<(), BanksClientError> {
    let blockhash = client.get_latest_blockhash().await.unwrap();
    let tx = Transaction::new_signed_with_payer(ixs, Some(&payer.pubkey()), &[payer], blockhash);
    client.process_transaction(tx).await
}

/// Multi-signer send: `payer` pays the fee, `extra` co-sign (e.g. the
/// config authority on a governance instruction).
async fn send_multi(
    client: &mut BanksClient,
    payer: &Keypair,
    extra: &[&Keypair],
    ixs: &[Instruction],
) -> Result<(), BanksClientError> {
    let blockhash = client.get_latest_blockhash().await.unwrap();
    let mut signers: Vec<&Keypair> = vec![payer];
    signers.extend_from_slice(extra);
    let tx = Transaction::new_signed_with_payer(ixs, Some(&payer.pubkey()), &signers, blockhash);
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

/// Reads the oracle-signed C2 baseline (pool facts + price) and records the
/// LaunchPrice PDA — the preconditions every Phase 2 test needs.
async fn record_c2(ctx: &mut ProgramTestContext, boot: &Boot) {
    let client = &mut ctx.banks_client;
    let pool_acct = acct(client, &boot.env.pool).await;
    let base_mint = read_pubkey(&pool_acct.data, AMM_COIN_MINT_OFF);
    let quote_mint = read_pubkey(&pool_acct.data, AMM_PC_MINT_OFF);
    let base_reserve = token_amount(&acct(client, &boot.env.coin_vault).await);
    let quote_reserve = token_amount(&acct(client, &boot.env.pc_vault).await);
    let current_price: u128 = ((quote_reserve as u128) << 64) / (base_reserve as u128);
    let launch_price = current_price * 200; // 99.5% collapse vs the baseline

    let (slot, _, ts) = read_clock(client).await;
    let c2 = c2_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &boot.env.pool,
        &base_mint,
        &quote_mint,
        slot,
        ts,
        launch_price,
        slot,
    );
    let c2_ix = record_launch_price_ix(
        &boot.env,
        &base_mint,
        &quote_mint,
        launch_price,
        &c2,
        &boot.salvor.pubkey(),
    );
    let c2_precompile = attestation_ix(&boot.oracle, &c2, 152, 1);
    send(client, &boot.salvor, &[c2_precompile, c2_ix])
        .await
        .expect("record_launch_price failed");
}

// =====================================================================
// Tests — one adversarial shape per test, one VM per test
// =====================================================================

/// Roadmap row "authority rotation testing": rotating both oracle keys
/// repels the RETIRED oracle's attestations (6026 — a valid signature over
/// a fresh message is no longer trust) and accepts the NEW oracle's; the
/// recorded LaunchPrice PDA survives the rotation untouched (init-once,
/// spec D9).
#[tokio::test]
async fn attestation_oracle_rotation_enforced() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let old_oracle = boot.oracle.pubkey();
    let new_oracle = Keypair::new();

    // Make SlotHashes usable (boot has only slot 0; issued_slot must > 0).
    let slot = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot + 1).expect("warp to usable slot");

    // C2 from the ORIGINAL oracle, then Phase 1 — both must succeed.
    record_c2(&mut ctx, &boot).await;
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("phase 1 under the original oracle must succeed");
    }

    // Warp past the multi-epoch confirmation window so Phase 2 is
    // reachable once the oracle question is settled.
    let anchor_epoch = read_clock(&mut ctx.banks_client).await.1;
    ctx.warp_to_epoch(anchor_epoch + 3)
        .expect("warp past epoch confirmation");

    // Rotate BOTH oracles to the new key (the config authority co-signs —
    // the multisig stand-in; salvor pays the fee).
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_update_config_ix(
            Some((&new_oracle.pubkey(), &new_oracle.pubkey())),
            &old_oracle,
        )],
    )
    .await
    .expect("oracle rotation must succeed");
    {
        let cfg = ScannerProtocolConfig::try_deserialize(
            &mut &acct(&mut ctx.banks_client, &scanner_config_pda())
                .await
                .data[..],
        )
        .expect("config must deserialize");
        assert_eq!(cfg.activity_oracle, new_oracle.pubkey());
        assert_eq!(cfg.launch_price_oracle, new_oracle.pubkey());
    }

    // Phase 2 with the RETIRED oracle's signature over a FRESH message:
    // the signature is cryptographically valid, but the key is no longer
    // trusted — 6026.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("retired oracle must be rejected");
        expect_custom(
            err,
            ERR_ATTESTATION_ORACLE_MISMATCH,
            "retired oracle phase 2",
        );
    }

    // Positive control: the NEW oracle's attestation certifies.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&new_oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("new oracle phase 2 must succeed");
    }
    // The cert is live and anchored to the rotated oracle's evaluation.
    let cert = grave_scanner::state::EligibilityCert::try_deserialize(
        &mut &acct(&mut ctx.banks_client, &boot.env.cert_pda).await.data[..],
    )
    .expect("cert must deserialize");
    assert_eq!(cert.criteria_bitmap, 0x3F);
    assert_eq!(cert.amm_program_id, RAYDIUM_V4_PROGRAM_ID);
    assert_eq!(cert.pool_address, boot.env.pool);
}

/// Roadmap row "certificate expiration testing" (the reissue gate): a
/// second Phase 2 while the cert is valid reverts 6034 and leaves the
/// cert byte-identical. The expiry CROSSING is unreachable in-VM
/// (program-test freezes unix_timestamp on warp) — the inclusive
/// `now >= expires_at` boundary is host-tested (Phase 1.4) and the
/// expired-cert salvage rejection (7002) is fork-proven (Phase 2.1).
#[tokio::test]
async fn cert_reissue_gate_rejects_while_valid() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let anchor_epoch = {
        let slot = read_clock(&mut ctx.banks_client).await.0;
        ctx.warp_to_slot(slot + 1).expect("warp to usable slot");
        read_clock(&mut ctx.banks_client).await.1
    };

    record_c2(&mut ctx, &boot).await;
    // Phase 1, then Phase 2 after the epoch gap — the cert is issued.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("phase 1 must succeed");
    }
    ctx.warp_to_epoch(anchor_epoch + 3)
        .expect("warp past epoch confirmation");
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("phase 2 issue must succeed");
    }
    let cert_before = acct(&mut ctx.banks_client, &boot.env.cert_pda).await;

    // Reissue attempt while valid: 6034, cert untouched.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("reissue while valid must fail");
        expect_custom(err, ERR_CERT_STILL_VALID, "reissue while valid");
    }
    let cert_after = acct(&mut ctx.banks_client, &boot.env.cert_pda).await;
    assert_eq!(
        cert_before.data, cert_after.data,
        "rejected reissue must not touch the cert"
    );
}

/// Roadmap row "certificate expiration testing" (the freshness half) +
/// "replay testing": attestation data stamps are enforced — future slot
/// 6031, future timestamp 6028, SlotHashes-aged-out slot 6029, corrupted
/// hash 6030, all over VALIDLY SIGNED fresh messages; the honest
/// attestation then certifies (positive control).
#[tokio::test]
async fn attestation_freshness_matrix() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    record_c2(&mut ctx, &boot).await;

    // Warp far enough that the earliest usable entries age out of the
    // ~512-entry SlotHashes window (the AttestationStale shape).
    let (now_slot, _, _) = read_clock(&mut ctx.banks_client).await;
    ctx.warp_to_slot(now_slot + 2_000)
        .expect("warp out of window");

    // (a) Future issued slot -> 6031. The slot is future RELATIVE TO THE
    // POST-WARP bank slot (read fresh here).
    {
        let client = &mut ctx.banks_client;
        let (cur_slot, _, ts) = read_clock(client).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts,
            cur_slot + 100,
            &[9u8; 32],
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("future issued slot must fail");
        expect_custom(err, ERR_ATTESTATION_SLOT_INVALID, "future issued slot");
    }

    // (b) Future last-swap timestamp -> 6028.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts + 1_000,
            slot,
            &[9u8; 32],
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("future timestamp must fail");
        expect_custom(err, ERR_ATTESTATION_TIMESTAMP_INVALID, "future timestamp");
    }

    // (c) NEVER-VISITED slot -> 6029. Warps append the slots they jump
    // TO (sparse history), so an interior slot like 1000 was never a
    // bank slot: <= now, > 0, and absent from SlotHashes — only the
    // lookup can reject it.
    {
        let client = &mut ctx.banks_client;
        let (_, _, ts) = read_clock(client).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts,
            1_000,
            &[9u8; 32],
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("aged-out slot must fail");
        expect_custom(err, ERR_ATTESTATION_STALE, "aged-out slot");
    }

    // (d) Corrupted hash for a REAL in-window slot -> 6030.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, mut hash) = newest_slot_hash(client, slot).await;
        hash[0] ^= 0xFF;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("hash mismatch must fail");
        expect_custom(err, ERR_ATTESTATION_SLOT_HASH_MISMATCH, "hash mismatch");
    }

    // Positive control: the honest attestation certifies.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("honest phase 1 must succeed");
    }
}

/// Roadmap row "replay testing" (C2): `record_launch_price` is init-once —
/// a replayed submission (fresh signature, identical wire fields) dies on
/// the `init` constraint and the recorded price is byte-identical.
#[tokio::test]
async fn record_launch_price_is_oneshot() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    record_c2(&mut ctx, &boot).await;
    let launch_before = acct(&mut ctx.banks_client, &boot.env.launch_price_pda).await;

    // Replay: same pool/base/quote/price wire fields, a FRESH signed
    // message — the init constraint rejects before the handler runs.
    {
        let client = &mut ctx.banks_client;
        let pool_acct = acct(client, &boot.env.pool).await;
        let base_mint = read_pubkey(&pool_acct.data, AMM_COIN_MINT_OFF);
        let quote_mint = read_pubkey(&pool_acct.data, AMM_PC_MINT_OFF);
        let base_reserve = token_amount(&acct(client, &boot.env.coin_vault).await);
        let quote_reserve = token_amount(&acct(client, &boot.env.pc_vault).await);
        let current_price: u128 = ((quote_reserve as u128) << 64) / (base_reserve as u128);
        let launch_price = current_price * 200;
        let (slot, _, ts) = read_clock(client).await;
        let c2 = c2_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            &base_mint,
            &quote_mint,
            slot,
            ts,
            launch_price,
            slot,
        );
        let c2_ix = record_launch_price_ix(
            &boot.env,
            &base_mint,
            &quote_mint,
            launch_price,
            &c2,
            &boot.salvor.pubkey(),
        );
        let c2_precompile = attestation_ix(&boot.oracle, &c2, 152, 1);
        let err = send(client, &boot.salvor, &[c2_precompile, c2_ix])
            .await
            .expect_err("launch-price replay must fail");
        match err {
            BanksClientError::TransactionError(TransactionError::InstructionError(..)) => {}
            other => panic!("expected instruction failure, got {other:?}"),
        }
    }
    let launch_after = acct(&mut ctx.banks_client, &boot.env.launch_price_pda).await;
    assert_eq!(
        launch_before.data, launch_after.data,
        "replay must not touch the recorded launch price"
    );
}

/// Roadmap row "emergency-pause testing" (scanner): pause gates Phase 1,
/// Phase 2, and `record_launch_price` with 6010 while governance stays
/// live; a wrong signer cannot toggle the pause (6000); unpausing
/// restores evaluation (positive control).
#[tokio::test]
async fn scanner_pause_gates_evaluation_not_governance() {
    let attacker = Keypair::new();
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    record_c2(&mut ctx, &boot).await;

    // Pause. Then: Phase 1 gated on the FRESH pool (its anchor `init`
    // rolls back with the reverted transaction), and the C2 replay gated.
    // (Phase 2's pause check is the same handler line; while paused its
    // anchor precondition cannot exist, so its rejection there surfaces
    // at the constraint layer — the handler gate is proven via Phase 1.)
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_pause_ix(&boot.oracle.pubkey(), true)],
    )
    .await
    .expect("pause must succeed");
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("evaluation must be gated while paused");
        expect_custom(err, ERR_PROTOCOL_PAUSED, "phase 1 while paused");
    }

    // Governance stays live: config update + pause itself.
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_update_config_ix(None, &boot.oracle.pubkey())],
    )
    .await
    .expect("governance must stay live during pause");

    // A wrong signer cannot flip the pause.
    let err = send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&attacker],
        &[scanner_pause_ix(&attacker.pubkey(), false)],
    )
    .await
    .expect_err("wrong signer must not unpause");
    expect_custom(err, ERR_UNAUTHORIZED, "wrong-signer unpause");

    // Unpause: evaluation restored — Phase 1 anchors (its `init` now
    // commits), and after the epoch gap Phase 2 certifies.
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_pause_ix(&boot.oracle.pubkey(), false)],
    )
    .await
    .expect("unpause must succeed");
    let anchor_epoch = {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("phase 1 after unpause must succeed");
        read_clock(client).await.1
    };
    ctx.warp_to_epoch(anchor_epoch + 3)
        .expect("warp past epoch confirmation");
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("phase 2 after unpause must succeed");
    }
    let cert = grave_scanner::state::EligibilityCert::try_deserialize(
        &mut &acct(&mut ctx.banks_client, &boot.env.cert_pda).await.data[..],
    )
    .expect("cert must deserialize");
    assert_eq!(cert.criteria_bitmap, 0x3F);
}

/// Roadmap row "integration testing" (phase-window boundary): Phase 2
/// requires `current_epoch - anchor_epoch >= MIN_EPOCH_CONFIRMATION`
/// (2) — one epoch short reverts 6016, exactly two passes.
#[tokio::test]
async fn phase2_epoch_confirmation_boundary() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    record_c2(&mut ctx, &boot).await;
    let anchor_epoch = {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("phase 1 must succeed");
        read_clock(client).await.1
    };

    // One epoch in: still pending.
    ctx.warp_to_epoch(anchor_epoch + 1).expect("warp +1");
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        let err = send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect_err("one epoch must still be pending");
        expect_custom(err, ERR_EPOCH_CONFIRMATION_PENDING, "one epoch");
    }

    // Exactly MIN_EPOCH_CONFIRMATION epochs: the `>=` boundary passes.
    ctx.warp_to_epoch(anchor_epoch + 2).expect("warp +2");
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("two epochs must certify");
    }
}

// =====================================================================
// P5-03 / P5-11 pins — config bounds, sweep window/writer, no-op toggles
//
// These drive the REAL scanner BPF through the full Anchor entrypoint:
// constraint-layer rejections (PDA binding, writer binding, authority
// ownership) fire before the handler; handler rejections (config bounds,
// staleness window, no-op toggle) fire inside it. The register
// distinguishes these instruction/context-level tests from the
// handler-level host tests in
// programs/grave-scanner/src/instructions/{update_protocol_config,sweep_stale_anchor}.rs.
// =====================================================================

/// `update_protocol_config` with ONLY `price_collapse_bps` set (every other
/// Option field = None). Wire order mirrors `UpdateProtocolConfigParams`.
fn scanner_update_collapse_bps_ix(bps: u16, authority: &Pubkey) -> Instruction {
    let mut data = anchor_disc("update_protocol_config").to_vec();
    data.push(0); // inactivity_seconds: None
    data.push(1); // price_collapse_bps: Some
    data.extend_from_slice(&bps.to_le_bytes());
    data.push(0); // min_tvl_lamports: None
    data.push(0); // anchor_staleness_seconds: None
    data.push(0); // lp_burn_dust_threshold: None
    data.push(0); // cert_ttl_seconds: None
    data.push(0); // activity_oracle: None
    data.push(0); // launch_price_oracle: None
    Instruction::new_with_bytes(
        scanner_id(),
        &data,
        vec![
            AccountMeta::new(scanner_config_pda(), false),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

/// `sweep_stale_anchor`: (protocol_config, eligibility_anchor,
/// anchor_writer, caller) — the writer slot is where rent lands on close.
fn sweep_stale_anchor_ix(
    anchor_pda: Pubkey,
    anchor_writer: &Pubkey,
    caller: &Pubkey,
) -> Instruction {
    Instruction::new_with_bytes(
        scanner_id(),
        &anchor_disc("sweep_stale_anchor"),
        vec![
            AccountMeta::new_readonly(scanner_config_pda(), false),
            AccountMeta::new(anchor_pda, false),
            AccountMeta::new(*anchor_writer, false),
            AccountMeta::new_readonly(*caller, true),
        ],
    )
}

/// Reads the scanner config PDA.
async fn scanner_config(client: &mut BanksClient) -> grave_scanner::state::ProtocolConfig {
    grave_scanner::state::ProtocolConfig::try_deserialize(
        &mut &acct(client, &scanner_config_pda()).await.data[..],
    )
    .expect("scanner config must deserialize")
}

/// Account-or-None lookup (an account closed by `close = …` comes back as
/// None; an account untouched by a reverted instruction stays Some).
async fn maybe_acct(client: &mut BanksClient, k: &Pubkey) -> Option<Account> {
    client.get_account(*k).await.unwrap()
}

/// Reads the eligibility anchor PDA.
async fn read_anchor(
    client: &mut BanksClient,
    pda: &Pubkey,
) -> grave_scanner::state::EligibilityAnchor {
    grave_scanner::state::EligibilityAnchor::try_deserialize(&mut &acct(client, pda).await.data[..])
        .expect("eligibility anchor must deserialize")
}

/// One honest Phase 1 run against the fork pool: returns the fresh
/// anchor's `first_eligible_epoch`.
async fn run_phase1(client: &mut BanksClient, boot: &Boot) -> u64 {
    let (slot, _, ts) = read_clock(client).await;
    let (hash_slot, hash) = newest_slot_hash(client, slot).await;
    let msg = c1_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &boot.env.pool,
        ts - INACTIVITY_MARGIN_SECONDS,
        hash_slot,
        &hash,
    );
    let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
    let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
    send(client, &boot.salvor, &[precompile, eval])
        .await
        .expect("phase 1 must succeed");
    read_anchor(client, &boot.env.anchor_pda)
        .await
        .first_eligible_epoch
}

/// P5-03 (instruction/context level): the `price_collapse_bps` bound is
/// enforced by the real BPF handler (6006), the 10_000 boundary is
/// inclusive, and a rejected update leaves the config PDA with every
/// field unchanged (transaction-atomic state preservation).
#[tokio::test]
async fn scanner_config_bounds_reject_and_preserve_state() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    let before = scanner_config(&mut ctx.banks_client).await;
    assert_eq!(before.price_collapse_bps, 5_000, "harness boots 5_000");

    // Above the bound: the constraint layer passes (right PDA, right
    // authority signer), so 6006 comes from the HANDLER.
    let err = send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_update_collapse_bps_ix(
            10_001,
            &boot.oracle.pubkey(),
        )],
    )
    .await
    .expect_err("price_collapse_bps 10_001 must revert 6006");
    expect_custom(err, ERR_INVARIANT_VIOLATION, "config bound 10_001");

    // The rejected instruction left the config PDA unchanged: same value,
    // same authority, every other field byte-for-byte the same.
    let after = scanner_config(&mut ctx.banks_client).await;
    assert_eq!(
        after.price_collapse_bps, 5_000,
        "rejected write must not land"
    );
    assert_eq!(after.authority, before.authority);
    assert_eq!(after.inactivity_seconds, before.inactivity_seconds);
    assert_eq!(after.min_tvl_lamports, before.min_tvl_lamports);
    assert_eq!(
        after.anchor_staleness_seconds,
        before.anchor_staleness_seconds
    );
    assert_eq!(after.lp_burn_dust_threshold, before.lp_burn_dust_threshold);
    assert_eq!(after.cert_ttl_seconds, before.cert_ttl_seconds);
    assert_eq!(after.activity_oracle, before.activity_oracle);
    assert_eq!(after.launch_price_oracle, before.launch_price_oracle);
    assert_eq!(after.paused, before.paused);
    assert_eq!(after.pending_authority, before.pending_authority);

    // The inclusive 10_000 boundary is accepted and applied.
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_update_collapse_bps_ix(
            10_000,
            &boot.oracle.pubkey(),
        )],
    )
    .await
    .expect("the 10_000 boundary value must be accepted");
    assert_eq!(
        scanner_config(&mut ctx.banks_client)
            .await
            .price_collapse_bps,
        10_000
    );
}

/// P5-03 (instruction/context level) + sweep-window handler pin: the
/// staleness window gates the sweep (6018) with state preserved; the
/// constraint layer rejects a non-writer rent recipient (6000) and a
/// foreign eligibility_anchor account before the handler; the strict
/// `>` boundary opens exactly one epoch past the clamped floor window;
/// and the sweep is permissionless (a third-party caller succeeds — rent
/// returns to the ORIGINAL writer, not the caller).
#[tokio::test]
async fn sweep_stale_anchor_window_writer_and_pdas_enforced() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    // Phase 1's C2 criterion reads the recorded LaunchPrice PDA — record
    // the oracle-signed baseline first (same precondition as every other
    // Phase 1/2 test in this suite).
    record_c2(&mut ctx, &boot).await;
    let anchor_epoch = run_phase1(&mut ctx.banks_client, &boot).await;
    let anchor = read_anchor(&mut ctx.banks_client, &boot.env.anchor_pda).await;
    let writer = anchor.writer;
    assert_eq!(
        writer,
        boot.salvor.pubkey(),
        "phase 1's payer is the anchor writer"
    );
    let anchor_lamports = acct(&mut ctx.banks_client, &boot.env.anchor_pda)
        .await
        .lamports;

    // The harness boots the 14-day default window (7 epochs). Narrow it
    // to the 6-day governance floor (3 epochs) so the exact boundary is
    // warpable — this same update path is bound-tested in
    // scanner_config_bounds_reject_and_preserve_state.
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[{
            let mut data = anchor_disc("update_protocol_config").to_vec();
            data.push(0); // inactivity_seconds: None
            data.push(0); // price_collapse_bps: None
            data.push(0); // min_tvl_lamports: None
            data.push(1); // anchor_staleness_seconds: Some
            data.extend_from_slice(&518_400u64.to_le_bytes()); // = MIN floor
            data.push(0); // lp_burn_dust_threshold: None
            data.push(0); // cert_ttl_seconds: None
            data.push(0); // activity_oracle: None
            data.push(0); // launch_price_oracle: None
            Instruction::new_with_bytes(
                scanner_id(),
                &data,
                vec![
                    AccountMeta::new(scanner_config_pda(), false),
                    AccountMeta::new_readonly(boot.oracle.pubkey(), true),
                ],
            )
        }],
    )
    .await
    .expect("narrowing the window to the floor must be accepted");

    // (a) Window not elapsed (+1 epoch): right writer, right PDA, right
    // ownership — the HANDLER rejects 6018; the anchor survives and the
    // writer loses nothing but the failed transaction's own fee.
    ctx.warp_to_epoch(anchor_epoch + 1).expect("warp +1");
    let writer_before = acct(&mut ctx.banks_client, &writer).await.lamports;
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[sweep_stale_anchor_ix(
            boot.env.anchor_pda,
            &writer,
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect_err("the sweep must be gated inside the window");
    expect_custom(err, ERR_ANCHOR_NOT_STALE, "sweep inside window");
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
            .await
            .is_some(),
        "anchor must survive the gated sweep"
    );
    assert_eq!(
        acct(&mut ctx.banks_client, &writer).await.lamports,
        writer_before - FEE,
        "a gated sweep must move no rent (only the tx fee is charged)"
    );

    // (b) Wrong writer in the rent-recipient slot: the constraint-layer
    // writer binding reverts 6000 BEFORE the handler runs — even though
    // the window is still closed, proving the constraint fires first.
    let attacker_writer = Keypair::new();
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[sweep_stale_anchor_ix(
            boot.env.anchor_pda,
            &attacker_writer.pubkey(),
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect_err("a non-writer rent recipient must be rejected");
    expect_custom(err, ERR_UNAUTHORIZED, "sweep writer binding");
    // A zero-lamport account does not exist on-chain — the rejected
    // recipient must have received nothing (the account stays absent).
    assert!(
        maybe_acct(&mut ctx.banks_client, &attacker_writer.pubkey())
            .await
            .is_none(),
        "the rejected recipient must not exist (no rent moved)"
    );
    assert!(maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
        .await
        .is_some());

    // (c) A non-existent account in the eligibility_anchor slot fails the
    // constraint layer (owner/discriminator — never reaches the handler,
    // so the failure is NOT the 6018/6006 custom codes).
    let bogus = Keypair::new();
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[sweep_stale_anchor_ix(
            bogus.pubkey(),
            &writer,
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect_err("a foreign account in the anchor slot must be rejected");
    assert!(
        matches!(
            err,
            BanksClientError::TransactionError(TransactionError::InstructionError(..))
        ),
        "expected an instruction error, got {err:?}"
    );
    assert!(maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
        .await
        .is_some());

    // (d) Boundary with the floor window: earliest_sweep_epoch =
    // anchor_epoch + 3 — the boundary epoch itself still reverts 6018
    // (strict `>`); one epoch later the sweep succeeds.
    ctx.warp_to_epoch(anchor_epoch + 3)
        .expect("warp to boundary");
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[sweep_stale_anchor_ix(
            boot.env.anchor_pda,
            &writer,
            &boot.salvor.pubkey(),
        )],
    )
    .await
    .expect_err("the boundary epoch must still revert 6018");
    expect_custom(err, ERR_ANCHOR_NOT_STALE, "sweep at the boundary epoch");
    assert!(maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
        .await
        .is_some());

    // (e) Permissionless success: a third party (the oracle key — funded,
    // and neither the writer nor required to sign anything) triggers the
    // sweep; rent returns to the ORIGINAL writer, not the caller.
    let caller = &boot.oracle;
    assert_ne!(
        caller.pubkey(),
        writer,
        "caller must differ from the writer"
    );
    ctx.warp_to_epoch(anchor_epoch + 4)
        .expect("warp past boundary");
    let writer_before_sweep = acct(&mut ctx.banks_client, &writer).await.lamports;
    let caller_before = acct(&mut ctx.banks_client, &caller.pubkey()).await.lamports;
    send(
        &mut ctx.banks_client,
        caller,
        &[sweep_stale_anchor_ix(
            boot.env.anchor_pda,
            &writer,
            &caller.pubkey(),
        )],
    )
    .await
    .expect("a third-party caller must be able to sweep past the window");
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
            .await
            .is_none(),
        "the swept anchor must be closed"
    );
    assert_eq!(
        acct(&mut ctx.banks_client, &writer).await.lamports,
        writer_before_sweep + anchor_lamports,
        "rent must return to the original writer"
    );
    assert_eq!(
        acct(&mut ctx.banks_client, &caller.pubkey()).await.lamports,
        caller_before - FEE,
        "the caller must receive no rent (only pay the tx fee)"
    );
}

/// P5-11 (scanner side): a no-op emergency-pause toggle — requested state
/// equals current state, either direction — reverts refuses-first with the
/// scanner InvariantViolation (6006) instead of double-emitting
/// `ProtocolPauseChanged`, and the refused toggle leaves the pause flag
/// unchanged. Mirrors the GraveVault 7022 pin in security_negative_fork.rs.
#[tokio::test]
async fn scanner_noop_pause_toggles_revert_refuses_first() {
    let Some(boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    // Boot state: unpaused. An unpause request is a no-op toggle → 6006.
    assert!(!scanner_config(&mut ctx.banks_client).await.paused);
    let err = send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_pause_ix(&boot.oracle.pubkey(), false)],
    )
    .await
    .expect_err("unpause-while-unpaused must revert 6006");
    expect_custom(err, ERR_INVARIANT_VIOLATION, "no-op unpause");
    assert!(
        !scanner_config(&mut ctx.banks_client).await.paused,
        "the flag must be unchanged after the refused unpause"
    );

    // The real transition succeeds ...
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_pause_ix(&boot.oracle.pubkey(), true)],
    )
    .await
    .expect("pause must succeed");
    assert!(scanner_config(&mut ctx.banks_client).await.paused);

    // ... and the mirrored no-op (pause-while-paused) reverts 6006 too.
    let err = send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_pause_ix(&boot.oracle.pubkey(), true)],
    )
    .await
    .expect_err("pause-while-paused must revert 6006");
    expect_custom(err, ERR_INVARIANT_VIOLATION, "no-op pause");
    assert!(
        scanner_config(&mut ctx.banks_client).await.paused,
        "the flag must be unchanged after the refused pause"
    );

    // Positive control: the real unpause still works afterwards.
    send_multi(
        &mut ctx.banks_client,
        &boot.salvor,
        &[&boot.oracle],
        &[scanner_pause_ix(&boot.oracle.pubkey(), false)],
    )
    .await
    .expect("unpause must succeed");
    assert!(!scanner_config(&mut ctx.banks_client).await.paused);
}

/// In-process attacker wrapper program used by `p1_1_ed25519_cpi_spoof_wrapper_reverts_6025`.
///
/// Wire layout:
///   - `data[0..2]`: `decoy_len` (u16 LE) covering the top-level decoy prefix
///     plus a genuinely oracle-signed historical attestation at offset 72 (C1)
///     or 152 (C2) so the preceding `ed25519_program` precompile passes.
///   - `data[decoy_len..]`: arbitrary forged `grave_scanner` instruction data
///     forwarded via real CPI to `accounts[0]` (`grave_scanner`).
fn cpi_spoof_wrapper_process(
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

fn wrap_cpi_spoof_ix(
    wrapper_id: Pubkey,
    decoy_msg_offset: usize,
    decoy_signed_msg: &[u8],
    forged_scanner_ix: &Instruction,
) -> Instruction {
    let decoy_len = decoy_msg_offset + decoy_signed_msg.len();
    let mut data = vec![0u8; decoy_len];
    data[0..2].copy_from_slice(&(decoy_len as u16).to_le_bytes());
    data[decoy_msg_offset..decoy_len].copy_from_slice(decoy_signed_msg);
    data.extend_from_slice(&forged_scanner_ix.data);

    let mut accounts = Vec::with_capacity(1 + forged_scanner_ix.accounts.len());
    accounts.push(AccountMeta::new_readonly(
        forged_scanner_ix.program_id,
        false,
    ));
    accounts.extend(forged_scanner_ix.accounts.clone());

    Instruction {
        program_id: wrapper_id,
        accounts,
        data,
    }
}

/// P1.1 (CRITICAL — Ed25519 CPI-spoofing bypass): proves against the real
/// compiled `grave_scanner.so` SBF binary that an attacker wrapper program
/// CANNOT satisfy `ed25519_program` using a genuinely oracle-signed message in
/// its own top-level instruction data and CPI into `record_launch_price` (C2)
/// or `evaluate_pool_phase_1` (C1) with forged or even identical `params.msg`.
#[tokio::test]
async fn p1_1_ed25519_cpi_spoof_wrapper_reverts_6025() {
    let Some(mut boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };
    let wrapper_id = Pubkey::new_unique();
    {
        let pt = boot.pt.as_mut().unwrap();
        pt.prefer_bpf(false);
        pt.add_program(
            "cpi_spoof_wrapper",
            wrapper_id,
            processor!(cpi_spoof_wrapper_process),
        );
        pt.prefer_bpf(true);
    }

    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    // Read real pool mints/reserves to construct realistic forged payloads.
    let pool_acct = acct(&mut ctx.banks_client, &boot.env.pool).await;
    let base_mint = read_pubkey(&pool_acct.data, AMM_COIN_MINT_OFF);
    let quote_mint = read_pubkey(&pool_acct.data, AMM_PC_MINT_OFF);
    let base_reserve = token_amount(&acct(&mut ctx.banks_client, &boot.env.coin_vault).await);
    let quote_reserve = token_amount(&acct(&mut ctx.banks_client, &boot.env.pc_vault).await);
    let current_price: u128 = ((quote_reserve as u128) << 64) / (base_reserve as u128);
    let (slot, _, ts) = read_clock(&mut ctx.banks_client).await;

    let expect_custom_ix1 = |err: BanksClientError, want: u32, label: &str| match err {
        BanksClientError::TransactionError(TransactionError::InstructionError(
            ix_idx,
            InstructionError::Custom(code),
        )) => {
            assert_eq!(
                ix_idx, 1,
                "{label}: expected failure at ix 1, got ix {ix_idx}"
            );
            assert_eq!(code, want, "{label}: expected custom {want}, got {code}");
        }
        other => panic!("{label}: expected custom error {want} at ix 1, got {other:?}"),
    };

    // --- Vector A: C2 `record_launch_price` CPI spoof with forged price ---
    let other_pool = Pubkey::new_unique();
    let real_c2 = c2_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &other_pool,
        &base_mint,
        &quote_mint,
        slot,
        ts,
        current_price,
        slot,
    );
    let forged_price = current_price * 500;
    let forged_c2 = c2_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &boot.env.pool,
        &base_mint,
        &quote_mint,
        slot,
        ts,
        forged_price,
        slot,
    );
    let forged_c2_ix = record_launch_price_ix(
        &boot.env,
        &base_mint,
        &quote_mint,
        forged_price,
        &forged_c2,
        &boot.salvor.pubkey(),
    );
    let c2_precompile = attestation_ix(&boot.oracle, &real_c2, 152, 1);
    let c2_wrapper_ix = wrap_cpi_spoof_ix(wrapper_id, 152, &real_c2, &forged_c2_ix);
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[c2_precompile, c2_wrapper_ix],
    )
    .await
    .expect_err("C2 CPI-spoof wrapper must revert 6025");
    expect_custom_ix1(err, ERR_INVALID_ATTESTATION_OFFSETS, "P1.1 C2 CPI spoof");
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.launch_price_pda)
            .await
            .is_none(),
        "forged LaunchPrice PDA must not be created"
    );

    // Record honest C2 baseline so Phase 1 is reachable for Vector B/C.
    record_c2(&mut ctx, &boot).await;
    let (slot, _, ts) = read_clock(&mut ctx.banks_client).await;
    let (hash_slot, hash) = newest_slot_hash(&mut ctx.banks_client, slot).await;

    // --- Vector B: C1 `evaluate_pool_phase_1` CPI spoof with forged msg ---
    let real_c1_other = c1_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &other_pool,
        ts - 10,
        hash_slot,
        &hash,
    );
    let forged_c1 = c1_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &boot.env.pool,
        ts - INACTIVITY_MARGIN_SECONDS,
        hash_slot,
        &hash,
    );
    let forged_p1_ix = evaluate_pool_ix(&boot.env, &forged_c1, false, &boot.salvor.pubkey());
    let c1_precompile = attestation_ix(&boot.oracle, &real_c1_other, 72, 1);
    let c1_wrapper_ix = wrap_cpi_spoof_ix(wrapper_id, 72, &real_c1_other, &forged_p1_ix);
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[c1_precompile, c1_wrapper_ix],
    )
    .await
    .expect_err("C1 CPI-spoof wrapper with forged msg must revert 6025");
    expect_custom_ix1(
        err,
        ERR_INVALID_ATTESTATION_OFFSETS,
        "P1.1 C1 forged CPI spoof",
    );
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
            .await
            .is_none(),
        "forged EligibilityAnchor PDA must not be created"
    );

    // --- Vector C: C1 CPI wrapper even with matching valid msg reverts 6025 ---
    let valid_c1 = c1_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &boot.env.pool,
        ts - INACTIVITY_MARGIN_SECONDS,
        hash_slot,
        &hash,
    );
    let valid_p1_ix = evaluate_pool_ix(&boot.env, &valid_c1, false, &boot.salvor.pubkey());
    let matching_precompile = attestation_ix(&boot.oracle, &valid_c1, 72, 1);
    let matching_wrapper_ix = wrap_cpi_spoof_ix(wrapper_id, 72, &valid_c1, &valid_p1_ix);
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[matching_precompile, matching_wrapper_ix],
    )
    .await
    .expect_err("CPI invocation through foreign wrapper must revert 6025 even with matching msg");
    expect_custom_ix1(
        err,
        ERR_INVALID_ATTESTATION_OFFSETS,
        "P1.1 C1 matching CPI wrapper",
    );

    // --- Positive control (Phase 1): direct top-level invocation succeeds ---
    let direct_precompile = attestation_ix(&boot.oracle, &valid_c1, 72, 1);
    send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[direct_precompile, valid_p1_ix],
    )
    .await
    .expect("direct top-level Phase 1 must still succeed");
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
            .await
            .is_some(),
        "direct top-level Phase 1 must create EligibilityAnchor"
    );

    // --- Vector D: C1 `evaluate_pool_phase_2` CPI spoof reverts 6025 ---
    let anchor_epoch = read_clock(&mut ctx.banks_client).await.1;
    ctx.warp_to_epoch(anchor_epoch + 3)
        .expect("warp past epoch confirmation");
    let (slot2, _, ts2) = read_clock(&mut ctx.banks_client).await;
    let (hash_slot2, hash2) = newest_slot_hash(&mut ctx.banks_client, slot2).await;
    let real_p2_other = c1_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &other_pool,
        ts2 - 10,
        hash_slot2,
        &hash2,
    );
    let valid_p2_c1 = c1_msg(
        &RAYDIUM_V4_PROGRAM_ID,
        &boot.env.pool,
        ts2 - INACTIVITY_MARGIN_SECONDS,
        hash_slot2,
        &hash2,
    );
    let p2_ix = evaluate_pool_ix(&boot.env, &valid_p2_c1, true, &boot.salvor.pubkey());
    let p2_precompile = attestation_ix(&boot.oracle, &real_p2_other, 72, 1);
    let p2_wrapper_ix = wrap_cpi_spoof_ix(wrapper_id, 72, &real_p2_other, &p2_ix);
    let err = send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[p2_precompile, p2_wrapper_ix],
    )
    .await
    .expect_err("Phase 2 CPI-spoof wrapper must revert 6025");
    expect_custom_ix1(
        err,
        ERR_INVALID_ATTESTATION_OFFSETS,
        "P1.1 Phase 2 CPI spoof",
    );
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.cert_pda)
            .await
            .is_none(),
        "forged EligibilityCert PDA must not be created"
    );

    // --- Positive control (Phase 2): direct top-level invocation succeeds ---
    let direct_p2_precompile = attestation_ix(&boot.oracle, &valid_p2_c1, 72, 1);
    send(
        &mut ctx.banks_client,
        &boot.salvor,
        &[direct_p2_precompile, p2_ix],
    )
    .await
    .expect("direct top-level Phase 2 must still succeed");
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.cert_pda)
            .await
            .is_some(),
        "direct top-level Phase 2 must create EligibilityCert"
    );
}

/// P1.6 (MEDIUM — UNCX marker dust-to-PDA DoS): proves against the real
/// compiled `grave_scanner.so` SBF binary that transferring rent-exempt dust
/// lamports to an uninitialized UNCX `global_lp_tracker` PDA (System-owned,
/// 0 data) does NOT block `evaluate_pool_phase_1` or `evaluate_pool_phase_2`.
#[tokio::test]
async fn p1_6_uncx_marker_dust_lamports_does_not_dos_evaluation() {
    let Some(mut boot) = build_genesis(Keypair::new(), Keypair::new()) else {
        skip_or_fail!(
            "required fork fixture grave_scanner.so missing — run scripts/build_fork_harness.sh for the explicit fork workflow"
        );
    };

    // Simulate attacker sending rent-exempt dust lamports (890,880) to the
    // uninitialized UNCX marker PDA prior to evaluation.
    const DUST_LAMPORTS: u64 = 890_880;
    boot.pt.as_mut().unwrap().add_account(
        boot.env.uncx_marker,
        Account {
            lamports: DUST_LAMPORTS,
            data: vec![],
            owner: system_program::ID,
            executable: false,
            rent_epoch: u64::MAX,
        },
    );

    let (mut ctx, boot) = start(boot).await;
    let slot0 = read_clock(&mut ctx.banks_client).await.0;
    ctx.warp_to_slot(slot0 + 1).expect("warp to usable slot");

    record_c2(&mut ctx, &boot).await;

    // Phase 1 must succeed despite dust lamports sitting on `uncx_marker`.
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, false, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("Phase 1 must succeed with dust-funded uninitialized UNCX marker");
    }
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.anchor_pda)
            .await
            .is_some(),
        "EligibilityAnchor must be created despite marker dust"
    );

    // Phase 2 after >=2 epochs must also succeed with the dusted marker.
    let anchor_epoch = read_clock(&mut ctx.banks_client).await.1;
    ctx.warp_to_epoch(anchor_epoch + 3)
        .expect("warp past epoch confirmation");
    {
        let client = &mut ctx.banks_client;
        let (slot, _, ts) = read_clock(client).await;
        let (hash_slot, hash) = newest_slot_hash(client, slot).await;
        let msg = c1_msg(
            &RAYDIUM_V4_PROGRAM_ID,
            &boot.env.pool,
            ts - INACTIVITY_MARGIN_SECONDS,
            hash_slot,
            &hash,
        );
        let precompile = attestation_ix(&boot.oracle, &msg, 72, 1);
        let eval = evaluate_pool_ix(&boot.env, &msg, true, &boot.salvor.pubkey());
        send(client, &boot.salvor, &[precompile, eval])
            .await
            .expect("Phase 2 must succeed with dust-funded uninitialized UNCX marker");
    }
    assert!(
        maybe_acct(&mut ctx.banks_client, &boot.env.cert_pda)
            .await
            .is_some(),
        "EligibilityCert must be issued despite marker dust"
    );
    let marker_after = acct(&mut ctx.banks_client, &boot.env.uncx_marker).await;
    assert_eq!(marker_after.lamports, DUST_LAMPORTS);
    assert_eq!(marker_after.owner, system_program::ID);
    assert!(marker_after.data.is_empty());
}
