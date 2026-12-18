// SPDX-License-Identifier: Apache-2.0
//
// Q-05 / D-09 canonical grave-indexer C1 evidence wiring tests.
//
// Verifies that `graveyield-protocol/indexer` consumes signed canonical
// `grave-indexer` C1 `EvidenceBundle` v1 artifacts without holding
// `ACTIVITY_ORACLE_KEY`, verifies every structural, cryptographic,
// binding, and SlotHashes invariant fail-closed, and rejects legacy
// local C1 signing by default.

import { test, describe } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  Connection,
  Keypair,
  PublicKey,
  SYSVAR_SLOT_HASHES_PUBKEY,
  TransactionInstruction,
  type AccountInfo,
} from "@solana/web3.js";
import nacl from "tweetnacl";
import {
  IX_DATA_MSG_OFFSET,
  WSOL_MINT,
  buildAttestationMessage,
  parseAttestationMessage,
  scannerProtocolConfigPda,
} from "@graveyield/sdk";

import {
  CanonicalC1EvidenceError,
  FileSystemCanonicalC1Provider,
  InMemoryCanonicalC1Provider,
  loadConfig,
  parseCanonicalC1Bundle,
  submitCandidate,
  verifyCanonicalC1Bundle,
  type CanonicalC1EvidenceBundle,
  type Candidate,
  type IndexerConfig,
} from "../src/index.js";
import { DEVNET_SCANNER_PROGRAM_ID, DEVNET_VAULT_PROGRAM_ID } from "../src/config.js";

const RAYDIUM_V4_PROGRAM_ID = new PublicKey("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8");
const CANDIDATE_POOL = new PublicKey("9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM");
const ISSUED_SLOT = 300_000_004;

function hashFor(slot: number, fill: number): Uint8Array {
  const hash = new Uint8Array(32).fill(fill);
  new DataView(hash.buffer).setBigUint64(0, BigInt(slot), true);
  return hash;
}

function encodeSlotHashes(entries: ReadonlyArray<readonly [number, number]>): Buffer {
  const buf = Buffer.alloc(8 + entries.length * 40);
  const view = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  view.setBigUint64(0, BigInt(entries.length), true);
  entries.forEach(([slot, fill], i) => {
    view.setBigUint64(8 + i * 40, BigInt(slot), true);
    buf.set(hashFor(slot, fill), 8 + i * 40 + 8);
  });
  return buf;
}

function eligiblePoolBytes(): Buffer {
  const buf = Buffer.alloc(752);
  buf.set(new PublicKey(new Uint8Array(32).fill(0x11)).toBytes(), 336);
  buf.set(new PublicKey(new Uint8Array(32).fill(0x22)).toBytes(), 368);
  buf.set(new PublicKey(new Uint8Array(32).fill(0x13)).toBytes(), 400);
  buf.set(WSOL_MINT.toBytes(), 432);
  buf.set(new PublicKey(new Uint8Array(32).fill(0x44)).toBytes(), 464);
  return buf;
}

class CanonicalFakeRpc {
  sysvarData: Buffer | null = encodeSlotHashes([
    [ISSUED_SLOT, 0xd4],
    [300_000_002, 0xd2],
  ]);
  poolData: Buffer | null = eligiblePoolBytes();

  asConnection(): Connection {
    return this as unknown as Connection;
  }

  async getAccountInfo(address: PublicKey) {
    if (address.equals(CANDIDATE_POOL)) {
      if (!this.poolData) return null;
      return {
        lamports: 1_000_000,
        data: Buffer.from(this.poolData),
        owner: RAYDIUM_V4_PROGRAM_ID,
        executable: false,
        rentEpoch: 0n,
      } as AccountInfo<Uint8Array>;
    }
    if (address.equals(SYSVAR_SLOT_HASHES_PUBKEY) && this.sysvarData) {
      return {
        lamports: 1_000_000,
        data: Buffer.from(this.sysvarData),
        owner: new PublicKey("Sysvar1111111111111111111111111111111111111"),
        executable: false,
        rentEpoch: 0n,
      } as AccountInfo<Uint8Array>;
    }
    return null;
  }
}

