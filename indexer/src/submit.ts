// SPDX-License-Identifier: Apache-2.0
//
// Scanner submission — the eighth stage of the Phase 9 indexer pipeline.
// Takes the top scored candidates from the queue and submits them to
// the on-chain GraveScanner Phase 1 (`evaluate_pool_phase_1`).
//
// Q-05 / D-09 canonical C1 evidence path (GY-M1-SPEC-001 §3, §7.3):
//   * Canonical mode (default): consumes a signed `grave-indexer` C1
//     `EvidenceBundle` via `opts.canonicalC1Bundle` or
//     `opts.canonicalC1Provider`, verifies schema, message binding, Ed25519
//     signature, destination/pool/oracle binding, and live SlotHashes sysvar
//     resolution, and submits `(precompileIx, phase1Ix)` with ZERO local
//     oracle secret key custody.
//   * Legacy local signing mode (`config.allowLegacyLocalC1Signing === true`):
//     explicitly opted-in test/dev path that reads a real `(slot, hash)` pair
//     from SlotHashes and signs locally with the activity oracle keypair.
//
// Transaction shape (instructions in order):
//   0: ed25519_program verify  (C1 last-swap attestation)
//   1: GraveScanner::evaluate_pool_phase_1
//
// The precompile's `scannerInstructionIndex` is 1 (the phase 1 ix is
// immediately after the precompile).

