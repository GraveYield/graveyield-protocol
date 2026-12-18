// SPDX-License-Identifier: Apache-2.0
//
// Track 3B unit tests:
//   - M1 Stage 10 / §7.4 Rust `grave-snapshotter` SnapshotArtifact v2
//     fail-closed verification (SHA-256, canonical ordering, reconciliation,
//     Merkle root/leaf/proof re-derivation, governed provenance)
//   - MerkleService `m1RustSnapshotOnly: true` refusing SDK root substitution
//   - OpsConfig `CLUSTER=local-mainnet-fork` loopback RPC enforcement

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, it } from "node:test";

import { Keypair, PublicKey } from "@solana/web3.js";
import { SnapshotMerkleTree } from "@graveyield/sdk";

import { AlertManager } from "../src/alerts.js";
import { loadOpsConfig } from "../src/config.js";
import { HealthRegistry } from "../src/health.js";
import {
  MerkleService,
  RUST_SNAPSHOT_ARTIFACT_FORMAT_VERSION,
  RustSnapshotArtifactError,
  verifyRustSnapshotArtifact,
  type RustSnapshotArtifact,
} from "../src/merkleService.js";

function compareBytesLex(a: Uint8Array, b: Uint8Array): number {
  const len = Math.min(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const diff = a[i]! - b[i]!;
    if (diff !== 0) return diff;
  }
  return a.length - b.length;
}

async function buildValidRustArtifact(opts?: {
  sinkBalance?: number;
  lockedTotal?: number;
}): Promise<{ artifact: RustSnapshotArtifact; json: string; sha256: string }> {
  const pool = (await Keypair.generate()).publicKey;
  const amm = new PublicKey("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8");
  const lpMint = (await Keypair.generate()).publicKey;
  const uncxProgram = (await Keypair.generate()).publicKey;

  const rawHolders = [
    { owner: (await Keypair.generate()).publicKey, lpBalance: 500_000n },
    { owner: (await Keypair.generate()).publicKey, lpBalance: 250_000n },
    { owner: (await Keypair.generate()).publicKey, lpBalance: 250_000n },
  ].sort((a, b) => compareBytesLex(a.owner.toBytes(), b.owner.toBytes()));

  const tree = SnapshotMerkleTree.fromEntries(rawHolders);
  const entries = rawHolders.map((h, i) => ({
    owner: h.owner.toBase58(),
    lp_balance: Number(h.lpBalance),
    leaf: Buffer.from(tree.leaf(i)!).toString("hex"),
    proof: tree.proof(i)!.map((p) => Buffer.from(p).toString("hex")),
  }));

  const entriesTotal = 1_000_000;
  const sinkTotal = opts?.sinkBalance ?? 0;
  const totalSupply = entriesTotal + sinkTotal;
  const lockedTotal = opts?.lockedTotal ?? 0;

  const exclusions: RustSnapshotArtifact["exclusions"] = [];
  if (sinkTotal > 0) {
    exclusions.push({
      owner: (await Keypair.generate()).publicKey.toBase58(),
      lp_balance: sinkTotal,
      reason: "explicit_sink",
    });
  }

  const artifact: RustSnapshotArtifact = {
    format_version: RUST_SNAPSHOT_ARTIFACT_FORMAT_VERSION,
    pool_address: pool.toBase58(),
    amm_program_id: amm.toBase58(),
    lp_mint: lpMint.toBase58(),
    snapshot_slot: 310_000_123,
    lp_total_supply_at_snapshot: totalSupply,
    merkle_root: Buffer.from(tree.root()).toString("hex"),
    leaf_count: entries.length,
    tree_depth: 2,
    entries,
    reconciliation: {
      enumerated_total: totalSupply,
      entries_total: entriesTotal,
      sink_exclusions_total: sinkTotal,
    },
    exclusions,
    locked: {
      lock_records_seen: lockedTotal > 0 ? 1 : 0,
      total_locked: lockedTotal,
      attributions:
        lockedTotal > 0
          ? [{ owner: rawHolders[0]!.owner.toBase58(), lp_balance: lockedTotal }]
          : [],
      custody: null,
    },
    provenance: {
      sink_ledger:
        sinkTotal > 0
          ? {
              schema_version: 1,
              ledger_id: "gy-m1-sink-ledger-v1",
              input_sha256: "a".repeat(64),
              entry_count: 1,
              sink_exclusions_total: sinkTotal,
            }
          : null,
      lock_evidence: {
        source: "rpc",
        program_id: uncxProgram.toBase58(),
        commitment: "finalized",
        anchor_slot: 310_000_123,
        records_seen: lockedTotal > 0 ? 1 : 0,
        total_locked: lockedTotal,
      },
    },
  };

  const json = `${JSON.stringify(artifact, null, 2)}\n`;
  const sha256 = createHash("sha256").update(json, "utf8").digest("hex");
  return { artifact, json, sha256 };
}

