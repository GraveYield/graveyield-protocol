// SPDX-License-Identifier: Apache-2.0
//
// Shared P1.3 snapshot-attestation test helpers for the grave-vault fork
// suites (`raydium_v4_fork`, `jupiter_conversion_fork`,
// `settlement_economics_fork`, `lp_claim_fork`, `full_lifecycle_fork`,
// `security_negative_fork`).
//
// Mirrors `grave_vault::attestation` wire constants byte-for-byte so every
// live SBF VM fork test executes real runtime `ed25519_program` precompile
// verification + `SlotHashes` freshness checks.

#![allow(dead_code)]

use std::str::FromStr;

use grave_vault::attestation::{
    CUR_INSTRUCTION_INDEX, PRECOMPILE_MIN_LEN, PRECOMPILE_PK_OFFSET, PRECOMPILE_SIG_OFFSET,
    SNAPSHOT_ATTESTATION_DOMAIN, SNAPSHOT_ATTESTATION_MSG_LEN, SNAPSHOT_IX_MSG_OFFSET,
};
use solana_program_test::BanksClient;
use solana_sdk::{
    hash::hash,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    sysvar::{clock as clock_sysvar, slot_hashes as slot_hashes_sysvar},
};

pub fn ed25519_id() -> Pubkey {
    Pubkey::from_str("Ed25519SigVerify111111111111111111111111111").unwrap()
}

pub fn anchor_disc(name: &str) -> [u8; 8] {
    let h = hash(format!("global:{name}").as_bytes()).to_bytes();
    [h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]
}

fn read_u64_le(data: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(data[off..off + 8].try_into().unwrap())
}

/// Current live `Clock::slot` from the in-process VM.
pub async fn read_clock_slot(client: &mut BanksClient) -> u64 {
    let a = client
        .get_account(clock_sysvar::id())
        .await
        .unwrap()
        .expect("Clock sysvar missing");
    read_u64_le(&a.data, 0)
}

/// Freshest `(slot, hash)` entry in the VM's `SlotHashes` sysvar with
/// `0 < slot <= now_slot`.
pub async fn newest_slot_hash(client: &mut BanksClient) -> (u64, [u8; 32]) {
    let now_slot = read_clock_slot(client).await;
    let a = client
        .get_account(slot_hashes_sysvar::id())
        .await
        .unwrap()
        .expect("SlotHashes sysvar missing");
    let count = read_u64_le(&a.data, 0) as usize;
    let mut best: Option<(u64, [u8; 32])> = None;
    for i in 0..count {
        let base = 8 + i * 40;
        let slot = read_u64_le(&a.data, base);
        if slot == 0 || slot > now_slot {
            continue;
        }
        let mut h = [0u8; 32];
        h.copy_from_slice(&a.data[base + 8..base + 40]);
        if best.is_none_or(|(s, _)| slot > s) {
            best = Some((slot, h));
        }
    }
    best.unwrap_or_else(|| panic!("no usable SlotHashes entry at slot {now_slot}"))
}

/// Canonical 192-byte `GY_SNAP1` snapshot attestation message.
#[allow(clippy::too_many_arguments)]
pub fn snapshot_msg(
    amm: &Pubkey,
    pool: &Pubkey,
    lp_mint: &Pubkey,
    merkle_root: &[u8; 32],
    lp_total_supply: u64,
    min_lp_burn: u64,
    issued_slot: u64,
    slot_hash: &[u8; 32],
) -> [u8; SNAPSHOT_ATTESTATION_MSG_LEN] {
    let mut m = [0u8; SNAPSHOT_ATTESTATION_MSG_LEN];
    m[0..8].copy_from_slice(&SNAPSHOT_ATTESTATION_DOMAIN);
    m[8..40].copy_from_slice(amm.as_ref());
    m[40..72].copy_from_slice(pool.as_ref());
    m[72..104].copy_from_slice(lp_mint.as_ref());
    m[104..136].copy_from_slice(merkle_root);
    m[136..144].copy_from_slice(&lp_total_supply.to_le_bytes());
    m[144..152].copy_from_slice(&min_lp_burn.to_le_bytes());
    m[152..160].copy_from_slice(&issued_slot.to_le_bytes());
    m[160..192].copy_from_slice(slot_hash);
    m
}

