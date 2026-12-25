// SPDX-License-Identifier: Apache-2.0
//
// Snapshot attestation verification for `grave-vault::salvage_pool`
// (Roadmap v2.0 Phase 1 Item P1.3 / OD-3 Option A / DR-014).
//
// Closes permissionless fake-Merkle-root theft of `lp_holder_pool_vault`
// (40% of salvage proceeds) and complements `ProtocolConfig.min_lp_burn_bps`
// with a per-pool oracle-signed minimum LP burn floor.
//
// Evidence model (mirrors `grave-scanner/src/attestation.rs`, including the
// P1.1 top-level non-CPI program/payload binding defense):
//
//   1. The protocol snapshot oracle (`ProtocolConfig.snapshot_oracle`) signs a
//      fixed 192-byte domain-separated message (`GY_SNAP1`).
//   2. The transaction carries an `ed25519_program` precompile verify
//      instruction immediately before `salvage_pool` (`current_index - 1`).
//      The Solana runtime cryptographically verifies the signature before
//      `salvage_pool` runs.
//   3. `salvage_pool` inspects the instructions sysvar and proves:
//        * `current_ix.program_id == crate::ID` (blocks CPI-wrapper spoofing),
//        * `precompile_ix.program_id == ED25519_PROGRAM_ID`,
//        * exact 1 signature at pinned canonical offsets (pk@16, sig@48,
//          both in current precompile ix `0xFFFF`),
//        * covered pubkey == `ProtocolConfig.snapshot_oracle` (non-zero),
//        * message span is EXACTLY `[128..320)` (`192` bytes) inside the
//          top-level `salvage_pool` instruction data AND byte-for-byte equal
//          to `params.snapshot_msg`.
//   4. The message binds `(domain, amm_program_id, pool_address, lp_mint,
//      lp_snapshot_merkle_root != 0, lp_total_supply_at_snapshot > 0,
//      0 < min_lp_burn_amount <= lp_total_supply_at_snapshot, issued_slot,
//      slot_hash)`, and `issued_slot` MUST still resolve in `SlotHashes`
//      (~512-slot freshness window) with a byte-exact hash match.
//
// Canonical 192-byte message layout (no Borsh; little-endian integers):
//
//   [  0..  8)  domain                      (8B  — literal b"GY_SNAP1")
//   [  8.. 40)  amm_program_id              (32B)
//   [ 40.. 72)  pool_address                (32B)
//   [ 72..104)  lp_mint                     (32B)
//   [104..136)  lp_snapshot_merkle_root     (32B — must be non-zero)
//   [136..144)  lp_total_supply_at_snapshot (u64 LE — must be > 0)
//   [144..152)  min_lp_burn_amount          (u64 LE — 0 < x <= supply)
//   [152..160)  issued_slot                 (u64 LE — 0 < x <= clock.slot)
//   [160..192)  slot_hash                   (32B — SlotHashes[issued_slot])
//
// `salvage_pool` instruction data layout (Anchor: 8B discriminator + params):
//
//   [  0..  8)  Anchor discriminator
//   [  8.. 40)  params.amm_program_id
//   [ 40.. 72)  params.pool_address
//   [ 72..104)  params.lp_snapshot_merkle_root
//   [104..112)  params.lp_total_supply_at_snapshot (u64 LE)
//   [112..120)  params.min_quote_output_lamports   (u64 LE)
//   [120..128)  params.salvor_lp_amount            (u64 LE)
//   [128..320)  params.snapshot_msg                (192B fixed offset!)
//   [320..   )  params.jupiter_route_data (Vec<u8>),
//               params.max_slippage_bps_override (Option<u16>),
//               params.jupiter_route_accounts_len (u8)

use anchor_lang::prelude::*;
use solana_instructions_sysvar as instructions_sysvar;

use crate::errors::GraveVaultError;

/// Ed25519 signature-verification native program (precompile).
pub const ED25519_PROGRAM_ID: Pubkey = pubkey!("Ed25519SigVerify111111111111111111111111111");

/// 8-byte domain separator preventing cross-protocol or cross-instruction
/// signature replay even if an operator temporarily shares an oracle keypair
/// across `grave-scanner` (112B C1 / 168B C2) and `grave-vault` (192B snapshot).
pub const SNAPSHOT_ATTESTATION_DOMAIN: [u8; 8] = *b"GY_SNAP1";

