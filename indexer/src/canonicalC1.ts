// SPDX-License-Identifier: Apache-2.0
//
// Q-05 / D-09 canonical grave-indexer C1 evidence consumer.
//
// `grave-indexer` is the sole canonical discovery and C1 evidence
// pipeline (GY-M1-SPEC-001 §3, §7.3; GY-M1-ODR-001 §8). Downstream
// protocol submission (`submitCandidate`, `GraveScannerV2`) consumes
// signed `EvidenceBundle` v1 JSON artifacts emitted by `grave-indexer`
// instead of holding `ACTIVITY_ORACLE_KEY` or independently signing C1
// attestations.
//
// Every field is verified fail-closed before any transaction is built:
//   1. Schema & byte-length validation matching `grave-indexer/src/evidence.ts`
//   2. Message echo binding (112-byte `msgHex` == recomputed canonical message)
//   3. Detached Ed25519 signature verification against `oraclePublicKey`
//   4. Destination binding (cluster, scannerProgramId, protocolConfigPda)
//   5. Pool & AMM binding (ammProgramId, poolAddress)
//   6. Expected oracle public key binding (when configured)
//   7. Live SlotHashes sysvar verification (issuedSlot + 32-byte slotHash)

import { readFile } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { Connection, PublicKey } from "@solana/web3.js";
import nacl from "tweetnacl";
import {
  ATTESTATION_MSG_LEN,
  buildAttestationMessage,
  fetchSlotHash,
  scannerProtocolConfigPda,
} from "@graveyield/sdk";

/** Supported schema version for canonical `grave-indexer` C1 evidence bundles. */
export const CANONICAL_C1_SCHEMA_VERSION = 1;

/** Source cluster values where genuine historical swaps are derived. */
export type CanonicalC1DerivationCluster = "devnet" | "mainnet-beta";

/** Destination cluster values emitted by `grave-indexer/src/evidence.ts`. */
export type CanonicalC1Cluster = "devnet" | "mainnet-beta" | "local-mainnet-fork";

/** Pool identity as serialized by `grave-indexer`. */
export interface CanonicalC1PoolIdentity {
  ammProgramId: string;
  poolAddress: string;
  baseMint: string;
  quoteMint: string;
  lpMint: string;
  coinVault: string;
  pcVault: string;
}

/**
 * Serialized canonical C1 `EvidenceBundle` (mirrors `grave-indexer/src/evidence.ts`).
 * Contains public verification material only — never secret keys.
 */
export interface CanonicalC1EvidenceBundle {
  schemaVersion: number;
  destination: {
    cluster: CanonicalC1Cluster;
    scannerProgramId: string;
    protocolConfigPda: string;
  };
  poolIdentity: CanonicalC1PoolIdentity;
  activity: {
    lastSwapUnixTs: number;
    lastSwapSlot: number;
    lastSwapSignature: string;
    derivationCluster: CanonicalC1DerivationCluster;
  };
  issuance: {
    issuedSlot: number;
    slotHashHex: string;
    issuedAtUnixMs: number;
  };
  attestation: {
    msgHex: string;
    signatureHex: string;
    oraclePublicKey: string;
  };
  discoveryFingerprint: string | null;
  createdAtUnixMs: number;
}

/** Parsed and cryptographically verified canonical C1 evidence bundle. */
export interface VerifiedCanonicalC1Bundle {
  bundle: CanonicalC1EvidenceBundle;
  ammProgramId: PublicKey;
  poolAddress: PublicKey;
  scannerProgramId: PublicKey;
  protocolConfigPda: PublicKey;
  oraclePublicKey: PublicKey;
  slotHash: Uint8Array;
  msg: Uint8Array;
  signature: Uint8Array;
}

/** Machine-checkable rejection reasons for canonical C1 evidence validation. */
export type CanonicalC1RejectionCode =
  | "malformed-bundle"
  | "binding-mismatch"
  | "invalid-signature"
  | "destination-mismatch"
  | "pool-mismatch"
  | "oracle-mismatch"
  | "invalid-timestamp"
  | "slot-hash-stale"
  | "slot-hash-mismatch";