import {
  Connection,
  PublicKey,
  Keypair,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";
import nacl from "tweetnacl";
import {
  GraveYieldClient,
  buildAttestationMessage,
  evaluateM1Sourcing,
  fetchRecentSlotHash,
  fetchV4Pool,
  findProgramAddressSync,
  type Phase1Input,
  type V4PoolAccount,
} from "@graveyield/sdk";
import { RAYDIUM_V4_PROGRAM_ID } from "@graveyield/sdk";
import {
  CanonicalC1EvidenceError,
  verifyCanonicalC1Bundle,
  type CanonicalC1EvidenceProvider,
} from "./canonicalC1.js";
import type { IndexerConfig } from "./config.js";
import type { Candidate, SubmissionResult } from "./types.js";

/**
 * Submit a candidate to the on-chain GraveScanner Phase 1.
 *
 * Under Q-05 (default), canonical C1 evidence from `grave-indexer` is
 * required (`opts.canonicalC1Bundle` or `opts.canonicalC1Provider`) and
 * local C1 signing is disabled unless `config.allowLegacyLocalC1Signing`
 * is explicitly `true`.
 */
export async function submitCandidate(
  connection: Connection,
  config: IndexerConfig,
  candidate: Candidate,
  opts?: {
    writer?: Keypair;
    /** Pre-loaded canonical `grave-indexer` C1 EvidenceBundle (JSON object or string). */
    canonicalC1Bundle?: unknown;
    /** Provider for canonical `grave-indexer` C1 EvidenceBundles. */
    canonicalC1Provider?: CanonicalC1EvidenceProvider;
    /** Expected canonical C1 oracle public key override (defaults to `config.activityOraclePublicKey`). */
    expectedOraclePublicKey?: PublicKey;
    /** Legacy local signing oracle keypair (only honored when `config.allowLegacyLocalC1Signing === true`). */
    oracleKeypair?: Keypair;
    /**
     * Test seam: replaces `sendAndConfirmTransaction` so unit tests can
     * capture the assembled transaction without a network. Production
     * callers never pass it.
     */
    sendOverride?: (connection: Connection, tx: Transaction, signers: Keypair[]) => Promise<string>;
  },
): Promise<SubmissionResult> {
  const anchorPda = deriveAnchorPda(config.scannerProgramId, candidate);

  // D-01 M1 sourcing defense-in-depth (GY-M1-ODR-001 §3): fail closed
  // BEFORE any attestation material is verified/produced or any
  // transaction is built. The actual on-chain pool account is authoritative.
  let actualPool: V4PoolAccount | null = null;
  if (config.m1SourcingEnforced ?? true) {
    try {
      actualPool = await fetchV4Pool(connection, candidate.poolAddress);
    } catch (err) {
      return {
        poolAddress: candidate.poolAddress,
        status: "skipped",
        error:
          `m1-sourcing-rejected: unverifiable-orientation — pool account could not be ` +
          `fetched/decoded (fail-closed): ${String((err as { message?: string }).message ?? err)}`,
        anchorPda,
      };
    }
    const verdict = evaluateM1Sourcing(actualPool);
    if (!verdict.accepted) {
      return {
        poolAddress: candidate.poolAddress,
        status: "skipped",
        error: `m1-sourcing-rejected: ${verdict.reason} — ${verdict.detail}`,
        anchorPda,
      };
    }
  }

  // ---- Q-05 Canonical grave-indexer C1 evidence path (preferred & default) ----
  let rawCanonicalBundle: unknown | null = null;
  if (opts?.canonicalC1Bundle !== undefined && opts.canonicalC1Bundle !== null) {
    rawCanonicalBundle = opts.canonicalC1Bundle;
  } else if (opts?.canonicalC1Provider) {
    try {
      rawCanonicalBundle = await opts.canonicalC1Provider.getBundleForPool(candidate.poolAddress);
    } catch (err) {
      return {
        poolAddress: candidate.poolAddress,
        status: "failed",
        error: `canonical-c1-provider-error: ${String((err as { message?: string }).message ?? err)}`,
        anchorPda,
      };
    }
  }

  if (rawCanonicalBundle !== null) {
    const writer = opts?.writer;
    if (!writer) {
      return {
        poolAddress: candidate.poolAddress,
        status: "skipped",
        error: "no writer keypair — cannot pay EligibilityAnchor rent",
        anchorPda,
      };
    }

    try {
      const expectedOracle = opts?.expectedOraclePublicKey ?? config.activityOraclePublicKey;
      const verified = await verifyCanonicalC1Bundle(rawCanonicalBundle, {
        connection,
        expectedCluster: config.cluster,
        expectedScannerProgramId: config.scannerProgramId,
        expectedAmmProgramId: candidate.ammProgramId,
        expectedPoolAddress: candidate.poolAddress,
        expectedOraclePublicKey: expectedOracle,
        verifySlotHashes: true,
      });

      if (actualPool) {
        if (
          verified.bundle.poolIdentity.baseMint !== actualPool.baseMint.toBase58() ||
          verified.bundle.poolIdentity.quoteMint !== actualPool.quoteMint.toBase58()
        ) {
          throw new CanonicalC1EvidenceError(
            "pool-mismatch",
            "canonical C1 bundle baseMint/quoteMint disagrees with live on-chain Raydium V4 pool account",
          );
        }
      }

      const client = new GraveYieldClient({
        connection,
        cluster: config.cluster,
        graveScannerProgramId: config.scannerProgramId,
        graveVaultProgramId: config.vaultProgramId,
      });

      const phase1Input: Phase1Input = {
        ammProgramId: verified.ammProgramId,
        poolAddress: verified.poolAddress,
        derivation: {
          lastSwapUnixTs: verified.bundle.activity.lastSwapUnixTs,
          slot: verified.bundle.issuance.issuedSlot,
          signature: verified.bundle.activity.lastSwapSignature,
        },
        slotHash: verified.slotHash,
        signature: verified.signature,
        oraclePublicKey: verified.oraclePublicKey,
        writer: writer.publicKey,
      };

      const { precompileIx, phase1Ix } = client.buildPhase1Ix(phase1Input);
      const tx = new Transaction().add(precompileIx, phase1Ix);
      const send = opts?.sendOverride ?? sendAndConfirmTransaction;
      const sig = await send(connection, tx, [writer]);

      return {
        poolAddress: candidate.poolAddress,
        signature: sig,
        status: "confirmed",
        anchorPda,
      };
    } catch (err) {
      return {
        poolAddress: candidate.poolAddress,
        status: "failed",
        error:
          err instanceof CanonicalC1EvidenceError
            ? err.message
            : String((err as { message?: string }).message ?? err),
        anchorPda,
      };
    }
  }

  // ---- No canonical bundle supplied: enforce Q-05 fail-closed boundary ----
  const allowLegacyLocal = config.allowLegacyLocalC1Signing === true;
  const oracleKeypair = opts?.oracleKeypair;
  const hasLocalSecret = Boolean(config.activityOracleSecretKey || oracleKeypair);

  if (!allowLegacyLocal) {
    if (opts?.canonicalC1Provider && !hasLocalSecret) {
      return {
        poolAddress: candidate.poolAddress,
        status: "skipped",
        error: `q05-canonical-c1-missing: no canonical grave-indexer EvidenceBundle found for pool ${candidate.poolAddress.toBase58()}`,
        anchorPda,
      };
    }
    if (hasLocalSecret) {
      return {
        poolAddress: candidate.poolAddress,
        status: "skipped",
        error:
          "q05-canonical-c1-required: local C1 oracle signing is disabled (Q-05 / D-09) — " +
          "supply a canonical grave-indexer EvidenceBundle or explicitly set allowLegacyLocalC1Signing=true",
        anchorPda,
      };
    }
    return {
      poolAddress: candidate.poolAddress,
      status: "skipped",
      error:
        "q05-canonical-c1-required: no canonical grave-indexer C1 evidence and no activity oracle key — discovery-only mode",
      anchorPda,
    };
  }

  // ---- Explicit legacy local signing path (ALLOW_LEGACY_LOCAL_C1_SIGNING=true) ----
  if (!hasLocalSecret) {
    return {
      poolAddress: candidate.poolAddress,
      status: "skipped",
      error: "no activity oracle key — discovery-only mode",
      anchorPda,
    };
  }

  const writer = opts?.writer;
  if (!writer) {
    return {
      poolAddress: candidate.poolAddress,
      status: "skipped",
      error: "no writer keypair — cannot pay EligibilityAnchor rent",
      anchorPda,
    };
  }

  try {
    // Canonical (slot, hash) pairing from ONE validated SlotHashes sysvar snapshot.
    const recent = await fetchRecentSlotHash(connection);
    if (!recent) {
      return {
        poolAddress: candidate.poolAddress,
        status: "failed",
        error: "no valid SlotHashes sysvar entry available for attestation issuance",
        anchorPda,
      };
    }
    const issuedSlot = recent.slot;
    const slotHash = recent.hash;

    const att = {
      ammProgramId: RAYDIUM_V4_PROGRAM_ID,
      poolAddress: candidate.poolAddress,
      lastSwapUnixTs: candidate.activity.lastSwapUnixTs,
      issuedSlot,
      slotHash,
    };
    const msg = buildAttestationMessage(att);

    const oracleKp =
      oracleKeypair ?? (await Keypair.fromSecretKey(config.activityOracleSecretKey!));
    const signature = nacl.sign.detached(Buffer.from(msg), oracleKp.secretKey);

    const client = new GraveYieldClient({
      connection,
      cluster: config.cluster,
      graveScannerProgramId: config.scannerProgramId,
      graveVaultProgramId: config.vaultProgramId,
    });

    const phase1Input: Phase1Input = {
      ammProgramId: RAYDIUM_V4_PROGRAM_ID,
      poolAddress: candidate.poolAddress,
      derivation: {
        lastSwapUnixTs: candidate.activity.lastSwapUnixTs,
        slot: issuedSlot,
        signature: candidate.activity.lastSwapSignature,
      },
      slotHash,
      signature: new Uint8Array(signature),
      oraclePublicKey: oracleKp.publicKey,
      writer: writer.publicKey,
    };

    const { precompileIx, phase1Ix } = client.buildPhase1Ix(phase1Input);

    const tx = new Transaction().add(precompileIx, phase1Ix);
    const send = opts?.sendOverride ?? sendAndConfirmTransaction;
    const sig = await send(connection, tx, [writer]);

    return {
      poolAddress: candidate.poolAddress,
      signature: sig,
      status: "confirmed",
      anchorPda,
    };
  } catch (err) {
    return {
      poolAddress: candidate.poolAddress,
      status: "failed",
      error: String((err as { message?: string }).message ?? err),
      anchorPda,
    };
  }
}

/** Derive the EligibilityAnchor PDA for a candidate. */
function deriveAnchorPda(scannerProgramId: PublicKey, candidate: Candidate): PublicKey {
  const [pda] = findProgramAddressSync(
    [
      Buffer.from("eligibility_anchor"),
      RAYDIUM_V4_PROGRAM_ID.toBytes(),
      candidate.poolAddress.toBytes(),
    ],
    scannerProgramId,
  );
  return pda;
}