/// Length of the canonical snapshot attestation message (`192 = 6 * 32` bytes).
pub const SNAPSHOT_ATTESTATION_MSG_LEN: usize = 192;

/// Precompile instruction header: 1-byte signature count + 1 ignored padding
/// byte + 14-byte `Ed25519SignatureOffsets` struct (7 x u16 LE).
pub const ED25519_HEADER_LEN: usize = 16;
/// Ed25519 signature length.
pub const ED25519_SIG_LEN: usize = 64;
/// Ed25519 public key length.
pub const ED25519_PK_LEN: usize = 32;

/// Sentinel instruction index meaning "inside this precompile instruction".
pub const CUR_INSTRUCTION_INDEX: u16 = 0xFFFF;

/// Canonical precompile data placement: pubkey at byte 16, signature at byte 48.
pub const PRECOMPILE_PK_OFFSET: usize = ED25519_HEADER_LEN;
pub const PRECOMPILE_SIG_OFFSET: usize = ED25519_HEADER_LEN + ED25519_PK_LEN;
pub const PRECOMPILE_MIN_LEN: usize = ED25519_HEADER_LEN + ED25519_PK_LEN + ED25519_SIG_LEN;

/// Fixed byte offset of `params.snapshot_msg` inside `salvage_pool` ix data:
/// 8B disc + 32B amm + 32B pool + 32B root + 8B supply + 8B min_quote + 8B lp_amt.
pub const SNAPSHOT_IX_MSG_OFFSET: usize = 8 + 32 + 32 + 32 + 8 + 8 + 8;

/// Minimum `salvage_pool` instruction data length:
/// `SNAPSHOT_IX_MSG_OFFSET + SNAPSHOT_ATTESTATION_MSG_LEN + 4 (empty Vec) + 1 (None) + 1 (u8)`.
pub const SNAPSHOT_IX_MIN_LEN: usize =
    SNAPSHOT_IX_MSG_OFFSET + SNAPSHOT_ATTESTATION_MSG_LEN + 4 + 1 + 1;

/// Bundled inputs for on-chain snapshot attestation verification.
pub struct SnapshotAttestationRef<'a> {
    pub msg: &'a [u8; SNAPSHOT_ATTESTATION_MSG_LEN],
    pub amm_program_id: &'a Pubkey,
    pub pool_address: &'a Pubkey,
    pub lp_mint: &'a Pubkey,
    pub lp_snapshot_merkle_root: &'a [u8; 32],
    pub lp_total_supply_at_snapshot: u64,
    pub oracle: &'a Pubkey,
}

/// Extract `lp_total_supply_at_snapshot` from a 192-byte snapshot message.
pub fn message_lp_total_supply(msg: &[u8; SNAPSHOT_ATTESTATION_MSG_LEN]) -> u64 {
    u64::from_le_bytes(msg[136..144].try_into().expect("fixed 8-byte slice"))
}

/// Extract `min_lp_burn_amount` from a 192-byte snapshot message.
pub fn message_min_lp_burn_amount(msg: &[u8; SNAPSHOT_ATTESTATION_MSG_LEN]) -> u64 {
    u64::from_le_bytes(msg[144..152].try_into().expect("fixed 8-byte slice"))
}

/// Extract `issued_slot` from a 192-byte snapshot message.
pub fn message_issued_slot(msg: &[u8; SNAPSHOT_ATTESTATION_MSG_LEN]) -> u64 {
    u64::from_le_bytes(msg[152..160].try_into().expect("fixed 8-byte slice"))
}