/** Fail-closed error thrown when a canonical C1 bundle fails validation. */
export class CanonicalC1EvidenceError extends Error {
  readonly code: CanonicalC1RejectionCode;

  constructor(code: CanonicalC1RejectionCode, message: string) {
    super(`canonical-c1-${code}: ${message}`);
    this.name = "CanonicalC1EvidenceError";
    this.code = code;
  }
}

/** Provider interface supplying canonical `grave-indexer` C1 evidence bundles. */
export interface CanonicalC1EvidenceProvider {
  /**
   * Fetch the raw canonical C1 `EvidenceBundle` (parsed JSON object or JSON
   * string) for `poolAddress`, or `null` when no canonical evidence exists.
   */
  getBundleForPool(poolAddress: PublicKey): Promise<unknown | null>;
}

function mustBeLowercaseHex(name: string, value: unknown, byteLen: number): Uint8Array {
  if (typeof value !== "string") {
    throw new CanonicalC1EvidenceError("malformed-bundle", `${name} must be a hex string`);
  }
  if (!/^[0-9a-f]+$/.test(value) || value.length !== byteLen * 2) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      `${name} must be ${byteLen * 2} lowercase hex chars (${byteLen} bytes)`,
    );
  }
  return Uint8Array.from(Buffer.from(value, "hex"));
}

function mustBeBase58Pubkey(name: string, value: unknown): PublicKey {
  if (typeof value !== "string" || value.length === 0) {
    throw new CanonicalC1EvidenceError("malformed-bundle", `${name} must be a base58 pubkey`);
  }
  try {
    return new PublicKey(value);
  } catch {
    throw new CanonicalC1EvidenceError("malformed-bundle", `${name} is not a valid base58 pubkey`);
  }
}

function mustBeDestinationCluster(name: string, value: unknown): CanonicalC1Cluster {
  if (value !== "devnet" && value !== "mainnet-beta" && value !== "local-mainnet-fork") {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      `${name} must be "devnet", "mainnet-beta", or "local-mainnet-fork"`,
    );
  }
  return value;
}

function mustBeDerivationCluster(name: string, value: unknown): CanonicalC1DerivationCluster {
  if (value !== "devnet" && value !== "mainnet-beta") {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      `${name} must be "devnet" or "mainnet-beta"`,
    );
  }
  return value;
}

function bytesEqual(a: Uint8Array, b: Uint8Array): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

/**
 * Parse and cryptographically verify a canonical `grave-indexer` C1
 * `EvidenceBundle` (schema v1). Fails closed on any structural, binding,
 * or Ed25519 signature defect.
 */