describe("M1 Stage 10 / §7.4 Rust SnapshotArtifact v2 verification", () => {
  it("verifies a valid Rust SnapshotArtifact v2 with pinned SHA-256 and governed provenance", async () => {
    const { artifact, json, sha256 } = await buildValidRustArtifact({ sinkBalance: 50_000 });
    const verified = verifyRustSnapshotArtifact(json, {
      expectedSha256: sha256,
      expectedPool: new PublicKey(artifact.pool_address),
      expectedLpMint: new PublicKey(artifact.lp_mint),
    });
    assert.equal(verified.sha256Hex, sha256);
    assert.equal(Buffer.from(verified.merkleRootBytes).toString("hex"), artifact.merkle_root);
  });

  it("rejects SHA-256 mismatch fail-closed", async () => {
    const { json } = await buildValidRustArtifact();
    assert.throws(
      () => verifyRustSnapshotArtifact(json, { expectedSha256: "0".repeat(64) }),
      (err: unknown) => err instanceof RustSnapshotArtifactError && err.code === "sha256-mismatch",
    );
  });

  it("rejects tampered Merkle root or proof fail-closed", async () => {
    const { artifact } = await buildValidRustArtifact();
    const tamperedRoot = { ...artifact, merkle_root: "f".repeat(64) };
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(tamperedRoot)),
      (err: unknown) => err instanceof RustSnapshotArtifactError && err.code === "merkle-mismatch",
    );

    const tamperedProof = structuredClone(artifact);
    tamperedProof.entries[0]!.proof[0] = "e".repeat(64);
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(tamperedProof)),
      (err: unknown) => err instanceof RustSnapshotArtifactError && err.code === "merkle-mismatch",
    );
  });

  it("rejects broken conservation reconciliation identity", async () => {
    const { artifact } = await buildValidRustArtifact();
    const badRecon = structuredClone(artifact);
    badRecon.reconciliation.enumerated_total += 1;
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(badRecon)),
      (err: unknown) =>
        err instanceof RustSnapshotArtifactError && err.code === "reconciliation-mismatch",
    );
  });

  it("rejects unsorted entries and missing governed provenance", async () => {
    const { artifact } = await buildValidRustArtifact();
    const reversed = structuredClone(artifact);
    reversed.entries.reverse();
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(reversed)),
      (err: unknown) =>
        err instanceof RustSnapshotArtifactError && err.code === "ordering-violation",
    );

    const noProv = { ...artifact, provenance: null };
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(noProv)),
      (err: unknown) =>
        err instanceof RustSnapshotArtifactError && err.code === "provenance-invalid",
    );

    const badDepth = structuredClone(artifact);
    badDepth.tree_depth = 99;
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(badDepth)),
      (err: unknown) => err instanceof RustSnapshotArtifactError && err.code === "merkle-mismatch",
    );

    const badLocked = structuredClone(artifact);
    badLocked.locked.total_locked = 500;
    badLocked.locked.attributions = [];
    if (badLocked.provenance) badLocked.provenance.lock_evidence.total_locked = 500;
    assert.throws(
      () => verifyRustSnapshotArtifact(JSON.stringify(badLocked)),
      (err: unknown) =>
        err instanceof RustSnapshotArtifactError && err.code === "reconciliation-mismatch",
    );
  });

  it("MerkleService with m1RustSnapshotOnly refuses SDK substitution and verifies Rust file", async () => {
    const health = new HealthRegistry();
    const alerts = new AlertManager();
    const svc = new MerkleService({ health, alerts, m1RustSnapshotOnly: true });

    const dummyPool = (await Keypair.generate()).publicKey;
    await assert.rejects(
      () => svc.buildForPool({} as never, dummyPool),
      (err: unknown) =>
        err instanceof RustSnapshotArtifactError && err.code === "sdk-substitution-refused",
    );

    const dir = mkdtempSync(join(tmpdir(), "gy-rust-snap-"));
    try {
      const { json, sha256 } = await buildValidRustArtifact({ lockedTotal: 100_000 });
      const filePath = join(dir, "snapshot.json");
      writeFileSync(filePath, json, "utf8");

      const verified = svc.verifyAndRegisterRustArtifact(filePath, { expectedSha256: sha256 });
      assert.equal(verified.sha256Hex, sha256);
      assert.equal(health.snapshot().counters["merkle.rust-artifacts-verified"], 1);
      assert.equal(health.snapshot().counters["merkle.sdk-substitution-blocked"], 1);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});

describe("OpsConfig local-mainnet-fork guard", () => {
  it("defaults RPC_URL to loopback and rejects remote RPCs when CLUSTER=local-mainnet-fork", () => {
    const cfg = loadOpsConfig({ CLUSTER: "local-mainnet-fork" });
    assert.equal(cfg.cluster, "local-mainnet-fork");
    assert.equal(cfg.rpcUrl, "http://127.0.0.1:8899");

    assert.throws(
      () =>
        loadOpsConfig({
          CLUSTER: "local-mainnet-fork",
          RPC_URL: "https://api.mainnet-beta.solana.com",
        }),
      /refuses non-loopback RPC_URL/,
    );
  });
});