/// Validate the `ed25519_program` verify instruction immediately preceding
/// `salvage_pool` against the top-level `salvage_pool` instruction and
/// deserialized `params.snapshot_msg`.
///
/// Mirrors `grave-scanner::attestation::verify_ed25519_offsets_at` (including
/// the P1.1 CPI-wrapper spoofing defense: pins `vault_ix.program_id == crate::ID`
/// AND byte-exact equality `&vault_ix.data[128..320] == expected_msg`).
pub fn verify_ed25519_offsets(
    precompile_ix: &anchor_lang::solana_program::instruction::Instruction,
    vault_ix_index: u16,
    vault_ix: &anchor_lang::solana_program::instruction::Instruction,
    expected_msg: &[u8; SNAPSHOT_ATTESTATION_MSG_LEN],
    oracle: &Pubkey,
) -> Result<()> {
    require_keys_eq!(
        precompile_ix.program_id,
        ED25519_PROGRAM_ID,
        GraveVaultError::SnapshotAttestationMissing
    );

    // CPI-spoofing defense (mirrors P1.1): the instructions sysvar returns the
    // TOP-LEVEL instruction at `current_index`, never a CPI frame. Pinning
    // `vault_ix.program_id == crate::ID` ensures no attacker wrapper program
    // can satisfy the precompile check on its own instruction data while
    // passing a forged `params.snapshot_msg` to `grave_vault` via CPI.
    require_keys_eq!(
        vault_ix.program_id,
        crate::ID,
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );

    let d = precompile_ix.data.as_slice();
    require!(
        d.len() >= PRECOMPILE_MIN_LEN,
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );

    let num_signatures = u16::from(d[0]);
    let sig_offset = u16::from_le_bytes([d[2], d[3]]) as usize;
    let sig_ix_index = u16::from_le_bytes([d[4], d[5]]);
    let pk_offset = u16::from_le_bytes([d[6], d[7]]) as usize;
    let pk_ix_index = u16::from_le_bytes([d[8], d[9]]);
    let msg_data_offset = u16::from_le_bytes([d[10], d[11]]) as usize;
    let msg_data_size = u16::from_le_bytes([d[12], d[13]]) as usize;
    let msg_ix_index = u16::from_le_bytes([d[14], d[15]]);

    require!(
        num_signatures == 1,
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );
    require!(
        sig_ix_index == CUR_INSTRUCTION_INDEX
            && sig_offset == PRECOMPILE_SIG_OFFSET
            && sig_offset
                .checked_add(ED25519_SIG_LEN)
                .is_some_and(|end| end <= d.len()),
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );
    require!(
        pk_ix_index == CUR_INSTRUCTION_INDEX
            && pk_offset == PRECOMPILE_PK_OFFSET
            && pk_offset
                .checked_add(ED25519_PK_LEN)
                .is_some_and(|end| end <= d.len()),
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );

    // Reject a zeroed oracle key defensively and require exact match with the
    // configured `ProtocolConfig.snapshot_oracle`.
    require!(
        *oracle != Pubkey::default()
            && &d[pk_offset..pk_offset + ED25519_PK_LEN] == oracle.as_array(),
        GraveVaultError::SnapshotOracleMismatch
    );

    require!(
        vault_ix_index != CUR_INSTRUCTION_INDEX && msg_ix_index == vault_ix_index,
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );
    require!(
        msg_data_offset == SNAPSHOT_IX_MSG_OFFSET && msg_data_size == SNAPSHOT_ATTESTATION_MSG_LEN,
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );

    let vault_ix_data = vault_ix.data.as_slice();
    let msg_end = SNAPSHOT_IX_MSG_OFFSET
        .checked_add(SNAPSHOT_ATTESTATION_MSG_LEN)
        .ok_or(GraveVaultError::InvalidSnapshotAttestationOffsets)?;
    require!(
        vault_ix_data.len() >= SNAPSHOT_IX_MIN_LEN && msg_end <= vault_ix_data.len(),
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );
    require!(
        &vault_ix_data[SNAPSHOT_IX_MSG_OFFSET..msg_end] == expected_msg.as_slice(),
        GraveVaultError::InvalidSnapshotAttestationOffsets
    );

    Ok(())
}

/// Look up `target_slot` in raw `SlotHashes` sysvar bytes.
///
/// Layout: `u64` LE count followed by `(slot: u64 LE, hash: [u8; 32])` entries
/// (40 bytes each). Returns `None` if absent or malformed (fail closed).
pub fn slot_hash_lookup(slot_hashes_data: &[u8], target_slot: u64) -> Option<[u8; 32]> {
    if slot_hashes_data.len() < 8 {
        return None;
    }
    let count = u64::from_le_bytes(
        slot_hashes_data[0..8]
            .try_into()
            .expect("fixed 8-byte slice"),
    );
    for i in 0..count {
        let entry_off = usize::try_from(i).ok()?.checked_mul(40)?;
        let base = 8usize.checked_add(entry_off)?;
        let end = base.checked_add(40)?;
        if end > slot_hashes_data.len() {
            return None;
        }
        let slot = u64::from_le_bytes(
            slot_hashes_data[base..base + 8]
                .try_into()
                .expect("fixed 8-byte slice"),
        );
        if slot == target_slot {
            return Some(
                slot_hashes_data[base + 8..end]
                    .try_into()
                    .expect("fixed 32-byte slice"),
            );
        }
    }
    None
}

