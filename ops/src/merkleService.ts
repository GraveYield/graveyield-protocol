// SPDX-License-Identifier: Apache-2.0
//
// Merkle snapshot service — the Phase 11 "Merkle service running" row.
//
// Wraps the SDK's `snapshotLpHolders` + `SnapshotMerkleTree` into a
// scheduled service that produces DETERMINISTIC, SELF-VERIFYING snapshot
// artifacts:
//
//   artifact = {
//     schema, pool, lpMint, snapshotSlot, totalSupply, holderCount,
//     rootHex, holders[], exclusions[], uncxMarkerPresent, builtAtTs,
//     integrity   // sha256 over the canonical serialization of everything above
//   }
//
// Determinism contract (mirrors the Rust snapshotter + on-chain verifier):
//   * holders are sorted by ascending owner pubkey BYTES;
//   * rebuilding the tree from the artifact's holder list must reproduce
//     `rootHex` (verified on every build AND on every load);
//   * the integrity hash pins the whole artifact — a tampered file is
//     rejected at load, fail-closed.
//
// The service is dry-run by default: `runOnce()` for a pool builds the
// artifact and returns it; persisting requires an explicit ArtifactStore.

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve, sep } from "node:path";

import { PublicKey } from "@solana/web3.js";
import {
  snapshotLpHolders,
  SnapshotMerkleTree,
  verifyMerkleProof,
  type SnapshotResult,
} from "@graveyield/sdk";

import type { AlertManager } from "./alerts.js";
import type { HealthRegistry } from "./health.js";

/** Artifact schema version (bump on any breaking field change). */
export const MERKLE_ARTIFACT_SCHEMA = 1;

/** One artifact holder row (base58 owner + decimal balance). */
export interface ArtifactHolder {
  owner: string;
  /** Balance in raw LP token units (decimal string — u64-safe). */
  lpBalance: string;
}

/** The persisted snapshot artifact. */
export interface MerkleArtifact {
  schema: number;
  pool: string;
  lpMint: string;
  snapshotSlot: number;
  /** Total LP supply at snapshot (decimal string). */
  totalSupply: string;
  holderCount: number;
  /** Merkle root, hex. */
  rootHex: string;
  holders: ArtifactHolder[];
  exclusions: Array<{ owner: string; lpBalance: string; reason: "zero" | "sink" }>;
  /** LOCKER-002 off-chain flag: UNCX marker PDA present at snapshot time. */
  uncxMarkerPresent: boolean;
  builtAtTs: number;
  /** sha256 over the canonical serialization of every field above. */
  integrity: string;
}

/** Where artifacts are persisted. `DirectoryArtifactStore` is the stock impl. */
export interface ArtifactStore {
  save(artifact: MerkleArtifact): Promise<void>;
  load(pool: string, snapshotSlot: number): Promise<MerkleArtifact | null>;
}

/** Filesystem store: `<root>/<pool>-<slot>.json`. */
export class DirectoryArtifactStore implements ArtifactStore {
  private readonly resolvedRoot: string;

  constructor(private readonly rootDir: string) {
    mkdirSync(rootDir, { recursive: true });
    this.resolvedRoot = resolve(rootDir);
  }

  async save(artifact: MerkleArtifact): Promise<void> {
    writeFileSync(
      this.pathFor(artifact.pool, artifact.snapshotSlot),
      `${JSON.stringify(artifact, null, 2)}\n`,
    );
  }

  async load(pool: string, snapshotSlot: number): Promise<MerkleArtifact | null> {
    const path = this.pathFor(pool, snapshotSlot);
    try {
      return JSON.parse(readFileSync(path, "utf8")) as MerkleArtifact;
    } catch {
      return null;
    }
  }

  private pathFor(pool: string, snapshotSlot: number): string {
    if (
      typeof pool !== "string" ||
      pool.length === 0 ||
      !/^[1-9A-HJ-NP-Za-km-z]+$/.test(pool)
    ) {
      throw new Error("DirectoryArtifactStore: invalid pool identifier");
    }
    if (!Number.isSafeInteger(snapshotSlot) || snapshotSlot < 0) {
      throw new Error("DirectoryArtifactStore: invalid snapshotSlot");
    }
    const candidate = resolve(this.resolvedRoot, `${pool}-${snapshotSlot}.json`);
    if (!candidate.startsWith(this.resolvedRoot + sep)) {
      throw new Error("DirectoryArtifactStore: resolved artifact path escapes rootDir");
    }
    return candidate;
  }
}

/** Service options. */
export interface MerkleServiceOptions {
  health: HealthRegistry;
  alerts: AlertManager;
  /** Optional persistence; absent = build-only (dry-run). */
  store?: ArtifactStore;
  /** Rebuild + compare cycle budget guard (ms) — informational only. */
  pollIntervalMs?: number;
  /**
   * M1 §7.4 / Stage 10 fail-closed guard: when true, `buildForPool` refuses
   * to substitute an SDK-built Merkle root for a Rust `grave-snapshotter`
   * sealed artifact. Consumers must use `verifyAndRegisterRustArtifact`.
   */
  m1RustSnapshotOnly?: boolean;
}