export function parseCanonicalC1Bundle(raw: unknown): VerifiedCanonicalC1Bundle {
  let obj: unknown = raw;
  if (typeof raw === "string") {
    try {
      obj = JSON.parse(raw);
    } catch {
      throw new CanonicalC1EvidenceError("malformed-bundle", "bundle is not valid JSON");
    }
  }
  if (obj === null || typeof obj !== "object" || Array.isArray(obj)) {
    throw new CanonicalC1EvidenceError("malformed-bundle", "bundle must be a JSON object");
  }

  const b = obj as Partial<CanonicalC1EvidenceBundle>;
  if (b.schemaVersion !== CANONICAL_C1_SCHEMA_VERSION) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      `unsupported schemaVersion: ${String(b.schemaVersion)} (expected ${CANONICAL_C1_SCHEMA_VERSION})`,
    );
  }

  if (!b.destination || typeof b.destination !== "object") {
    throw new CanonicalC1EvidenceError("malformed-bundle", "destination missing");
  }
  mustBeDestinationCluster("destination.cluster", b.destination.cluster);
  const scannerProgramId = mustBeBase58Pubkey(
    "destination.scannerProgramId",
    b.destination.scannerProgramId,
  );
  const protocolConfigPda = mustBeBase58Pubkey(
    "destination.protocolConfigPda",
    b.destination.protocolConfigPda,
  );

  if (!b.poolIdentity || typeof b.poolIdentity !== "object") {
    throw new CanonicalC1EvidenceError("malformed-bundle", "poolIdentity missing");
  }
  const ammProgramId = mustBeBase58Pubkey("poolIdentity.ammProgramId", b.poolIdentity.ammProgramId);
  const poolAddress = mustBeBase58Pubkey("poolIdentity.poolAddress", b.poolIdentity.poolAddress);
  for (const key of ["baseMint", "quoteMint", "lpMint", "coinVault", "pcVault"] as const) {
    mustBeBase58Pubkey(`poolIdentity.${key}`, b.poolIdentity[key]);
  }

  if (!b.activity || typeof b.activity !== "object") {
    throw new CanonicalC1EvidenceError("malformed-bundle", "activity missing");
  }
  if (!Number.isSafeInteger(b.activity.lastSwapUnixTs) || b.activity.lastSwapUnixTs <= 0) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "activity.lastSwapUnixTs must be a positive integer",
    );
  }
  if (!Number.isSafeInteger(b.activity.lastSwapSlot) || b.activity.lastSwapSlot < 0) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "activity.lastSwapSlot must be a non-negative integer",
    );
  }
  if (
    typeof b.activity.lastSwapSignature !== "string" ||
    b.activity.lastSwapSignature.trim().length === 0
  ) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "activity.lastSwapSignature must be a non-empty string",
    );
  }
  mustBeDerivationCluster("activity.derivationCluster", b.activity.derivationCluster);

  if (!b.issuance || typeof b.issuance !== "object") {
    throw new CanonicalC1EvidenceError("malformed-bundle", "issuance missing");
  }
  if (!Number.isSafeInteger(b.issuance.issuedSlot) || b.issuance.issuedSlot <= 0) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "issuance.issuedSlot must be a positive integer",
    );
  }
  const slotHash = mustBeLowercaseHex("issuance.slotHashHex", b.issuance.slotHashHex, 32);
  if (!Number.isSafeInteger(b.issuance.issuedAtUnixMs)) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "issuance.issuedAtUnixMs must be an integer",
    );
  }

  if (!b.attestation || typeof b.attestation !== "object") {
    throw new CanonicalC1EvidenceError("malformed-bundle", "attestation missing");
  }
  const msg = mustBeLowercaseHex("attestation.msgHex", b.attestation.msgHex, ATTESTATION_MSG_LEN);
  const signature = mustBeLowercaseHex("attestation.signatureHex", b.attestation.signatureHex, 64);
  const oraclePublicKey = mustBeBase58Pubkey(
    "attestation.oraclePublicKey",
    b.attestation.oraclePublicKey,
  );
  if (oraclePublicKey.equals(PublicKey.default)) {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "attestation.oraclePublicKey must not be the default all-zero pubkey",
    );
  }

  if (b.discoveryFingerprint !== null && typeof b.discoveryFingerprint !== "string") {
    throw new CanonicalC1EvidenceError(
      "malformed-bundle",
      "discoveryFingerprint must be a string or null",
    );
  }
  if (!Number.isSafeInteger(b.createdAtUnixMs)) {
    throw new CanonicalC1EvidenceError("malformed-bundle", "createdAtUnixMs must be an integer");
  }

  // Binding echo rule (on-chain AttestationBindingMismatch 6027 analogue):
  // embedded msgHex must byte-match the canonical 112-byte message built
  // from the bundle's own fields.
  const recomputed = buildAttestationMessage({
    ammProgramId,
    poolAddress,
    lastSwapUnixTs: b.activity.lastSwapUnixTs,
    issuedSlot: b.issuance.issuedSlot,
    slotHash,
  });
  if (!bytesEqual(recomputed, msg)) {
    throw new CanonicalC1EvidenceError(
      "binding-mismatch",
      "attestation.msgHex disagrees with bundle fields (on-chain analogue: 6027)",
    );
  }

  // Cryptographic Ed25519 signature check against the bundle's oracle pubkey.
  const sigValid = nacl.sign.detached.verify(msg, signature, oraclePublicKey.toBytes());
  if (!sigValid) {
    throw new CanonicalC1EvidenceError(
      "invalid-signature",
      "Ed25519 signature failed verification against attestation.oraclePublicKey",
    );
  }

  return {
    bundle: b as CanonicalC1EvidenceBundle,
    ammProgramId,
    poolAddress,
    scannerProgramId,
    protocolConfigPda,
    oraclePublicKey,
    slotHash,
    msg,
    signature,
  };
}