/// Build an `ed25519_program` precompile verify instruction in the exact
/// Solana runtime wire format (112 bytes: 16B header + 32B pk + 64B sig).
pub fn ed25519_verify_ix(
    sig: &[u8; 64],
    pk: &[u8; 32],
    msg_offset: u16,
    msg_size: u16,
    msg_ix_index: u16,
) -> Instruction {
    let mut d = Vec::with_capacity(PRECOMPILE_MIN_LEN);
    d.push(1u8); // num_signatures
    d.push(0u8); // padding
    d.extend_from_slice(&(PRECOMPILE_SIG_OFFSET as u16).to_le_bytes());
    d.extend_from_slice(&CUR_INSTRUCTION_INDEX.to_le_bytes());
    d.extend_from_slice(&(PRECOMPILE_PK_OFFSET as u16).to_le_bytes());
    d.extend_from_slice(&CUR_INSTRUCTION_INDEX.to_le_bytes());
    d.extend_from_slice(&msg_offset.to_le_bytes());
    d.extend_from_slice(&msg_size.to_le_bytes());
    d.extend_from_slice(&msg_ix_index.to_le_bytes());
    d.extend_from_slice(pk);
    d.extend_from_slice(sig);
    Instruction::new_with_bytes(ed25519_id(), &d, vec![])
}

/// Sign `msg` with `oracle` and return the canonical `ed25519_program` verify
/// instruction targeting `salvage_pool` at `salvage_ix_index`.
pub fn snapshot_attestation_ix(
    oracle: &Keypair,
    msg: &[u8; SNAPSHOT_ATTESTATION_MSG_LEN],
    salvage_ix_index: u16,
) -> Instruction {
    let sig: [u8; 64] = oracle
        .sign_message(msg)
        .as_ref()
        .try_into()
        .expect("64-byte Ed25519 signature");
    ed25519_verify_ix(
        &sig,
        &oracle.pubkey().to_bytes(),
        SNAPSHOT_IX_MSG_OFFSET as u16,
        SNAPSHOT_ATTESTATION_MSG_LEN as u16,
        salvage_ix_index,
    )
}