/**
 * The Merkle snapshot service. The Connection-taking live path is
 * `buildForPool`; the deterministic artifact machinery (`buildArtifact`,
 * `verifyArtifact`, canonical hashing) is fully offline-testable.
 */
export class MerkleService {
  private timer: NodeJS.Timeout | null = null;

  constructor(private readonly opts: MerkleServiceOptions) {
    const poll = opts.pollIntervalMs ?? 300_000;
    this.opts.health.register("merkle", 3 * poll);
  }

  /**
   * Build (and optionally persist) the artifact for one pool at the live
   * chain state. Uses the SDK's snapshot machinery — the byte-locked
   * TS port of the Rust snapshotter.
   */
  async buildForPool(
    connection: Parameters<typeof snapshotLpHolders>[0],
    pool: PublicKey,
    sinkExclusions?: ReadonlyArray<PublicKey>,
  ): Promise<MerkleArtifact> {
    if (this.opts.m1RustSnapshotOnly) {
      this.opts.health.counter("merkle.sdk-substitution-blocked");
      throw new RustSnapshotArtifactError(
        "sdk-substitution-refused",
        `M1 §7.4 refuses SDK snapshot substitution for pool ${pool.toBase58()} — ` +
          "produce a sealed SnapshotArtifact v2 with Rust `grave-snapshotter` and verify via verifyAndRegisterRustArtifact()",
      );
    }
    const snapshotOpts: Parameters<typeof snapshotLpHolders>[2] = {};
    if (sinkExclusions !== undefined) snapshotOpts.sinkExclusions = sinkExclusions;
    const result = await snapshotLpHolders(connection, pool, snapshotOpts);
    const artifact = buildArtifact(pool, result);
    verifyArtifactInternally(artifact);
    this.opts.health.counter("merkle.snapshots-built");
    if (result.uncxMarkerPresent) {
      this.opts.alerts.raise(
        "uncx-marker-present",
        "warn",
        "UNCX marker PDA present at snapshot time — LOCKER-002 cross-check required before claims",
        { pool: pool.toBase58() },
      );
    }
    if (this.opts.store) {
      await this.opts.store.save(artifact);
      this.opts.health.counter("merkle.artifacts-persisted");
    }
    this.opts.health.heartbeat(
      "merkle",
      "ok",
      `pool=${pool.toBase58()} slot=${artifact.snapshotSlot} holders=${artifact.holderCount} root=${artifact.rootHex.slice(0, 16)}…`,
    );
    return artifact;
  }

  /** Load a stored artifact and fail closed on any tampering. */
  async loadVerified(pool: string, snapshotSlot: number): Promise<MerkleArtifact | null> {
    if (!this.opts.store) return null;
    const artifact = await this.opts.store.load(pool, snapshotSlot);
    if (!artifact) return null;
    verifyArtifactInternally(artifact);
    return artifact;
  }

  /**
   * M1 Stage 10 / §7.4 consumer path: load and cryptographically verify an
   * immutable Rust `grave-snapshotter` sealed `SnapshotArtifact` v2 JSON file
   * (SHA-256 digest, reconciliation conservation, canonical ordering, Merkle
   * root + per-entry leaf/proof re-derivation, and governed provenance).
   */
  verifyAndRegisterRustArtifact(
    filePath: string,
    opts?: VerifyRustSnapshotArtifactOptions,
  ): VerifiedRustSnapshotArtifact {
    const verified = loadRustSnapshotArtifactFile(filePath, opts);
    this.opts.health.counter("merkle.rust-artifacts-verified");
    if (verified.artifact.locked.total_locked > 0) {
      this.opts.alerts.raise(
        "rust-snapshot-locked-lp-attributed",
        "warn",
        "Rust SnapshotArtifact includes locked-LP custody attributions — verify LOCKER-002 evidence",
        {
          pool: verified.artifact.pool_address,
          totalLocked: verified.artifact.locked.total_locked,
          lockRecordsSeen: verified.artifact.locked.lock_records_seen,
        },
      );
    }
    this.opts.health.heartbeat(
      "merkle",
      "ok",
      `rust-artifact pool=${verified.artifact.pool_address} slot=${verified.artifact.snapshot_slot} ` +
        `leaves=${verified.artifact.leaf_count} root=${verified.artifact.merkle_root.slice(0, 16)}… ` +
        `sha256=${verified.sha256Hex.slice(0, 16)}…`,
    );
    return verified;
  }

  /** Run every `intervalMs` for `pools` (pass pool list from the scenario/CLI). */
  start(
    pools: ReadonlyArray<PublicKey>,
    connection: Parameters<typeof snapshotLpHolders>[0],
    intervalMs: number,
  ): () => void {
    if (this.timer) return () => this.stop();
    const tick = (): void => {
      for (const pool of pools) {
        this.buildForPool(connection, pool).catch((error: unknown) => {
          this.opts.health.counter("merkle.failures");
          this.opts.health.heartbeat(
            "merkle",
            "degraded",
            `snapshot failed for ${pool.toBase58()}: ${error instanceof Error ? error.message : String(error)}`,
          );
          this.opts.alerts.raise("merkle-snapshot-failed", "warn", "Merkle snapshot build failed", {
            pool: pool.toBase58(),
            error: error instanceof Error ? error.message : String(error),
          });
        });
      }
    };
    this.timer = setInterval(tick, intervalMs);
    return () => this.stop();
  }