/// Validate the 192-byte snapshot attestation message fields against the
/// salvage context and `SlotHashes` freshness window.
///
/// Returns the attested `min_lp_burn_amount` on success.
#[allow(clippy::too_many_arguments)]
pub fn verify_snapshot_message(
    msg: &[u8; SNAPSHOT_ATTESTATION_MSG_LEN],
    amm_program_id: &Pubkey,
    pool_address: &Pubkey,
    lp_mint: &Pubkey,
    lp_snapshot_merkle_root: &[u8; 32],
    lp_total_supply_at_snapshot: u64,
    now_slot: u64,
    slot_hashes_data: &[u8],
) -> Result<u64> {
    require!(
        &msg[0..8] == SNAPSHOT_ATTESTATION_DOMAIN.as_slice(),
        GraveVaultError::SnapshotAttestationBindingMismatch
    );
    require!(
        &msg[8..40] == amm_program_id.as_ref()
            && &msg[40..72] == pool_address.as_ref()
            && &msg[72..104] == lp_mint.as_ref(),
        GraveVaultError::SnapshotAttestationBindingMismatch
    );
    require!(
        *lp_snapshot_merkle_root != [0u8; 32]
            && &msg[104..136] == lp_snapshot_merkle_root.as_slice(),
        GraveVaultError::SnapshotAttestationBindingMismatch
    );

    let msg_supply = message_lp_total_supply(msg);
    require!(
        lp_total_supply_at_snapshot > 0 && msg_supply == lp_total_supply_at_snapshot,
        GraveVaultError::SnapshotAttestationBindingMismatch
    );

    let min_lp_burn_amount = message_min_lp_burn_amount(msg);
    require!(
        min_lp_burn_amount > 0 && min_lp_burn_amount <= lp_total_supply_at_snapshot,
        GraveVaultError::SnapshotAttestationBindingMismatch
    );

    let issued_slot = message_issued_slot(msg);
    require!(
        issued_slot > 0 && issued_slot <= now_slot,
        GraveVaultError::SnapshotAttestationSlotInvalid
    );

    let resolved_hash = slot_hash_lookup(slot_hashes_data, issued_slot);
    require!(
        resolved_hash.is_some(),
        GraveVaultError::SnapshotAttestationStale
    );
    require!(
        resolved_hash == Some(msg[160..192].try_into().expect("fixed 32-byte slice")),
        GraveVaultError::SnapshotAttestationSlotHashMismatch
    );

    Ok(min_lp_burn_amount)
}

fn load_instruction_pair(
    instruction_sysvar: &UncheckedAccount,
) -> Result<(
    anchor_lang::solana_program::instruction::Instruction,
    anchor_lang::solana_program::instruction::Instruction,
    u16,
)> {
    let sysvar_info = instruction_sysvar.to_account_info();
    let current_index = instructions_sysvar::load_current_index_checked(&sysvar_info)
        .map_err(|_| GraveVaultError::SnapshotAttestationMissing)?;
    require!(
        current_index >= 1,
        GraveVaultError::SnapshotAttestationMissing
    );

    let vault_ix =
        instructions_sysvar::load_instruction_at_checked(current_index as usize, &sysvar_info)
            .map_err(|_| GraveVaultError::SnapshotAttestationMissing)?;
    let precompile_ix = instructions_sysvar::load_instruction_at_checked(
        (current_index - 1) as usize,
        &sysvar_info,
    )
    .map_err(|_| GraveVaultError::SnapshotAttestationMissing)?;
    Ok((precompile_ix, vault_ix, current_index))
}