async function makeSignedCanonicalBundle(opts?: {
  oracle?: Keypair;
  poolAddress?: PublicKey;
  scannerProgramId?: PublicKey;
  cluster?: "devnet" | "mainnet-beta";
  issuedSlot?: number;
  slotHash?: Uint8Array;
  lastSwapUnixTs?: number;
}): Promise<{ bundle: CanonicalC1EvidenceBundle; oracle: Keypair }> {
  const oracle = opts?.oracle ?? (await Keypair.generate());
  const poolAddress = opts?.poolAddress ?? CANDIDATE_POOL;
  const scannerProgramId = opts?.scannerProgramId ?? DEVNET_SCANNER_PROGRAM_ID;
  const cluster = opts?.cluster ?? "devnet";
  const issuedSlot = opts?.issuedSlot ?? ISSUED_SLOT;
  const slotHash = opts?.slotHash ?? hashFor(issuedSlot, 0xd4);
  const lastSwapUnixTs = opts?.lastSwapUnixTs ?? 1_700_000_000;

  const msg = buildAttestationMessage({
    ammProgramId: RAYDIUM_V4_PROGRAM_ID,
    poolAddress,
    lastSwapUnixTs,
    issuedSlot,
    slotHash,
  });
  const signature = nacl.sign.detached(Buffer.from(msg), oracle.secretKey);

  const bundle: CanonicalC1EvidenceBundle = {
    schemaVersion: 1,
    destination: {
      cluster,
      scannerProgramId: scannerProgramId.toBase58(),
      protocolConfigPda: scannerProtocolConfigPda(scannerProgramId).toBase58(),
    },
    poolIdentity: {
      ammProgramId: RAYDIUM_V4_PROGRAM_ID.toBase58(),
      poolAddress: poolAddress.toBase58(),
      baseMint: new PublicKey(new Uint8Array(32).fill(0x13)).toBase58(),
      quoteMint: WSOL_MINT.toBase58(),
      lpMint: new PublicKey(new Uint8Array(32).fill(0x44)).toBase58(),
      coinVault: new PublicKey(new Uint8Array(32).fill(0x11)).toBase58(),
      pcVault: new PublicKey(new Uint8Array(32).fill(0x22)).toBase58(),
    },
    activity: {
      lastSwapUnixTs,
      lastSwapSlot: 299_999_900,
      lastSwapSignature: "5CanonicalGraveIndexerSwapSig11111111111111111111111111111111",
      derivationCluster: "mainnet-beta",
    },
    issuance: {
      issuedSlot,
      slotHashHex: Buffer.from(slotHash).toString("hex"),
      issuedAtUnixMs: 1_766_000_000_000,
    },
    attestation: {
      msgHex: Buffer.from(msg).toString("hex"),
      signatureHex: Buffer.from(signature).toString("hex"),
      oraclePublicKey: oracle.publicKey.toBase58(),
    },
    discoveryFingerprint: "a".repeat(64),
    createdAtUnixMs: 1_766_000_000_000,
  };
  return { bundle, oracle };
}

function makeConfig(overrides?: Partial<IndexerConfig>): IndexerConfig {
  return {
    rpcUrl: "http://127.0.0.1:8899",
    cluster: "devnet",
    scannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
    vaultProgramId: DEVNET_VAULT_PROGRAM_ID,
    activityOracleSecretKey: null,
    activityOraclePublicKey: PublicKey.default,
    minTvlLamports: 500_000_000n,
    inactivitySeconds: 7_776_000n,
    priceCollapseBps: 9_900,
    lpBurnDustThreshold: 1_000n,
    maxCandidatesPerCycle: 10,
    pollIntervalMs: 1_000,
    maxPoolsPerScan: 100,
    signatureScanLimit: 1000,
    ...overrides,
  };
}