  stop(): void {
    if (this.timer) {
      clearInterval(this.timer);
      this.timer = null;
    }
  }
}

/**
 * Build the deterministic artifact from a SnapshotResult.
 *
 * The holders are taken from the snapshot's canonical entry order
 * (ascending owner bytes — enforced by SnapshotMerkleTree), which is
 * exactly what makes rebuild-verification meaningful.
 */
export function buildArtifact(pool: PublicKey, result: SnapshotResult): MerkleArtifact {
  const holders: ArtifactHolder[] = result.snapshot.holders.map((holder) => ({
    owner: holder.holder.toBase58(),
    lpBalance: holder.balance.toString(10),
  }));
  const artifact: Omit<MerkleArtifact, "integrity"> = {
    schema: MERKLE_ARTIFACT_SCHEMA,
    pool: pool.toBase58(),
    lpMint: result.snapshot.lpMint.toBase58(),
    snapshotSlot: result.snapshotSlot,
    totalSupply: result.snapshot.totalSupply.toString(10),
    holderCount: holders.length,
    rootHex: Buffer.from(result.tree.root()).toString("hex"),
    holders,
    exclusions: result.exclusions.map((exclusion) => ({
      owner: exclusion.holder.toBase58(),
      lpBalance: exclusion.balance.toString(10),
      reason: exclusion.reason,
    })),
    uncxMarkerPresent: result.uncxMarkerPresent,
    builtAtTs: Math.floor(Date.now() / 1000),
  };
  return { ...artifact, integrity: artifactIntegrity(artifact) };
}

/**
 * Canonical integrity hash: sha256 over a fixed-order serialization.
 * (Manual canonical form rather than JSON.stringify key-order luck.)
 */
export function artifactIntegrity(artifact: Omit<MerkleArtifact, "integrity">): string {
  const canonical = [
    `schema=${artifact.schema}`,
    `pool=${artifact.pool}`,
    `lpMint=${artifact.lpMint}`,
    `slot=${artifact.snapshotSlot}`,
    `totalSupply=${artifact.totalSupply}`,
    `holderCount=${artifact.holderCount}`,
    `root=${artifact.rootHex}`,
    `holders=${artifact.holders.map((h) => `${h.owner}:${h.lpBalance}`).join(",")}`,
    `exclusions=${artifact.exclusions.map((e) => `${e.owner}:${e.lpBalance}:${e.reason}`).join(",")}`,
    `uncx=${artifact.uncxMarkerPresent}`,
    `builtAt=${artifact.builtAtTs}`,
  ].join("\n");
  return createHash("sha256").update(canonical, "utf8").digest("hex");
}

/**
 * Verify a stored artifact fail-closed:
 *   1. the integrity hash matches the canonical re-computation;
 *   2. rebuilding the tree from the holder rows reproduces the root;
 *   3. a sampled holder's proof verifies against the root (when ≥1 holder).
 * Throws on any mismatch — a tampered artifact must never reach a claim flow.
 */
export function verifyArtifactInternally(artifact: MerkleArtifact): void {
  const { integrity, ...rest } = artifact;
  if (artifactIntegrity(rest) !== integrity) {
    throw new Error(
      `merkle artifact integrity mismatch for pool ${artifact.pool} slot ${artifact.snapshotSlot}`,
    );
  }
  const entries = artifact.holders.map((holder) => ({
    owner: new PublicKey(holder.owner),
    lpBalance: BigInt(holder.lpBalance),
  }));
  const rebuilt = SnapshotMerkleTree.fromEntries(entries);
  const rebuiltRootHex = Buffer.from(rebuilt.root()).toString("hex");
  if (rebuiltRootHex !== artifact.rootHex) {
    throw new Error(
      `merkle artifact root mismatch for pool ${artifact.pool}: stored ${artifact.rootHex} rebuilt ${rebuiltRootHex}`,
    );
  }
  const leaf = rebuilt.leaf(0);
  const proof = rebuilt.proof(0);
  if (leaf && proof && !verifyMerkleProof(rebuilt.root(), leaf, proof)) {
    throw new Error(`merkle artifact proof verification failed for pool ${artifact.pool}`);
  }
}

// ============================================================================
// M1 Stage 10 / §7.4 — Rust `grave-snapshotter` SnapshotArtifact v2 Verifier
// ============================================================================

/** Sealed artifact format version emitted by Rust `grave-snapshotter` (`artifact.rs`). */
export const RUST_SNAPSHOT_ARTIFACT_FORMAT_VERSION = 2;

