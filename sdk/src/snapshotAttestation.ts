// SPDX-License-Identifier: Apache-2.0
//
// GraveVault LP-holder snapshot attestation (P1.3 / OD-3 Option A / DR-014).
//
// Byte-locked mirror of `programs/grave-vault/src/attestation.rs`.
// Fixed 192-byte domain-separated message layout (`GY_SNAP1`):
//
//   [0..8)     "GY_SNAP1" (8-byte domain tag)
//   [8..40)    amm_program_id (Pubkey)
//   [40..72)   pool_address (Pubkey)
//   [72..104)  lp_mint (Pubkey)
//   [104..136) lp_snapshot_merkle_root (32B, non-zero)
//   [136..144) lp_total_supply_at_snapshot (u64 LE, > 0)
//   [144..152) min_lp_burn_amount (u64 LE, 0 < x <= supply)
//   [152..160) issued_slot (u64 LE, 0 < x <= clock.slot)
//   [160..192) slot_hash (32B, SlotHashes sysvar entry for issued_slot)
//
// Embedded at fixed byte offset 128..320 inside `salvage_pool` instruction
// data (immediately after `salvor_lp_amount`, before variable-length
// `jupiter_route_data`). Verified by an immediately-preceding
// `ed25519_program` verify instruction against `ProtocolConfig.snapshot_oracle`.

import { PublicKey, TransactionInstruction } from "@solana/web3.js";
import { buildEd25519VerifyInstruction } from "./lastSwapAttestation.js";

/** 8-byte domain tag: ASCII `"GY_SNAP1"`. */
export const SNAPSHOT_ATTESTATION_DOMAIN = new Uint8Array([
  0x47, 0x59, 0x5f, 0x53, 0x4e, 0x41, 0x50, 0x31,
]);

/** Canonical snapshot attestation message length in bytes (192 = 6 * 32). */
export const SNAPSHOT_ATTESTATION_MSG_LEN = 192;

/** Fixed byte offset of `params.snapshot_msg` inside `salvage_pool` ix data:
 *  8B disc + 32B amm + 32B pool + 32B root + 8B supply + 8B min_quote + 8B lp_amt. */
export const SNAPSHOT_IX_MSG_OFFSET = 128;

/** Minimum `salvage_pool` instruction data length (empty route, None override). */
export const SNAPSHOT_IX_MIN_LEN = 326;

/** A parsed GraveVault P1.3 `GY_SNAP1` snapshot attestation. */
export interface SnapshotAttestation {
  ammProgramId: PublicKey;
  poolAddress: PublicKey;
  lpMint: PublicKey;
  lpSnapshotMerkleRoot: Uint8Array;
  lpTotalSupplyAtSnapshot: bigint | number;
  minLpBurnAmount: bigint | number;
  issuedSlot: number | bigint;
  slotHash: Uint8Array;
}

/** Serialize a snapshot attestation into the canonical 192-byte `GY_SNAP1` payload. */
export function buildSnapshotAttestationMessage(att: SnapshotAttestation): Uint8Array {
  if (att.lpSnapshotMerkleRoot.length !== 32) {
    throw new Error(
      `lpSnapshotMerkleRoot must be 32 bytes (got ${att.lpSnapshotMerkleRoot.length})`,
    );
  }
  if (att.slotHash.length !== 32) {
    throw new Error(`slotHash must be 32 bytes (got ${att.slotHash.length})`);
  }
  const msg = new Uint8Array(SNAPSHOT_ATTESTATION_MSG_LEN);
  msg.set(SNAPSHOT_ATTESTATION_DOMAIN, 0);
  msg.set(att.ammProgramId.toBytes(), 8);
  msg.set(att.poolAddress.toBytes(), 40);
  msg.set(att.lpMint.toBytes(), 72);
  msg.set(att.lpSnapshotMerkleRoot, 104);
  const view = new DataView(msg.buffer);
  view.setBigUint64(136, BigInt(att.lpTotalSupplyAtSnapshot), true);
  view.setBigUint64(144, BigInt(att.minLpBurnAmount), true);
  view.setBigUint64(152, BigInt(att.issuedSlot), true);
  msg.set(att.slotHash, 160);
  return msg;
}

/** Parse and validate a 192-byte `GY_SNAP1` snapshot attestation message. */
export function parseSnapshotAttestationMessage(bytes: Uint8Array): SnapshotAttestation {
  if (bytes.length !== SNAPSHOT_ATTESTATION_MSG_LEN) {
    throw new Error(
      `snapshot attestation message must be ${SNAPSHOT_ATTESTATION_MSG_LEN} bytes (got ${bytes.length})`,
    );
  }
  for (let i = 0; i < SNAPSHOT_ATTESTATION_DOMAIN.length; i++) {
    if (bytes[i] !== SNAPSHOT_ATTESTATION_DOMAIN[i]) {
      throw new Error("snapshot attestation domain tag mismatch (expected GY_SNAP1)");
    }
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  return {
    ammProgramId: new PublicKey(bytes.slice(8, 40)),
    poolAddress: new PublicKey(bytes.slice(40, 72)),
    lpMint: new PublicKey(bytes.slice(72, 104)),
    lpSnapshotMerkleRoot: bytes.slice(104, 136),
    lpTotalSupplyAtSnapshot: view.getBigUint64(136, true),
    minLpBurnAmount: view.getBigUint64(144, true),
    issuedSlot: Number(view.getBigUint64(152, true)),
    slotHash: bytes.slice(160, 192),
  };
}

/**
 * Build the `ed25519_program` verify instruction that must immediately
 * precede `GraveVault::salvage_pool` in the same transaction.
 */
export function buildSnapshotEd25519VerifyInstruction(opts: {
  /** 64-byte Ed25519 signature over the 192-byte `GY_SNAP1` message. */
  signature: Uint8Array;
  /** The snapshot oracle public key matching `ProtocolConfig.snapshot_oracle`. */
  oraclePublicKey: PublicKey;
  /** Transaction instruction index of `salvage_pool`. */
  salvageInstructionIndex: number;
}): TransactionInstruction {
  return buildEd25519VerifyInstruction({
    signature: opts.signature,
    oraclePublicKey: opts.oraclePublicKey,
    message: new Uint8Array(SNAPSHOT_ATTESTATION_MSG_LEN),
    scannerInstructionIndex: opts.salvageInstructionIndex,
    messageAddressOffset: SNAPSHOT_IX_MSG_OFFSET,
  });
}

/**
 * Compute the governance minimum LP burn floor mirroring Rust
 * `salvage_pool::min_lp_burn_required`:
 * `ceil(lpSupply * minLpBurnBps / 10_000).max(1)` when `lpSupply > 0`.
 */
export function minLpBurnRequired(lpSupply: bigint, minLpBurnBps: number): bigint {
  if (lpSupply <= 0n) return 0n;
  if (!Number.isInteger(minLpBurnBps) || minLpBurnBps < 1 || minLpBurnBps > 10_000) {
    throw new RangeError(`minLpBurnBps must be an integer in 1..=10000 (got ${minLpBurnBps})`);
  }
  const required = (lpSupply * BigInt(minLpBurnBps) + 9_999n) / 10_000n;
  return required > 0n ? required : 1n;
}