function makeCandidate(): Candidate {
  return {
    poolAddress: CANDIDATE_POOL,
    ammProgramId: RAYDIUM_V4_PROGRAM_ID,
    discovery: {
      poolAddress: CANDIDATE_POOL,
      pool: {
        coinVault: PublicKey.default,
        pcVault: PublicKey.default,
        baseMint: new PublicKey(new Uint8Array(32).fill(0x13)),
        quoteMint: WSOL_MINT,
        lpMint: PublicKey.default,
      },
      fetchedAtSlot: 0,
    },
    activity: {
      poolAddress: CANDIDATE_POOL,
      lastSwapUnixTs: 1_700_000_000,
      lastSwapSlot: 299_999_900,
      lastSwapSignature: "5CanonicalGraveIndexerSwapSig11111111111111111111111111111111",
      noSwapFound: false,
      unresolved: false,
    },
    reserves: {
      poolAddress: CANDIDATE_POOL,
      coinReserve: 0n,
      pcReserve: 0n,
      lpSupply: 0n,
      wsolSideIdentified: true,
      tvlLamports: 600_000_000n,
    },
    metadata: {
      poolAddress: CANDIDATE_POOL,
      baseMint: PublicKey.default,
      baseDecimals: 9,
      baseSupply: 0n,
      quoteMint: PublicKey.default,
      quoteDecimals: 6,
      quoteSupply: 0n,
      lpMint: PublicKey.default,
      lpDecimals: 2,
      lpSupply: 0n,
    },
    preFilter: {
      poolAddress: CANDIDATE_POOL,
      passed: true,
      failedCriteria: [],
      criteriaBitmap: 0x3f,
    },
  };
}