export interface RustArtifactEntry {
  owner: string;
  lp_balance: number;
  leaf: string;
  proof: string[];
}

export interface RustArtifactExclusion {
  owner: string;
  lp_balance: number;
  reason: "zero_balance" | "explicit_sink";
}

export interface RustArtifactCustody {
  token_account: string;
  owner: string;
  balance: number;
  method: "exact_balance_match" | "explicit_override";
}

export interface RustArtifactAttribution {
  owner: string;
  lp_balance: number;
}

export interface RustArtifactLockedReport {
  lock_records_seen: number;
  total_locked: number;
  attributions: RustArtifactAttribution[];
  custody: RustArtifactCustody | null;
}

export interface RustArtifactReconciliation {
  enumerated_total: number;
  entries_total: number;
  sink_exclusions_total: number;
}

export interface RustSinkLedgerProvenance {
  schema_version: number;
  ledger_id: string;
  input_sha256: string;
  entry_count: number;
  sink_exclusions_total: number;
}

export interface RustLockEvidenceProvenance {
  source: string;
  program_id: string;
  commitment: string;
  anchor_slot: number;
  records_seen: number;
  total_locked: number;
}

export interface RustArtifactProvenance {
  sink_ledger: RustSinkLedgerProvenance | null;
  lock_evidence: RustLockEvidenceProvenance;
}

export interface RustSnapshotArtifact {
  format_version: number;
  pool_address: string;
  amm_program_id: string;
  lp_mint: string;
  snapshot_slot: number;
  lp_total_supply_at_snapshot: number;
  merkle_root: string;
  leaf_count: number;
  tree_depth: number;
  entries: RustArtifactEntry[];
  reconciliation: RustArtifactReconciliation;
  exclusions: RustArtifactExclusion[];
  locked: RustArtifactLockedReport;
  provenance: RustArtifactProvenance | null;
}

export type RustSnapshotRejectionCode =
  | "sha256-mismatch"
  | "malformed-artifact"
  | "unsupported-version"
  | "pool-mismatch"
  | "ordering-violation"
  | "reconciliation-mismatch"
  | "merkle-mismatch"
  | "provenance-invalid"
  | "sdk-substitution-refused";

export class RustSnapshotArtifactError extends Error {
  readonly code: RustSnapshotRejectionCode;

  constructor(code: RustSnapshotRejectionCode, message: string) {
    super(`rust-snapshot-artifact(${code}): ${message}`);
    this.name = "RustSnapshotArtifactError";
    this.code = code;
  }
}

export interface VerifyRustSnapshotArtifactOptions {
  /** Expected lowercase 64-hex SHA-256 digest of the exact artifact file bytes. */
  expectedSha256?: string;
  /** Expected pool address (fail closed on mismatch). */
  expectedPool?: PublicKey;
  /** Expected LP mint address (fail closed on mismatch). */
  expectedLpMint?: PublicKey;
  /**
   * Claims-grade / M1 enforcement (default `true`): requires governed
   * `provenance` with `lock_evidence.source === "rpc"` and matching anchor slot.
   */
  requireGovernedProvenance?: boolean;
}

export interface VerifiedRustSnapshotArtifact {
  artifact: RustSnapshotArtifact;
  sha256Hex: string;
  merkleRootBytes: Uint8Array;
}

function mustBeLowercaseHexBytes(name: string, value: unknown, byteLen: number): Uint8Array {
  if (typeof value !== "string" || !/^[0-9a-f]+$/.test(value) || value.length !== byteLen * 2) {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      `${name} must be ${byteLen * 2} lowercase hex chars`,
    );
  }
  return Uint8Array.from(Buffer.from(value, "hex"));
}

function mustBePubkey(name: string, value: unknown): PublicKey {
  if (typeof value !== "string" || value.length === 0) {
    throw new RustSnapshotArtifactError("malformed-artifact", `${name} must be a base58 pubkey`);
  }
  try {
    return new PublicKey(value);
  } catch {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      `${name} is not a valid base58 pubkey`,
    );
  }
}

const U64_MAX = (1n << 64n) - 1n;
const UNCX_RAYDIUM_V4_LOCKER_PROGRAM_ID = "GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo";

function parseArtifactJsonExact(rawText: string): unknown {
  return JSON.parse(rawText, (_key, value: unknown, context?: { source?: string }) => {
    if (typeof value === "number" && context?.source !== undefined) {
      if (/^[0-9]+$/.test(context.source)) {
        const bi = BigInt(context.source);
        if (bi <= U64_MAX) {
          return bi > BigInt(Number.MAX_SAFE_INTEGER) ? bi : value;
        }
        throw new RustSnapshotArtifactError(
          "malformed-artifact",
          `integer literal exceeds u64 max: ${context.source}`,
        );
      }
    }
    return value;
  });
}

function mustBeNonNegU64(name: string, value: unknown): bigint {
  if (typeof value === "bigint") {
    if (value < 0n || value > U64_MAX) {
      throw new RustSnapshotArtifactError("malformed-artifact", `${name} must be within u64 range`);
    }
    return value;
  }
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      `${name} must be a non-negative u64 integer`,
    );
  }
  return BigInt(value);
}

