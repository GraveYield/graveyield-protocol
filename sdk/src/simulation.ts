// SPDX-License-Identifier: Apache-2.0
//
// Simulation helpers — thin wrappers over `Connection.simulateTransaction`
// that surface parseable results to SDK consumers. Used by every
// top-level SDK operation that bundles a transaction (Phase 8 contract:
// "simulation helpers" in the handoff §4 list).

import {
  type Connection,
  type Transaction,
  VersionedTransaction,
  type SimulatedTransactionResponse,
  type Commitment,
} from "@solana/web3.js";
import { decodeGraveYieldError, type DecodedGraveYieldError } from "./errors.js";

/** Result of a simulation run through the SDK. */
export interface SdkSimulationResult {
  /** Raw transaction-level result from web3.js. */
  raw: SimulatedTransactionResponse;
  /** Decoded GraveYield custom error if the simulation reverted with one. */
  graveYieldError?: DecodedGraveYieldError | undefined;
  /** Convenience: true iff the simulation would commit. */
  ok: boolean;
  /** Logs of the simulated transaction (if any). */
  logs: string[] | null;
  /** Units consumed (if reported). */
  unitsConsumed?: number | undefined;
}

/**
 * Simulate a built legacy or v0 `VersionedTransaction`. The transaction
 * MUST already carry a valid blockhash — `simulateTransaction` will
 * reject otherwise.
 */
export async function simulateTransaction(
  connection: Connection,
  tx: Transaction | VersionedTransaction,
  opts?: {
    commitment?: Commitment;
    signers?: ReadonlyArray<{ publicKey: import("@solana/web3.js").PublicKey }>;
  },
): Promise<SdkSimulationResult> {
  const config: {
    replaceRecentBlockhash: boolean;
    sigVerify: boolean;
    commitment?: Commitment;
  } = {
    replaceRecentBlockhash: false,
    sigVerify: false,
  };
  if (opts?.commitment !== undefined) {
    config.commitment = opts.commitment;
  }
  const sim =
    tx instanceof VersionedTransaction
      ? await connection.simulateTransaction(tx, config)
      : await connection.simulateTransaction(tx, config as never);
  const raw = sim.value;
  const logs = raw.logs ?? null;
  const err = raw.err;
  let graveYieldError = err ? decodeGraveYieldError(err) : undefined;
  if (!graveYieldError && err && logs) {
    for (const line of logs) {
      const candidate = decodeGraveYieldError(line);
      if (candidate) {
        graveYieldError = candidate;
        break;
      }
    }
  }
  return {
    raw,
    graveYieldError,
    ok: err === null || err === undefined,
    logs,
    unitsConsumed: (raw.unitsConsumed ?? undefined) as number | undefined,
  };
}

/**
 * Run a simulation against a connection and decode any GraveYield custom
 * error. Convenience for "would this tx revert with one of these codes?"
 * checks. Returns `null` if the simulation would succeed.
 */
export async function simulateAndDecode(
  connection: Connection,
  tx: Transaction | VersionedTransaction,
  opts?: {
    commitment?: Commitment;
    signers?: ReadonlyArray<{ publicKey: import("@solana/web3.js").PublicKey }>;
  },
): Promise<DecodedGraveYieldError | null> {
  const result = await simulateTransaction(connection, tx, opts);
  return result.graveYieldError ?? null;
}