/// Full on-chain snapshot attestation verification path used by `salvage_pool`.
///
/// Marked `#[inline(never)]` so the 192-byte attestation check keeps its own
/// bounded stack frame separate from `salvage_pool::handler`'s CPI frame.
#[inline(never)]
pub fn verify_snapshot_attestation(
    instruction_sysvar: &UncheckedAccount,
    slot_hashes: &UncheckedAccount,
    att: SnapshotAttestationRef<'_>,
    now_slot: u64,
) -> Result<u64> {
    let (precompile_ix, vault_ix, current_index) = load_instruction_pair(instruction_sysvar)?;

    verify_ed25519_offsets(
        &precompile_ix,
        current_index,
        &vault_ix,
        att.msg,
        att.oracle,
    )?;

    let slot_hashes_data = slot_hashes
        .try_borrow_data()
        .map_err(|_| GraveVaultError::SnapshotAttestationMissing)?;

    verify_snapshot_message(
        att.msg,
        att.amm_program_id,
        att.pool_address,
        att.lp_mint,
        att.lp_snapshot_merkle_root,
        att.lp_total_supply_at_snapshot,
        now_slot,
        &slot_hashes_data,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instructions::salvage_pool::SalvagePoolParams;
    use anchor_lang::solana_program::instruction::Instruction;
    use proptest::prelude::*;

    #[allow(clippy::too_many_arguments)]
    fn build_snapshot_msg(
        amm: &Pubkey,
        pool: &Pubkey,
        lp_mint: &Pubkey,
        merkle_root: &[u8; 32],
        lp_supply: u64,
        min_lp_burn: u64,
        issued_slot: u64,
        slot_hash: &[u8; 32],
    ) -> [u8; SNAPSHOT_ATTESTATION_MSG_LEN] {
        let mut msg = [0u8; SNAPSHOT_ATTESTATION_MSG_LEN];
        msg[0..8].copy_from_slice(&SNAPSHOT_ATTESTATION_DOMAIN);
        msg[8..40].copy_from_slice(amm.as_ref());
        msg[40..72].copy_from_slice(pool.as_ref());
        msg[72..104].copy_from_slice(lp_mint.as_ref());
        msg[104..136].copy_from_slice(merkle_root);
        msg[136..144].copy_from_slice(&lp_supply.to_le_bytes());
        msg[144..152].copy_from_slice(&min_lp_burn.to_le_bytes());
        msg[152..160].copy_from_slice(&issued_slot.to_le_bytes());
        msg[160..192].copy_from_slice(slot_hash);
        msg
    }

    fn build_precompile_ix(
        oracle: &Pubkey,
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
        d.extend_from_slice(oracle.as_ref());
        d.extend_from_slice(&[0xABu8; ED25519_SIG_LEN]);
        Instruction::new_with_bytes(ED25519_PROGRAM_ID, &d, vec![])
    }

    fn build_vault_ix(program_id: Pubkey, params: &SalvagePoolParams) -> Instruction {
        let mut data = vec![0xDEu8; 8]; // 8-byte Anchor discriminator
        params.serialize(&mut data).expect("borsh serialize params");
        Instruction::new_with_bytes(program_id, &data, vec![])
    }

    fn build_slot_hashes(entries: &[(u64, [u8; 32])]) -> Vec<u8> {
        let mut buf = Vec::with_capacity(8 + entries.len() * 40);
        buf.extend_from_slice(&(entries.len() as u64).to_le_bytes());
        for (slot, h) in entries {
            buf.extend_from_slice(&slot.to_le_bytes());
            buf.extend_from_slice(h);
        }
        buf
    }

    fn sample_params(
        amm: Pubkey,
        pool: Pubkey,
        root: [u8; 32],
        supply: u64,
        msg: [u8; SNAPSHOT_ATTESTATION_MSG_LEN],
    ) -> SalvagePoolParams {
        SalvagePoolParams {
            amm_program_id: amm,
            pool_address: pool,
            lp_snapshot_merkle_root: root,
            lp_total_supply_at_snapshot: supply,
            min_quote_output_lamports: 1_000,
            salvor_lp_amount: 100,
            snapshot_msg: msg,
            jupiter_route_data: vec![1, 2, 3, 4],
            max_slippage_bps_override: Some(250),
            jupiter_route_accounts_len: 5,
        }
    }

    /// Compile-and-test pin: `SalvagePoolParams` Borsh encoding MUST place
    /// `snapshot_msg` at exact byte offset `SNAPSHOT_IX_MSG_OFFSET` (128),
    /// regardless of `jupiter_route_data` length or `max_slippage_bps_override`.
    #[test]
    fn salvage_pool_params_places_snapshot_msg_at_exact_fixed_offset_128() {
        let amm = Pubkey::new_unique();
        let pool = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let root = [0x33u8; 32];
        let hash = [0x44u8; 32];
        let msg = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 10_000, 100, 50, &hash);

        for (route_data, override_bps) in [
            (vec![], None),
            (vec![0xAA; 17], Some(150)),
            (vec![0xBB; 300], None),
        ] {
            let params = SalvagePoolParams {
                amm_program_id: amm,
                pool_address: pool,
                lp_snapshot_merkle_root: root,
                lp_total_supply_at_snapshot: 10_000,
                min_quote_output_lamports: 500,
                salvor_lp_amount: 100,
                snapshot_msg: msg,
                jupiter_route_data: route_data,
                max_slippage_bps_override: override_bps,
                jupiter_route_accounts_len: 0,
            };
            let ix = build_vault_ix(crate::ID, &params);
            assert!(ix.data.len() >= SNAPSHOT_IX_MIN_LEN);
            assert_eq!(
                &ix.data
                    [SNAPSHOT_IX_MSG_OFFSET..SNAPSHOT_IX_MSG_OFFSET + SNAPSHOT_ATTESTATION_MSG_LEN],
                &msg
            );
        }
    }

    #[test]
    fn p1_3_honest_attestation_and_offsets_pass() {
        let oracle = Pubkey::new_unique();
        let amm = Pubkey::new_unique();
        let pool = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let root = [0x77u8; 32];
        let hash = [0x88u8; 32];
        let msg = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 500, &hash);
        let params = sample_params(amm, pool, root, 100_000, msg);
        let vault_ix = build_vault_ix(crate::ID, &params);
        let precompile_ix = build_precompile_ix(
            &oracle,
            SNAPSHOT_IX_MSG_OFFSET as u16,
            SNAPSHOT_ATTESTATION_MSG_LEN as u16,
            1,
        );

        verify_ed25519_offsets(&precompile_ix, 1, &vault_ix, &msg, &oracle).unwrap();

        let slot_hashes = build_slot_hashes(&[(500, hash), (499, [0x11; 32])]);
        let min_burn = verify_snapshot_message(
            &msg,
            &amm,
            &pool,
            &lp_mint,
            &root,
            100_000,
            510,
            &slot_hashes,
        )
        .unwrap();
        assert_eq!(min_burn, 1_000);
    }

    #[test]
    fn p1_3_cpi_spoof_wrapper_and_payload_mismatch_revert_7024() {
        let oracle = Pubkey::new_unique();
        let amm = Pubkey::new_unique();
        let pool = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let root = [0x77u8; 32];
        let hash = [0x88u8; 32];
        let msg = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 500, &hash);
        let params = sample_params(amm, pool, root, 100_000, msg);
        let pre = build_precompile_ix(
            &oracle,
            SNAPSHOT_IX_MSG_OFFSET as u16,
            SNAPSHOT_ATTESTATION_MSG_LEN as u16,
            1,
        );

        // Foreign wrapper program ID -> 7024 even with matching msg bytes.
        let wrapper_ix = build_vault_ix(Pubkey::new_unique(), &params);
        assert_eq!(
            verify_ed25519_offsets(&pre, 1, &wrapper_ix, &msg, &oracle).unwrap_err(),
            GraveVaultError::InvalidSnapshotAttestationOffsets.into()
        );

        // Matching crate::ID but forged expected_msg != top-level ix bytes -> 7024.
        let vault_ix = build_vault_ix(crate::ID, &params);
        let mut forged_msg = msg;
        forged_msg[104] ^= 0xFF;
        assert_eq!(
            verify_ed25519_offsets(&pre, 1, &vault_ix, &forged_msg, &oracle).unwrap_err(),
            GraveVaultError::InvalidSnapshotAttestationOffsets.into()
        );
    }

    #[test]
    fn p1_3_wrong_precompile_and_wrong_oracle_and_zero_oracle_rejected() {
        let oracle = Pubkey::new_unique();
        let other = Pubkey::new_unique();
        let amm = Pubkey::new_unique();
        let pool = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let root = [0x77u8; 32];
        let hash = [0x88u8; 32];
        let msg = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 500, &hash);
        let params = sample_params(amm, pool, root, 100_000, msg);
        let vault_ix = build_vault_ix(crate::ID, &params);

        // Non-ed25519 preceding ix -> 7023
        let mut bad_prog_pre = build_precompile_ix(
            &oracle,
            SNAPSHOT_IX_MSG_OFFSET as u16,
            SNAPSHOT_ATTESTATION_MSG_LEN as u16,
            1,
        );
        bad_prog_pre.program_id = Pubkey::new_unique();
        assert_eq!(
            verify_ed25519_offsets(&bad_prog_pre, 1, &vault_ix, &msg, &oracle).unwrap_err(),
            GraveVaultError::SnapshotAttestationMissing.into()
        );

        // Wrong oracle -> 7025
        let wrong_oracle_pre = build_precompile_ix(
            &other,
            SNAPSHOT_IX_MSG_OFFSET as u16,
            SNAPSHOT_ATTESTATION_MSG_LEN as u16,
            1,
        );
        assert_eq!(
            verify_ed25519_offsets(&wrong_oracle_pre, 1, &vault_ix, &msg, &oracle).unwrap_err(),
            GraveVaultError::SnapshotOracleMismatch.into()
        );

        // Zero configured oracle -> 7025 even if precompile supplies default key
        let zero_pre = build_precompile_ix(
            &Pubkey::default(),
            SNAPSHOT_IX_MSG_OFFSET as u16,
            SNAPSHOT_ATTESTATION_MSG_LEN as u16,
            1,
        );
        assert_eq!(
            verify_ed25519_offsets(&zero_pre, 1, &vault_ix, &msg, &Pubkey::default()).unwrap_err(),
            GraveVaultError::SnapshotOracleMismatch.into()
        );
    }

    #[test]
    fn p1_3_message_binding_and_freshness_matrix() {
        let amm = Pubkey::new_unique();
        let pool = Pubkey::new_unique();
        let lp_mint = Pubkey::new_unique();
        let root = [0x55u8; 32];
        let hash = [0x66u8; 32];
        let slot_hashes = build_slot_hashes(&[(500, hash)]);

        // Wrong domain -> 7026
        let mut bad_domain =
            build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 500, &hash);
        bad_domain[7] = b'2';
        assert_eq!(
            verify_snapshot_message(
                &bad_domain,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationBindingMismatch.into()
        );

        // Zero merkle root -> 7026
        let zero_root = [0u8; 32];
        let zero_root_msg = build_snapshot_msg(
            &amm, &pool, &lp_mint, &zero_root, 100_000, 1_000, 500, &hash,
        );
        assert_eq!(
            verify_snapshot_message(
                &zero_root_msg,
                &amm,
                &pool,
                &lp_mint,
                &zero_root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationBindingMismatch.into()
        );

        // Attested root differs from submitted root -> 7026
        let good_msg = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 500, &hash);
        assert_eq!(
            verify_snapshot_message(
                &good_msg,
                &amm,
                &pool,
                &lp_mint,
                &[0x99; 32],
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationBindingMismatch.into()
        );

        // min_lp_burn_amount == 0 or > supply -> 7026
        let zero_burn = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 0, 500, &hash);
        assert_eq!(
            verify_snapshot_message(
                &zero_burn,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationBindingMismatch.into()
        );
        let over_burn =
            build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 100_001, 500, &hash);
        assert_eq!(
            verify_snapshot_message(
                &over_burn,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationBindingMismatch.into()
        );

        // issued_slot == 0 or > now_slot -> 7029
        let slot_zero = build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 0, &hash);
        assert_eq!(
            verify_snapshot_message(
                &slot_zero,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationSlotInvalid.into()
        );
        assert_eq!(
            verify_snapshot_message(
                &good_msg,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                499,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationSlotInvalid.into()
        );

        // Stale slot not in SlotHashes -> 7027
        let stale_msg =
            build_snapshot_msg(&amm, &pool, &lp_mint, &root, 100_000, 1_000, 400, &hash);
        assert_eq!(
            verify_snapshot_message(
                &stale_msg,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationStale.into()
        );

        // Wrong slot hash -> 7028
        let wrong_hash = build_snapshot_msg(
            &amm,
            &pool,
            &lp_mint,
            &root,
            100_000,
            1_000,
            500,
            &[0xFF; 32],
        );
        assert_eq!(
            verify_snapshot_message(
                &wrong_hash,
                &amm,
                &pool,
                &lp_mint,
                &root,
                100_000,
                510,
                &slot_hashes,
            )
            .unwrap_err(),
            GraveVaultError::SnapshotAttestationSlotHashMismatch.into()
        );
    }

    proptest! {
        #[test]
        fn slot_hash_lookup_never_panics_on_arbitrary_bytes(
            raw in prop::collection::vec(any::<u8>(), 0..512),
            target_slot in any::<u64>(),
        ) {
            let _ = slot_hash_lookup(&raw, target_slot);
        }
    }
}