function mustBePosU64(name: string, value: unknown): bigint {
  const bi = mustBeNonNegU64(name, value);
  if (bi <= 0n) {
    throw new RustSnapshotArtifactError("malformed-artifact", `${name} must be a positive u64 integer`);
  }
  return bi;
}

function mustBeNonNegSafeInt(name: string, value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      `${name} must be a non-negative safe integer`,
    );
  }
  return value;
}

function mustBePosSafeInt(name: string, value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value <= 0) {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      `${name} must be a positive safe integer`,
    );
  }
  return value;
}

function compareBytesLex(a: Uint8Array, b: Uint8Array): number {
  const len = Math.min(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const diff = a[i]! - b[i]!;
    if (diff !== 0) return diff;
  }
  return a.length - b.length;
}

/**
 * Cryptographically verify a raw Rust `grave-snapshotter` sealed
 * `SnapshotArtifact` v2 JSON payload (fail-closed).
 */
export function verifyRustSnapshotArtifact(
  rawJson: string | Buffer,
  opts: VerifyRustSnapshotArtifactOptions = {},
): VerifiedRustSnapshotArtifact {
  const rawBuf = typeof rawJson === "string" ? Buffer.from(rawJson, "utf8") : rawJson;
  const sha256Hex = createHash("sha256").update(rawBuf).digest("hex");

  if (opts.expectedSha256 !== undefined) {
    const expected = opts.expectedSha256.trim().toLowerCase();
    if (!/^[0-9a-f]{64}$/.test(expected) || expected !== sha256Hex) {
      throw new RustSnapshotArtifactError(
        "sha256-mismatch",
        `artifact SHA-256 mismatch: expected ${opts.expectedSha256}, computed ${sha256Hex}`,
      );
    }
  }

  let parsed: unknown;
  try {
    parsed = parseArtifactJsonExact(rawBuf.toString("utf8"));
  } catch (err) {
    if (err instanceof RustSnapshotArtifactError) throw err;
    throw new RustSnapshotArtifactError("malformed-artifact", "artifact is not valid JSON");
  }
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new RustSnapshotArtifactError("malformed-artifact", "artifact must be a JSON object");
  }

  const a = parsed as Partial<RustSnapshotArtifact>;
  if (a.format_version !== RUST_SNAPSHOT_ARTIFACT_FORMAT_VERSION) {
    throw new RustSnapshotArtifactError(
      "unsupported-version",
      `unsupported format_version ${String(a.format_version)} (expected ${RUST_SNAPSHOT_ARTIFACT_FORMAT_VERSION})`,
    );
  }

  const poolPubkey = mustBePubkey("pool_address", a.pool_address);
  mustBePubkey("amm_program_id", a.amm_program_id);
  const lpMintPubkey = mustBePubkey("lp_mint", a.lp_mint);
  const snapshotSlot = mustBePosU64("snapshot_slot", a.snapshot_slot);
  const totalSupply = mustBePosU64(
    "lp_total_supply_at_snapshot",
    a.lp_total_supply_at_snapshot,
  );
  const rootBytes = mustBeLowercaseHexBytes("merkle_root", a.merkle_root, 32);
  const leafCount = mustBePosSafeInt("leaf_count", a.leaf_count);
  const declaredTreeDepth = mustBeNonNegSafeInt("tree_depth", a.tree_depth);

  if (opts.expectedPool && !poolPubkey.equals(opts.expectedPool)) {
    throw new RustSnapshotArtifactError(
      "pool-mismatch",
      `artifact pool_address ${poolPubkey.toBase58()} != expected ${opts.expectedPool.toBase58()}`,
    );
  }
  if (opts.expectedLpMint && !lpMintPubkey.equals(opts.expectedLpMint)) {
    throw new RustSnapshotArtifactError(
      "pool-mismatch",
      `artifact lp_mint ${lpMintPubkey.toBase58()} != expected ${opts.expectedLpMint.toBase58()}`,
    );
  }

  if (!Array.isArray(a.entries) || a.entries.length === 0) {
    throw new RustSnapshotArtifactError("malformed-artifact", "entries must be a non-empty array");
  }
  if (a.entries.length !== leafCount) {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      `leaf_count (${leafCount}) != entries.length (${a.entries.length})`,
    );
  }

  // Validate entries: canonical strictly-ascending owner bytes, positive balance
  const treeInputs: Array<{ owner: PublicKey; lpBalance: bigint }> = [];
  const entryOwnerKeys = new Set<string>();
  let sumEntries = 0n;
  let prevOwnerBytes: Uint8Array | null = null;

  for (let i = 0; i < a.entries.length; i++) {
    const entry = a.entries[i];
    if (!entry || typeof entry !== "object") {
      throw new RustSnapshotArtifactError("malformed-artifact", `entries[${i}] must be an object`);
    }
    const owner = mustBePubkey(`entries[${i}].owner`, entry.owner);
    const ownerBytes = owner.toBytes();
    if (prevOwnerBytes !== null && compareBytesLex(prevOwnerBytes, ownerBytes) >= 0) {
      throw new RustSnapshotArtifactError(
        "ordering-violation",
        `entries[${i}].owner (${owner.toBase58()}) violates strict ascending canonical owner order`,
      );
    }
    prevOwnerBytes = ownerBytes;
    entryOwnerKeys.add(owner.toBase58());

    const bal = mustBePosU64(`entries[${i}].lp_balance`, entry.lp_balance);
    mustBeLowercaseHexBytes(`entries[${i}].leaf`, entry.leaf, 32);
    if (!Array.isArray(entry.proof)) {
      throw new RustSnapshotArtifactError(
        "malformed-artifact",
        `entries[${i}].proof must be an array`,
      );
    }
    for (let j = 0; j < entry.proof.length; j++) {
      mustBeLowercaseHexBytes(`entries[${i}].proof[${j}]`, entry.proof[j], 32);
    }

    sumEntries += bal;
    treeInputs.push({ owner, lpBalance: bal });
  }

  // Validate exclusions & reconciliation conservation identity
  if (!a.reconciliation || typeof a.reconciliation !== "object") {
    throw new RustSnapshotArtifactError("malformed-artifact", "reconciliation is required");
  }
  const enumeratedTotal = mustBePosU64(
    "reconciliation.enumerated_total",
    a.reconciliation.enumerated_total,
  );
  const entriesTotal = mustBePosU64(
    "reconciliation.entries_total",
    a.reconciliation.entries_total,
  );
  const sinkExclusionsTotal = mustBeNonNegU64(
    "reconciliation.sink_exclusions_total",
    a.reconciliation.sink_exclusions_total,
  );

  if (!Array.isArray(a.exclusions)) {
    throw new RustSnapshotArtifactError("malformed-artifact", "exclusions must be an array");
  }
  let sumExplicitSinks = 0n;
  let explicitSinkCount = 0;
  let prevExclOwnerBytes: Uint8Array | null = null;
  for (let i = 0; i < a.exclusions.length; i++) {
    const ex = a.exclusions[i];
    if (!ex || typeof ex !== "object") {
      throw new RustSnapshotArtifactError(
        "malformed-artifact",
        `exclusions[${i}] must be an object`,
      );
    }
    const exOwner = mustBePubkey(`exclusions[${i}].owner`, ex.owner);
    const exOwnerBytes = exOwner.toBytes();
    if (prevExclOwnerBytes !== null && compareBytesLex(prevExclOwnerBytes, exOwnerBytes) >= 0) {
      throw new RustSnapshotArtifactError(
        "ordering-violation",
        `exclusions[${i}].owner (${exOwner.toBase58()}) violates strict ascending canonical owner order`,
      );
    }
    prevExclOwnerBytes = exOwnerBytes;

    const bal = mustBeNonNegU64(`exclusions[${i}].lp_balance`, ex.lp_balance);
    if (ex.reason === "zero_balance") {
      if (bal !== 0n) {
        throw new RustSnapshotArtifactError(
          "reconciliation-mismatch",
          `exclusions[${i}] has reason=zero_balance but lp_balance=${bal}`,
        );
      }
    } else if (ex.reason === "explicit_sink") {
      if (bal <= 0n) {
        throw new RustSnapshotArtifactError(
          "reconciliation-mismatch",
          `exclusions[${i}] has reason=explicit_sink but lp_balance=${bal}`,
        );
      }
      sumExplicitSinks += bal;
      explicitSinkCount++;
    } else {
      throw new RustSnapshotArtifactError(
        "malformed-artifact",
        `exclusions[${i}].reason must be "zero_balance" or "explicit_sink"`,
      );
    }
  }

  if (
    sumEntries !== entriesTotal ||
    sumExplicitSinks !== sinkExclusionsTotal ||
    entriesTotal + sinkExclusionsTotal !== enumeratedTotal ||
    enumeratedTotal !== totalSupply
  ) {
    throw new RustSnapshotArtifactError(
      "reconciliation-mismatch",
      `conservation identity failed: entries=${sumEntries} (declared ${entriesTotal}), ` +
        `sinks=${sumExplicitSinks} (declared ${sinkExclusionsTotal}), ` +
        `enumerated=${enumeratedTotal}, supply=${totalSupply}`,
    );
  }

  // Validate locked report structure (parity with snapshotter/src/artifact.rs)
  if (!a.locked || typeof a.locked !== "object") {
    throw new RustSnapshotArtifactError("malformed-artifact", "locked report is required");
  }
  const lockRecordsSeen = mustBeNonNegU64(
    "locked.lock_records_seen",
    a.locked.lock_records_seen,
  );
  const totalLocked = mustBeNonNegU64("locked.total_locked", a.locked.total_locked);
  if (!Array.isArray(a.locked.attributions)) {
    throw new RustSnapshotArtifactError(
      "malformed-artifact",
      "locked.attributions must be an array",
    );
  }
  let sumLockedAttributions = 0n;
  let prevAttrOwnerBytes: Uint8Array | null = null;
  for (let i = 0; i < a.locked.attributions.length; i++) {
    const attr = a.locked.attributions[i];
    if (!attr || typeof attr !== "object") {
      throw new RustSnapshotArtifactError(
        "malformed-artifact",
        `locked.attributions[${i}] must be an object`,
      );
    }
    const attrOwner = mustBePubkey(`locked.attributions[${i}].owner`, attr.owner);
    const attrOwnerBytes = attrOwner.toBytes();
    if (prevAttrOwnerBytes !== null && compareBytesLex(prevAttrOwnerBytes, attrOwnerBytes) >= 0) {
      throw new RustSnapshotArtifactError(
        "ordering-violation",
        `locked.attributions[${i}].owner (${attrOwner.toBase58()}) violates strict ascending canonical owner order`,
      );
    }
    prevAttrOwnerBytes = attrOwnerBytes;

    sumLockedAttributions += mustBePosU64(`locked.attributions[${i}].lp_balance`, attr.lp_balance);
  }
  if (sumLockedAttributions !== totalLocked) {
    throw new RustSnapshotArtifactError(
      "reconciliation-mismatch",
      `locked.attributions sum (${sumLockedAttributions}) != locked.total_locked (${totalLocked})`,
    );
  }

  // Validate locked.custody invariants matching snapshotter/src/artifact.rs
  if (totalLocked > 0n) {
    const custody = a.locked.custody;
    if (!custody || typeof custody !== "object") {
      throw new RustSnapshotArtifactError(
        "reconciliation-mismatch",
        "locked.custody is required when locked.total_locked > 0",
      );
    }
    const custodyTokenAccount = mustBePubkey("locked.custody.token_account", custody.token_account);
    const custodyOwner = mustBePubkey("locked.custody.owner", custody.owner);
    const custodyBalance = mustBePosU64("locked.custody.balance", custody.balance);
    if (custody.method !== "exact_balance_match" && custody.method !== "explicit_override") {
      throw new RustSnapshotArtifactError(
        "malformed-artifact",
        `locked.custody.method must be "exact_balance_match" or "explicit_override"`,
      );
    }
    if (custodyBalance !== totalLocked) {
      throw new RustSnapshotArtifactError(
        "reconciliation-mismatch",
        `locked.custody.balance (${custodyBalance}) != locked.total_locked (${totalLocked})`,
      );
    }
    if (custodyTokenAccount.equals(custodyOwner)) {
      throw new RustSnapshotArtifactError(
        "reconciliation-mismatch",
        "locked.custody.token_account must differ from locked.custody.owner",
      );
    }
    if (entryOwnerKeys.has(custodyOwner.toBase58())) {
      throw new RustSnapshotArtifactError(
        "reconciliation-mismatch",
        "locked.custody.owner must not hold a claimable Merkle leaf",
      );
    }
  } else if (a.locked.custody !== null && a.locked.custody !== undefined) {
    throw new RustSnapshotArtifactError(
      "reconciliation-mismatch",
      "locked.custody must be null when locked.total_locked == 0",
    );
  }

  // Rebuild Merkle tree and verify root, every leaf, and every proof byte-for-byte
  const rebuilt = SnapshotMerkleTree.fromEntries(treeInputs);
  const rebuiltRootHex = Buffer.from(rebuilt.root()).toString("hex");
  if (rebuiltRootHex !== a.merkle_root) {
    throw new RustSnapshotArtifactError(
      "merkle-mismatch",
      `rebuilt root ${rebuiltRootHex} != artifact merkle_root ${a.merkle_root}`,
    );
  }
  const expectedTreeDepth = rebuilt.proof(0)?.length ?? 0;
  if (declaredTreeDepth !== expectedTreeDepth) {
    throw new RustSnapshotArtifactError(
      "merkle-mismatch",
      `declared tree_depth (${declaredTreeDepth}) != rebuilt depth (${expectedTreeDepth})`,
    );
  }

  for (let i = 0; i < a.entries.length; i++) {
    const entry = a.entries[i]!;
    const expectedLeaf = rebuilt.leaf(i);
    const expectedProof = rebuilt.proof(i);
    if (!expectedLeaf || !expectedProof) {
      throw new RustSnapshotArtifactError(
        "merkle-mismatch",
        `missing rebuilt leaf/proof at index ${i}`,
      );
    }
    const expectedLeafHex = Buffer.from(expectedLeaf).toString("hex");
    if (entry.leaf !== expectedLeafHex) {
      throw new RustSnapshotArtifactError(
        "merkle-mismatch",
        `entries[${i}].leaf ${entry.leaf} != rebuilt ${expectedLeafHex}`,
      );
    }
    if (entry.proof.length !== expectedProof.length) {
      throw new RustSnapshotArtifactError(
        "merkle-mismatch",
        `entries[${i}].proof length ${entry.proof.length} != rebuilt ${expectedProof.length}`,
      );
    }
    for (let j = 0; j < expectedProof.length; j++) {
      const siblingHex = Buffer.from(expectedProof[j]!).toString("hex");
      if (entry.proof[j] !== siblingHex) {
        throw new RustSnapshotArtifactError(
          "merkle-mismatch",
          `entries[${i}].proof[${j}] disagrees with rebuilt tree`,
        );
      }
    }
    if (!verifyMerkleProof(rebuilt.root(), expectedLeaf, expectedProof)) {
      throw new RustSnapshotArtifactError(
        "merkle-mismatch",
        `entries[${i}] proof failed verification against root`,
      );
    }
  }

  // Governed-input provenance check (default true for M1 / claims-grade)
  const requireProvenance = opts.requireGovernedProvenance ?? true;
  if (requireProvenance) {
    if (!a.provenance || typeof a.provenance !== "object") {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        "governed provenance is required for claims-grade / M1 verification",
      );
    }
    const lockProv = a.provenance.lock_evidence;
    if (!lockProv || typeof lockProv !== "object") {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        "provenance.lock_evidence is required",
      );
    }
    if (lockProv.source !== "rpc") {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        `unsupported provenance.lock_evidence.source "${String(lockProv.source)}" (expected "rpc")`,
      );
    }
    if (lockProv.commitment !== "confirmed" && lockProv.commitment !== "finalized") {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        `unsupported provenance.lock_evidence.commitment "${String(lockProv.commitment)}"`,
      );
    }
    const lockProgramId = mustBePubkey("provenance.lock_evidence.program_id", lockProv.program_id);
    if (lockProgramId.toBase58() !== UNCX_RAYDIUM_V4_LOCKER_PROGRAM_ID) {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        `provenance.lock_evidence.program_id (${lockProgramId.toBase58()}) != UNCX locker program (${UNCX_RAYDIUM_V4_LOCKER_PROGRAM_ID})`,
      );
    }
    const lockAnchorSlot = mustBePosU64("provenance.lock_evidence.anchor_slot", lockProv.anchor_slot);
    if (lockAnchorSlot !== snapshotSlot) {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        `provenance.lock_evidence.anchor_slot (${lockAnchorSlot}) != snapshot_slot (${snapshotSlot})`,
      );
    }
    const lockProvRecords = mustBeNonNegU64(
      "provenance.lock_evidence.records_seen",
      lockProv.records_seen,
    );
    const lockProvTotal = mustBeNonNegU64(
      "provenance.lock_evidence.total_locked",
      lockProv.total_locked,
    );
    if (lockProvRecords !== lockRecordsSeen || lockProvTotal !== totalLocked) {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        "provenance.lock_evidence totals disagree with locked report",
      );
    }
    const sinkProv = a.provenance.sink_ledger;
    if (explicitSinkCount > 0 && (!sinkProv || typeof sinkProv !== "object")) {
      throw new RustSnapshotArtifactError(
        "provenance-invalid",
        "explicit_sink exclusions present without governed provenance.sink_ledger",
      );
    }
    if (sinkProv !== null && sinkProv !== undefined) {
      if (typeof sinkProv !== "object") {
        throw new RustSnapshotArtifactError(
          "provenance-invalid",
          "provenance.sink_ledger must be an object or null",
        );
      }
      if (
        sinkProv.schema_version !== 1 ||
        typeof sinkProv.ledger_id !== "string" ||
        sinkProv.ledger_id.trim() === ""
      ) {
        throw new RustSnapshotArtifactError(
          "provenance-invalid",
          "provenance.sink_ledger schema_version or ledger_id invalid",
        );
      }
      mustBeLowercaseHexBytes("provenance.sink_ledger.input_sha256", sinkProv.input_sha256, 32);
      const provEntryCount = mustBeNonNegSafeInt(
        "provenance.sink_ledger.entry_count",
        sinkProv.entry_count,
      );
      const provSinkTotal = mustBeNonNegU64(
        "provenance.sink_ledger.sink_exclusions_total",
        sinkProv.sink_exclusions_total,
      );
      if (provEntryCount !== explicitSinkCount) {
        throw new RustSnapshotArtifactError(
          "provenance-invalid",
          `provenance.sink_ledger.entry_count (${provEntryCount}) != explicit_sink count (${explicitSinkCount})`,
        );
      }
      if (provSinkTotal !== sinkExclusionsTotal) {
        throw new RustSnapshotArtifactError(
          "provenance-invalid",
          "provenance.sink_ledger.sink_exclusions_total disagrees with reconciliation",
        );
      }
    }
  }

  return {
    artifact: a as RustSnapshotArtifact,
    sha256Hex,
    merkleRootBytes: rootBytes,
  };
}

/**
 * Load a Rust `grave-snapshotter` sealed `SnapshotArtifact` v2 JSON file from
 * disk and verify it fail-closed.
 */
export function loadRustSnapshotArtifactFile(
  filePath: string,
  opts: VerifyRustSnapshotArtifactOptions = {},
): VerifiedRustSnapshotArtifact {
  const rawBuf = readFileSync(filePath);
  return verifyRustSnapshotArtifact(rawBuf, opts);
}