describe("Q-05 canonical grave-indexer C1 evidence consumer", () => {
  test("parses and submits a valid canonical bundle with ZERO local oracle secret key", async () => {
    const rpc = new CanonicalFakeRpc();
    const { bundle, oracle } = await makeSignedCanonicalBundle();
    const writer = await Keypair.generate();
    const sent: Array<{ instructions: TransactionInstruction[] }> = [];

    const provider = new InMemoryCanonicalC1Provider();
    provider.set(CANDIDATE_POOL, bundle);

    const result = await submitCandidate(
      rpc.asConnection(),
      makeConfig({ activityOraclePublicKey: oracle.publicKey }),
      makeCandidate(),
      {
        writer,
        canonicalC1Provider: provider,
        sendOverride: async (_conn, tx) => {
          sent.push({ instructions: tx.instructions });
          return "canonical-sig-1";
        },
      },
    );

    assert.equal(result.status, "confirmed", result.error);
    assert.equal(result.signature, "canonical-sig-1");
    assert.equal(sent.length, 1);
    assert.equal(sent[0]!.instructions.length, 2);

    // Phase1 instruction data carries the exact 112-byte canonical message after the 8-byte discriminator.
    const phase1Data = sent[0]!.instructions[1]!.data;
    const embeddedMsg = new Uint8Array(
      phase1Data.subarray(IX_DATA_MSG_OFFSET, IX_DATA_MSG_OFFSET + 112),
    );
    assert.equal(Buffer.from(embeddedMsg).toString("hex"), bundle.attestation.msgHex);
    const parsed = parseAttestationMessage(embeddedMsg);
    assert.equal(parsed.issuedSlot, ISSUED_SLOT);
    assert.equal(parsed.lastSwapUnixTs, 1_700_000_000);
  });

  test("FileSystemCanonicalC1Provider loads grave-indexer evidence-<pool>.json filename", async () => {
    const dir = mkdtempSync(join(tmpdir(), "gy-q05-"));
    try {
      const { bundle, oracle } = await makeSignedCanonicalBundle();
      writeFileSync(
        join(dir, `evidence-${CANDIDATE_POOL.toBase58()}.json`),
        JSON.stringify(bundle),
        "utf8",
      );
      const provider = new FileSystemCanonicalC1Provider(dir);
      const raw = await provider.getBundleForPool(CANDIDATE_POOL);
      assert.ok(raw !== null);
      const verified = parseCanonicalC1Bundle(raw);
      assert.equal(verified.oraclePublicKey.toBase58(), oracle.publicKey.toBase58());
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("rejects tampered Ed25519 signature fail-closed", async () => {
    const rpc = new CanonicalFakeRpc();
    const { bundle, oracle } = await makeSignedCanonicalBundle();
    const sigBytes = Buffer.from(bundle.attestation.signatureHex, "hex");
    sigBytes[0] ^= 0xff;
    bundle.attestation.signatureHex = sigBytes.toString("hex");

    let called = false;
    const result = await submitCandidate(
      rpc.asConnection(),
      makeConfig({ activityOraclePublicKey: oracle.publicKey }),
      makeCandidate(),
      {
        writer: await Keypair.generate(),
        canonicalC1Bundle: bundle,
        sendOverride: async () => {
          called = true;
          return "should-not-send";
        },
      },
    );

    assert.equal(result.status, "failed");
    assert.ok(result.error?.includes("canonical-c1-invalid-signature"), result.error);
    assert.equal(called, false);
  });

  test("rejects msgHex/field disagreement (6027 binding analogue)", async () => {
    const { bundle } = await makeSignedCanonicalBundle();
    bundle.activity.lastSwapUnixTs += 1;
    assert.throws(
      () => parseCanonicalC1Bundle(bundle),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "binding-mismatch",
    );
  });

  test("rejects wrong oracle public key, wrong pool, and wrong cluster", async () => {
    const rpc = new CanonicalFakeRpc();
    const { bundle } = await makeSignedCanonicalBundle();
    const otherOracle = await Keypair.generate();

    await assert.rejects(
      () =>
        verifyCanonicalC1Bundle(bundle, {
          connection: rpc.asConnection(),
          expectedCluster: "devnet",
          expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
          expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
          expectedPoolAddress: CANDIDATE_POOL,
          expectedOraclePublicKey: otherOracle.publicKey,
        }),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "oracle-mismatch",
    );

    await assert.rejects(
      () =>
        verifyCanonicalC1Bundle(bundle, {
          connection: rpc.asConnection(),
          expectedCluster: "mainnet-beta",
          expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
          expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
          expectedPoolAddress: CANDIDATE_POOL,
        }),
      (err: unknown) =>
        err instanceof CanonicalC1EvidenceError && err.code === "destination-mismatch",
    );

    const wrongPool = (await Keypair.generate()).publicKey;
    await assert.rejects(
      () =>
        verifyCanonicalC1Bundle(bundle, {
          connection: rpc.asConnection(),
          expectedCluster: "devnet",
          expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
          expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
          expectedPoolAddress: wrongPool,
        }),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "pool-mismatch",
    );
  });

  test("rejects stale issuedSlot (6029) and mismatched SlotHashes hash (6030)", async () => {
    const rpc = new CanonicalFakeRpc();
    const stale = await makeSignedCanonicalBundle({ issuedSlot: 299_999_000 });
    await assert.rejects(
      () =>
        verifyCanonicalC1Bundle(stale.bundle, {
          connection: rpc.asConnection(),
          expectedCluster: "devnet",
          expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
          expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
          expectedPoolAddress: CANDIDATE_POOL,
        }),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "slot-hash-stale",
    );

    const wrongHash = await makeSignedCanonicalBundle({
      issuedSlot: ISSUED_SLOT,
      slotHash: hashFor(ISSUED_SLOT, 0xaa),
    });
    await assert.rejects(
      () =>
        verifyCanonicalC1Bundle(wrongHash.bundle, {
          connection: rpc.asConnection(),
          expectedCluster: "devnet",
          expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
          expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
          expectedPoolAddress: CANDIDATE_POOL,
        }),
      (err: unknown) =>
        err instanceof CanonicalC1EvidenceError && err.code === "slot-hash-mismatch",
    );
  });

  test("Q-05 default enforcement rejects local oracleKeypair when allowLegacyLocalC1Signing is not true", async () => {
    const rpc = new CanonicalFakeRpc();
    let called = false;
    const result = await submitCandidate(rpc.asConnection(), makeConfig(), makeCandidate(), {
      writer: await Keypair.generate(),
      oracleKeypair: await Keypair.generate(),
      sendOverride: async () => {
        called = true;
        return "should-not-send";
      },
    });
    assert.equal(result.status, "skipped");
    assert.ok(result.error?.startsWith("q05-canonical-c1-required:"), result.error);
    assert.equal(called, false);
  });

  test("loadConfig parses CANONICAL_C1_EVIDENCE_DIR, ACTIVITY_ORACLE_PUBLIC_KEY, and defaults ALLOW_LEGACY_LOCAL_C1_SIGNING=false", async () => {
    const saved = { ...process.env };
    try {
      const oracle = await Keypair.generate();
      process.env.CANONICAL_C1_EVIDENCE_DIR = "/tmp/gy-canonical-c1";
      process.env.ACTIVITY_ORACLE_PUBLIC_KEY = oracle.publicKey.toBase58();
      delete process.env.ALLOW_LEGACY_LOCAL_C1_SIGNING;
      process.env.ACTIVITY_ORACLE_KEY = "invalid-ignored-without-opt-in";

      const cfg = loadConfig();
      assert.equal(cfg.canonicalC1EvidenceDir, "/tmp/gy-canonical-c1");
      assert.equal(cfg.activityOraclePublicKey.toBase58(), oracle.publicKey.toBase58());
      assert.equal(cfg.allowLegacyLocalC1Signing, false);
      assert.equal(cfg.activityOracleSecretKey, null);
    } finally {
      process.env = saved;
    }
  });

  test("rejects future lastSwapUnixTs (6028 analogue) and all-zero oraclePublicKey", async () => {
    const rpc = new CanonicalFakeRpc();
    const future = await makeSignedCanonicalBundle({ lastSwapUnixTs: 2_000_000_000 });
    await assert.rejects(
      () =>
        verifyCanonicalC1Bundle(future.bundle, {
          connection: rpc.asConnection(),
          expectedCluster: "devnet",
          expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
          expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
          expectedPoolAddress: CANDIDATE_POOL,
          nowUnixSeconds: 1_766_000_000,
        }),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "invalid-timestamp",
    );

    const { bundle } = await makeSignedCanonicalBundle();
    bundle.attestation.oraclePublicKey = PublicKey.default.toBase58();
    assert.throws(
      () => parseCanonicalC1Bundle(bundle),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "malformed-bundle",
    );
  });

  test("rejects canonical bundle whose baseMint/quoteMint disagrees with live on-chain pool account", async () => {
    const rpc = new CanonicalFakeRpc();
    const { bundle, oracle } = await makeSignedCanonicalBundle();
    bundle.poolIdentity.baseMint = (await Keypair.generate()).publicKey.toBase58();

    const result = await submitCandidate(
      rpc.asConnection(),
      makeConfig({ activityOraclePublicKey: oracle.publicKey }),
      makeCandidate(),
      {
        writer: await Keypair.generate(),
        canonicalC1Bundle: bundle,
        sendOverride: async () => "should-not-send",
      },
    );
    assert.equal(result.status, "failed");
    assert.ok(result.error?.includes("canonical-c1-pool-mismatch"), result.error);
  });

  test("accepts destination.cluster=local-mainnet-fork while keeping derivationCluster mainnet-beta|devnet", async () => {
    const rpc = new CanonicalFakeRpc();
    const { bundle } = await makeSignedCanonicalBundle();
    bundle.destination.cluster = "local-mainnet-fork";
    const verified = await verifyCanonicalC1Bundle(bundle, {
      connection: rpc.asConnection(),
      expectedCluster: "local-mainnet-fork",
      expectedScannerProgramId: DEVNET_SCANNER_PROGRAM_ID,
      expectedAmmProgramId: RAYDIUM_V4_PROGRAM_ID,
      expectedPoolAddress: CANDIDATE_POOL,
    });
    assert.equal(verified.bundle.destination.cluster, "local-mainnet-fork");

    // derivationCluster must never be local-mainnet-fork
    const badDeriv = structuredClone(bundle) as unknown as {
      activity: { derivationCluster: string };
    };
    badDeriv.activity.derivationCluster = "local-mainnet-fork";
    assert.throws(
      () => parseCanonicalC1Bundle(badDeriv),
      (err: unknown) => err instanceof CanonicalC1EvidenceError && err.code === "malformed-bundle",
    );
  });

  test("loadConfig enforces loopback RPC when CLUSTER=local-mainnet-fork", () => {
    const prevCluster = process.env.CLUSTER;
    const prevRpc = process.env.RPC_URL;
    try {
      process.env.CLUSTER = "local-mainnet-fork";
      delete process.env.RPC_URL;
      const cfg = loadConfig();
      assert.equal(cfg.cluster, "local-mainnet-fork");
      assert.equal(cfg.rpcUrl, "http://127.0.0.1:8899");

      process.env.RPC_URL = "https://api.mainnet-beta.solana.com";
      assert.throws(() => loadConfig(), /refuses non-loopback RPC_URL/);
    } finally {
      if (prevCluster === undefined) delete process.env.CLUSTER;
      else process.env.CLUSTER = prevCluster;
      if (prevRpc === undefined) delete process.env.RPC_URL;
      else process.env.RPC_URL = prevRpc;
    }
  });
});