/** Context against which a canonical C1 bundle is verified before submission. */
export interface VerifyCanonicalC1Options {
  connection: Connection;
  expectedCluster: CanonicalC1Cluster;
  expectedScannerProgramId: PublicKey;
  expectedAmmProgramId: PublicKey;
  expectedPoolAddress: PublicKey;
  /**
   * Optional expected activity oracle public key (e.g., from config or
   * on-chain ProtocolConfig.activity_oracle). When provided and non-default,
   * the bundle's `attestation.oraclePublicKey` must match exactly.
   */
  expectedOraclePublicKey?: PublicKey | null;
  /**
   * When true (default), verify `issuance.issuedSlot` and `issuance.slotHashHex`
   * against the live destination cluster's SlotHashes sysvar before building
   * any transaction.
   */
  verifySlotHashes?: boolean;
  /** Override current unix seconds for deterministic 6028 future-timestamp checks. */
  nowUnixSeconds?: number;
}

/**
 * Fully verify a canonical `grave-indexer` C1 evidence bundle against target
 * submission parameters and the destination cluster's SlotHashes sysvar.
 */
export async function verifyCanonicalC1Bundle(
  raw: unknown,
  opts: VerifyCanonicalC1Options,
): Promise<VerifiedCanonicalC1Bundle> {
  const verified = parseCanonicalC1Bundle(raw);

  if (verified.bundle.destination.cluster !== opts.expectedCluster) {
    throw new CanonicalC1EvidenceError(
      "destination-mismatch",
      `bundle destination.cluster=${verified.bundle.destination.cluster} does not match expected ${opts.expectedCluster}`,
    );
  }
  if (!verified.scannerProgramId.equals(opts.expectedScannerProgramId)) {
    throw new CanonicalC1EvidenceError(
      "destination-mismatch",
      `bundle scannerProgramId=${verified.scannerProgramId.toBase58()} does not match expected ${opts.expectedScannerProgramId.toBase58()}`,
    );
  }
  const expectedConfigPda = scannerProtocolConfigPda(opts.expectedScannerProgramId);
  if (!verified.protocolConfigPda.equals(expectedConfigPda)) {
    throw new CanonicalC1EvidenceError(
      "destination-mismatch",
      `bundle protocolConfigPda=${verified.protocolConfigPda.toBase58()} does not match expected ${expectedConfigPda.toBase58()}`,
    );
  }

  if (!verified.ammProgramId.equals(opts.expectedAmmProgramId)) {
    throw new CanonicalC1EvidenceError(
      "pool-mismatch",
      `bundle ammProgramId=${verified.ammProgramId.toBase58()} does not match expected ${opts.expectedAmmProgramId.toBase58()}`,
    );
  }
  if (!verified.poolAddress.equals(opts.expectedPoolAddress)) {
    throw new CanonicalC1EvidenceError(
      "pool-mismatch",
      `bundle poolAddress=${verified.poolAddress.toBase58()} does not match expected ${opts.expectedPoolAddress.toBase58()}`,
    );
  }

  if (opts.expectedOraclePublicKey) {
    if (opts.expectedOraclePublicKey.equals(PublicKey.default)) {
      throw new CanonicalC1EvidenceError(
        "oracle-mismatch",
        "expectedOraclePublicKey must not be the default all-zero pubkey",
      );
    }
    if (!verified.oraclePublicKey.equals(opts.expectedOraclePublicKey)) {
      throw new CanonicalC1EvidenceError(
        "oracle-mismatch",
        `bundle oraclePublicKey=${verified.oraclePublicKey.toBase58()} does not match expected ${opts.expectedOraclePublicKey.toBase58()}`,
      );
    }
  }

  const nowUnixSeconds = opts.nowUnixSeconds ?? Math.floor(Date.now() / 1000);
  if (verified.bundle.activity.lastSwapUnixTs > nowUnixSeconds) {
    throw new CanonicalC1EvidenceError(
      "invalid-timestamp",
      `activity.lastSwapUnixTs (${verified.bundle.activity.lastSwapUnixTs}) is in the future relative to now (${nowUnixSeconds}) (on-chain analogue: 6028)`,
    );
  }

  if (opts.verifySlotHashes ?? true) {
    const chainHash = await fetchSlotHash(opts.connection, verified.bundle.issuance.issuedSlot);
    if (!chainHash) {
      throw new CanonicalC1EvidenceError(
        "slot-hash-stale",
        `issued_slot ${verified.bundle.issuance.issuedSlot} is not present in destination SlotHashes (on-chain analogue: 6029)`,
      );
    }
    if (!bytesEqual(chainHash, verified.slotHash)) {
      throw new CanonicalC1EvidenceError(
        "slot-hash-mismatch",
        `issued_slot ${verified.bundle.issuance.issuedSlot} hash disagrees with destination SlotHashes (on-chain analogue: 6030)`,
      );
    }
  }

  return verified;
}

