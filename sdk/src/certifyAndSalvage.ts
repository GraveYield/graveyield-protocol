// SPDX-License-Identifier: Apache-2.0
//
// certifyAndSalvage — one-step bundle helper.
//
// EligibilityCert TTL is 1 hour. Submitting Phase-2 certify and salvage_pool
// in separate transactions risks the cert expiring before salvage lands.
// This helper packs both into a single atomic Solana transaction so the
// salvor never races the cert TTL against network congestion.
//
// Transaction shape (instructions in order):
//   0: ed25519_program verify  (C1 last-swap attestation)
//   1: GraveScanner::evaluate_pool_phase_2
//   2: ed25519_program verify  (GY_SNAP1 snapshot attestation, when provided)
//   3: GraveVault::salvage_pool
//
// The C1 precompile's `scannerInstructionIndex` is 1, and the optional
// snapshot precompile's `salvageInstructionIndex` defaults to 3.

import type { PublicKey, TransactionInstruction } from "@solana/web3.js";
import type { GraveYieldClient, Phase2Input } from "./client.js";
import type { SalvagePoolIxInput } from "./salvagePool.js";
import { buildSnapshotEd25519VerifyInstruction } from "./snapshotAttestation.js";

/** Inputs to `buildCertifyAndSalvage`. */
export interface CertifyAndSalvageInput {
  client: GraveYieldClient;
  /** The phase-2 certify inputs (C1 precompile + evaluate_pool_phase_2). */
  phase2: Phase2Input;
  /** The salvage_pool inputs (Merkle root, snapshotMsg, Jupiter route, etc.). */
  salvage: SalvagePoolIxInput;
  /** Optional P1.3 snapshot oracle signature bundle to emit `snapshotPrecompileIx`. */
  snapshotAttestation?: {
    signature: Uint8Array;
    oraclePublicKey: PublicKey;
    salvageInstructionIndex?: number;
  };
}

/** The bundle: C1 precompile + phase-2 certify + optional snapshot precompile + salvage_pool. */
export interface CertifyAndSalvageOutput {
  /** Ed25519 precompile ix for C1 — precedes `certifyIx`. */
  precompileIx: TransactionInstruction;
  /** Phase-2 evaluate_pool instruction. */
  certifyIx: TransactionInstruction;
  /** Optional Ed25519 precompile ix for `GY_SNAP1` — precedes `salvageIx`. */
  snapshotPrecompileIx?: TransactionInstruction;
  /** salvage_pool instruction. */
  salvageIx: TransactionInstruction;
}

/**
 * Build the `(precompileIx, certifyIx, [snapshotPrecompileIx], salvageIx)`
 * instruction bundle. The caller assembles them into a single atomic
 * transaction with appropriate priority fee + compute budget.
 */
export async function buildCertifyAndSalvage(
  input: CertifyAndSalvageInput,
): Promise<CertifyAndSalvageOutput> {
  const { precompileIx, phase2Ix } = input.client.buildPhase2Ix(input.phase2);
  const { buildSalvagePoolIx } = await import("./salvagePool.js");
  const salvageIx = buildSalvagePoolIx(input.salvage);
  const out: CertifyAndSalvageOutput = { precompileIx, certifyIx: phase2Ix, salvageIx };
  if (input.snapshotAttestation) {
    out.snapshotPrecompileIx = buildSnapshotEd25519VerifyInstruction({
      signature: input.snapshotAttestation.signature,
      oraclePublicKey: input.snapshotAttestation.oraclePublicKey,
      salvageInstructionIndex:
        input.snapshotAttestation.salvageInstructionIndex ??
        (input.phase2.scannerInstructionIndex ?? 1) + 2,
    });
  }
  return out;
}