/// `grave-vault::update_protocol_config` setting ONLY `min_lp_burn_bps`.
pub fn vault_update_min_lp_burn_bps_ix(
    vault_id: Pubkey,
    min_lp_burn_bps: u16,
    authority: &Pubkey,
) -> Instruction {
    let mut data = anchor_disc("update_protocol_config").to_vec();
    data.extend_from_slice(&[0u8; 8]); // 7 prior Option fields + snapshot_oracle: None
    data.push(1); // min_lp_burn_bps: Some
    data.extend_from_slice(&min_lp_burn_bps.to_le_bytes());
    let cfg_pda = Pubkey::find_program_address(&[b"protocol_config"], &vault_id).0;
    Instruction::new_with_bytes(
        vault_id,
        &data,
        vec![
            AccountMeta::new(cfg_pda, false),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

/// `grave-vault::update_protocol_config` setting ONLY `snapshot_oracle`.
pub fn vault_update_snapshot_oracle_ix(
    vault_id: Pubkey,
    snapshot_oracle: &Pubkey,
    authority: &Pubkey,
) -> Instruction {
    let mut data = anchor_disc("update_protocol_config").to_vec();
    data.extend_from_slice(&[0u8; 7]); // 7 prior Option fields: None
    data.push(1); // snapshot_oracle: Some
    data.extend_from_slice(snapshot_oracle.as_ref());
    data.push(0); // min_lp_burn_bps: None
    let cfg_pda = Pubkey::find_program_address(&[b"protocol_config"], &vault_id).0;
    Instruction::new_with_bytes(
        vault_id,
        &data,
        vec![
            AccountMeta::new(cfg_pda, false),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

// =====================================================================
// P1.7 (OD-4 Option A / DR-015): timelock, governance, and treasury helpers
// =====================================================================

use solana_program_test::ProgramTestContext;
use solana_sdk::{clock::Clock, transaction::Transaction};
use solana_sdk_ids::system_program;

pub const TIMELOCK_72H_SECONDS: i64 = 72 * 60 * 60;

pub fn protocol_treasury_pda(vault_id: Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"protocol_treasury"], &vault_id).0
}

pub fn pending_config_update_pda(program_id: Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"pending_config_update"], &program_id).0
}

/// Advances `Clock::unix_timestamp` by `delta_secs` safely in `solana-program-test`:
/// reads current `Clock`, warps slot by `+1` FIRST (so `SlotHashes` stays usable
/// and blockhash rotates), then sets the updated `Clock` sysvar.
pub async fn advance_clock_seconds(ctx: &mut ProgramTestContext, delta_secs: i64) {
    let mut clock: Clock = ctx.banks_client.get_sysvar().await.expect("Clock sysvar");
    let target_slot = clock.slot + 1;
    let target_ts = clock.unix_timestamp + delta_secs;
    ctx.warp_to_slot(target_slot).expect("warp slot forward");
    clock = ctx.banks_client.get_sysvar().await.expect("Clock sysvar");
    clock.unix_timestamp = target_ts;
    ctx.set_sysvar(&clock);
}

pub async fn read_clock_ts(ctx: &mut ProgramTestContext) -> i64 {
    let clock: Clock = ctx.banks_client.get_sysvar().await.expect("Clock sysvar");
    clock.unix_timestamp
}

pub fn vault_queue_config_update_ix(
    vault_id: Pubkey,
    authority: &Pubkey,
    params_bytes: &[u8],
) -> Instruction {
    let mut data = anchor_disc("queue_config_update").to_vec();
    data.extend_from_slice(params_bytes);
    Instruction::new_with_bytes(
        vault_id,
        &data,
        vec![
            AccountMeta::new_readonly(
                Pubkey::find_program_address(&[b"protocol_config"], &vault_id).0,
                false,
            ),
            AccountMeta::new(pending_config_update_pda(vault_id), false),
            AccountMeta::new(*authority, true),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
    )
}

pub fn vault_execute_config_update_ix(vault_id: Pubkey, authority: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        vault_id,
        &anchor_disc("execute_config_update"),
        vec![
            AccountMeta::new(
                Pubkey::find_program_address(&[b"protocol_config"], &vault_id).0,
                false,
            ),
            AccountMeta::new(pending_config_update_pda(vault_id), false),
            AccountMeta::new(*authority, true),
        ],
    )
}

pub fn vault_cancel_config_update_ix(vault_id: Pubkey, authority: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        vault_id,
        &anchor_disc("cancel_config_update"),
        vec![
            AccountMeta::new_readonly(
                Pubkey::find_program_address(&[b"protocol_config"], &vault_id).0,
                false,
            ),
            AccountMeta::new(pending_config_update_pda(vault_id), false),
            AccountMeta::new(*authority, true),
        ],
    )
}

pub fn vault_min_lp_burn_params(min_lp_burn_bps: u16) -> Vec<u8> {
    let mut b = vec![0u8; 8]; // 7 legacy + snapshot_oracle: None
    b.push(1);
    b.extend_from_slice(&min_lp_burn_bps.to_le_bytes());
    b
}

pub fn vault_snapshot_oracle_params(snapshot_oracle: &Pubkey) -> Vec<u8> {
    let mut b = vec![0u8; 7]; // 7 legacy: None
    b.push(1);
    b.extend_from_slice(snapshot_oracle.as_ref());
    b.push(0); // min_lp_burn_bps: None
    b
}

pub async fn vault_timelocked_update_min_lp_burn_bps(
    ctx: &mut ProgramTestContext,
    vault_id: Pubkey,
    min_lp_burn_bps: u16,
    authority: &Keypair,
) {
    let q_ix = vault_queue_config_update_ix(
        vault_id,
        &authority.pubkey(),
        &vault_min_lp_burn_params(min_lp_burn_bps),
    );
    let bh = ctx.banks_client.get_latest_blockhash().await.unwrap();
    let tx =
        Transaction::new_signed_with_payer(&[q_ix], Some(&authority.pubkey()), &[authority], bh);
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("queue min_lp_burn_bps failed");
    advance_clock_seconds(ctx, TIMELOCK_72H_SECONDS).await;
    let e_ix = vault_execute_config_update_ix(vault_id, &authority.pubkey());
    let bh = ctx.banks_client.get_latest_blockhash().await.unwrap();
    let tx =
        Transaction::new_signed_with_payer(&[e_ix], Some(&authority.pubkey()), &[authority], bh);
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("execute min_lp_burn_bps failed");
}

pub async fn vault_timelocked_update_snapshot_oracle(
    ctx: &mut ProgramTestContext,
    vault_id: Pubkey,
    snapshot_oracle: &Pubkey,
    authority: &Keypair,
) {
    let q_ix = vault_queue_config_update_ix(
        vault_id,
        &authority.pubkey(),
        &vault_snapshot_oracle_params(snapshot_oracle),
    );
    let bh = ctx.banks_client.get_latest_blockhash().await.unwrap();
    let tx =
        Transaction::new_signed_with_payer(&[q_ix], Some(&authority.pubkey()), &[authority], bh);
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("queue snapshot_oracle failed");
    advance_clock_seconds(ctx, TIMELOCK_72H_SECONDS).await;
    let e_ix = vault_execute_config_update_ix(vault_id, &authority.pubkey());
    let bh = ctx.banks_client.get_latest_blockhash().await.unwrap();
    let tx =
        Transaction::new_signed_with_payer(&[e_ix], Some(&authority.pubkey()), &[authority], bh);
    ctx.banks_client
        .process_transaction(tx)
        .await
        .expect("execute snapshot_oracle failed");
}

pub fn propose_authority_ix(
    program_id: Pubkey,
    authority: &Pubkey,
    new_authority: &Pubkey,
) -> Instruction {
    let mut data = anchor_disc("propose_authority").to_vec();
    data.extend_from_slice(new_authority.as_ref());
    Instruction::new_with_bytes(
        program_id,
        &data,
        vec![
            AccountMeta::new(
                Pubkey::find_program_address(&[b"protocol_config"], &program_id).0,
                false,
            ),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

pub fn accept_authority_ix(program_id: Pubkey, pending_authority: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &anchor_disc("accept_authority"),
        vec![
            AccountMeta::new(
                Pubkey::find_program_address(&[b"protocol_config"], &program_id).0,
                false,
            ),
            AccountMeta::new_readonly(*pending_authority, true),
        ],
    )
}

pub fn cancel_authority_transfer_ix(program_id: Pubkey, authority: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &anchor_disc("cancel_authority_transfer"),
        vec![
            AccountMeta::new(
                Pubkey::find_program_address(&[b"protocol_config"], &program_id).0,
                false,
            ),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

pub fn vault_withdraw_protocol_treasury_ix(
    vault_id: Pubkey,
    authority: &Pubkey,
    destination: &Pubkey,
    amount_lamports: u64,
) -> Instruction {
    let mut data = anchor_disc("withdraw_protocol_treasury").to_vec();
    data.extend_from_slice(&amount_lamports.to_le_bytes());
    Instruction::new_with_bytes(
        vault_id,
        &data,
        vec![
            AccountMeta::new_readonly(
                Pubkey::find_program_address(&[b"protocol_config"], &vault_id).0,
                false,
            ),
            AccountMeta::new(protocol_treasury_pda(vault_id), false),
            AccountMeta::new(*destination, false),
            AccountMeta::new_readonly(*authority, true),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
    )
}

pub fn scanner_queue_config_update_ix(
    scanner_id: Pubkey,
    authority: &Pubkey,
    params_bytes: &[u8],
) -> Instruction {
    let mut data = anchor_disc("queue_config_update").to_vec();
    data.extend_from_slice(params_bytes);
    Instruction::new_with_bytes(
        scanner_id,
        &data,
        vec![
            AccountMeta::new_readonly(
                Pubkey::find_program_address(&[b"protocol_config"], &scanner_id).0,
                false,
            ),
            AccountMeta::new(pending_config_update_pda(scanner_id), false),
            AccountMeta::new(*authority, true),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
    )
}

pub fn scanner_execute_config_update_ix(scanner_id: Pubkey, authority: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        scanner_id,
        &anchor_disc("execute_config_update"),
        vec![
            AccountMeta::new(
                Pubkey::find_program_address(&[b"protocol_config"], &scanner_id).0,
                false,
            ),
            AccountMeta::new(pending_config_update_pda(scanner_id), false),
            AccountMeta::new(*authority, true),
        ],
    )
}

pub fn scanner_cancel_config_update_ix(scanner_id: Pubkey, authority: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        scanner_id,
        &anchor_disc("cancel_config_update"),
        vec![
            AccountMeta::new_readonly(
                Pubkey::find_program_address(&[b"protocol_config"], &scanner_id).0,
                false,
            ),
            AccountMeta::new(pending_config_update_pda(scanner_id), false),
            AccountMeta::new(*authority, true),
        ],
    )
}