/**
 * Filesystem provider reading canonical `grave-indexer` C1 evidence bundles
 * from an evidence directory (e.g. `<dataDir>/evidence/`).
 *
 * Looks up `evidence-<poolAddress>.json` first (the exact filename emitted by
 * `grave-indexer collect`), then falls back to `<poolAddress>.json`.
 */
export class FileSystemCanonicalC1Provider implements CanonicalC1EvidenceProvider {
  private readonly baseDir: string;

  constructor(evidenceDir: string) {
    this.baseDir = resolve(evidenceDir);
  }

  async getBundleForPool(poolAddress: PublicKey): Promise<unknown | null> {
    const poolStr = poolAddress.toBase58();
    const candidates = [`evidence-${poolStr}.json`, `${poolStr}.json`];
    for (const filename of candidates) {
      const fullPath = resolve(this.baseDir, filename);
      if (!fullPath.startsWith(this.baseDir + sep)) {
        throw new CanonicalC1EvidenceError("malformed-bundle", "resolved path escapes evidenceDir");
      }
      try {
        const text = await readFile(fullPath, "utf8");
        return text;
      } catch (err) {
        const code = (err as { code?: string }).code;
        if (code === "ENOENT") continue;
        throw err;
      }
    }
    return null;
  }
}

/** In-memory provider for tests and programmatic composition. */
export class InMemoryCanonicalC1Provider implements CanonicalC1EvidenceProvider {
  private readonly bundles = new Map<string, unknown>();

  constructor(initial?: ReadonlyMap<string, unknown> | Record<string, unknown>) {
    if (initial instanceof Map) {
      for (const [k, v] of initial.entries()) {
        this.bundles.set(k, v);
      }
    } else if (initial) {
      for (const [k, v] of Object.entries(initial)) {
        this.bundles.set(k, v);
      }
    }
  }

  set(poolAddress: PublicKey | string, bundle: unknown): void {
    const key = typeof poolAddress === "string" ? poolAddress : poolAddress.toBase58();
    this.bundles.set(key, bundle);
  }

  async getBundleForPool(poolAddress: PublicKey): Promise<unknown | null> {
    return this.bundles.get(poolAddress.toBase58()) ?? null;
  }
}
