#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// GY-OPS-ORACLE-003 §7 Deferred Gate #1 — Live local `solana-test-validator`
// 72-hour clock-warp 3-key oracle rotation drill against the CI-pinned
// 3.0.10 / SBPF v0 ELFs (`grave_scanner.so`, `grave_vault.so`).
//
// Strictly local loopback (`127.0.0.1`); zero public-cluster RPC traffic.
//
// Usage:
//   SOLANA_BIN=/path/to/solana-3.0.10/bin \
//     node --experimental-global-webcrypto scripts/ops/oracle003_live_rotation_drill.mjs

import { spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

if (typeof globalThis.CustomEvent === "undefined") {
  globalThis.CustomEvent = class CustomEvent extends Event {
    constructor(type, params = {}) {
      super(type, params);
      this.detail = params.detail ?? null;
    }
  };
}

const sdkRequire = createRequire(new URL("../../sdk/package.json", import.meta.url));
const {
  AddressLookupTableProgram,
  Connection,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionMessage,
  VersionedTransaction,
} = sdkRequire("@solana/web3.js");
const {
  MINT_SIZE,
  TOKEN_PROGRAM_ID,
  createInitializeMint2Instruction,
  createAssociatedTokenAccountInstruction,
  createMintToInstruction,
  getAssociatedTokenAddressSync,
} = sdkRequire("@solana/spl-token");

import {
  buildScannerInitializeIx,
  buildVaultInitializeIx,
  buildScannerQueueConfigUpdateIx,
  buildScannerExecuteConfigUpdateIx,
  buildScannerCancelConfigUpdateIx,
  buildVaultQueueConfigUpdateIx,
  buildVaultExecuteConfigUpdateIx,
  buildVaultCancelConfigUpdateIx,
  buildRecordLaunchPriceIx,
  buildLaunchPriceMessage,
  buildLaunchPriceEd25519VerifyInstruction,
  buildSnapshotAttestationMessage,
  buildSnapshotEd25519VerifyInstruction,
  buildSalvagePoolIx,
  decodeScannerProtocolConfig,
  decodeVaultProtocolConfig,
  scannerProtocolConfigPda,
  scannerPendingConfigUpdatePda,
  vaultProtocolConfigPda,
  vaultPendingConfigUpdatePda,
  eligibilityCertPda,
  launchPricePda,
} from "../../sdk/dist/index.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

const SCANNER_PROGRAM_ID = new PublicKey("EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL");
const VAULT_PROGRAM_ID = new PublicKey("7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya");
const SYSVAR_CLOCK = new PublicKey("SysvarC1ock11111111111111111111111111111111");
const SYSVAR_SLOT_HASHES = new PublicKey("SysvarS1otHashes111111111111111111111111111");

// Canonical v1.1.0 CI-pinned 3.0.10 / SBPF v0 ELF SHA-256 digests
// (docs/security/GY-AUDIT-FREEZE-V1-0-2026-12-26.md).
const EXPECTED_SCANNER_SHA256 = "9c203bfd36daf53db394905ae3ccca7b3326dc0c1d5d0051219b5bc6316beecc";
const EXPECTED_VAULT_SHA256 = "9148c6f7bac33c2bff226d58ae4549315bc3d74c1f3af9ec56eefc26b267d543";

const TIMELOCK_SECONDS = 259_200; // 72 hours
const RPC_PORT = Number(process.env.DRILL_RPC_PORT || "18999");
const FAUCET_PORT = Number(process.env.DRILL_FAUCET_PORT || "19999");
const RPC_URL = `http://127.0.0.1:${RPC_PORT}`;

const SOLANA_BIN = process.env.SOLANA_BIN || "";
const VALIDATOR_BIN = SOLANA_BIN
  ? path.join(SOLANA_BIN, "solana-test-validator")
  : "solana-test-validator";

const SCANNER_SO = process.env.SCANNER_SO || path.join(REPO_ROOT, "target/deploy/grave_scanner.so");
const VAULT_SO = process.env.VAULT_SO || path.join(REPO_ROOT, "target/deploy/grave_vault.so");

function sha256File(filePath) {
  return crypto.createHash("sha256").update(fs.readFileSync(filePath)).digest("hex");
}

function ed25519Sign(keypair, msg) {
  // Construct PKCS#8 DER for raw 32-byte Ed25519 seed (RFC 8410) for Node crypto.sign.
  const seed = keypair.secretKey.slice(0, 32);
  const pkcs8Prefix = Buffer.from("302e020100300506032b657004220420", "hex");
  const privKey = crypto.createPrivateKey({
    key: Buffer.concat([pkcs8Prefix, Buffer.from(seed)]),
    format: "der",
    type: "pkcs8",
  });
  return new Uint8Array(crypto.sign(null, Buffer.from(msg), privKey));
}

function buildEligibilityCertAccountJson({ ammProgramId, poolAddress, writer }) {
  const [certPda, bump] = PublicKey.findProgramAddressSync(
    [Buffer.from("eligibility_cert"), ammProgramId.toBuffer(), poolAddress.toBuffer()],
    SCANNER_PROGRAM_ID,
  );
  const disc = crypto
    .createHash("sha256")
    .update("account:EligibilityCert")
    .digest()
    .subarray(0, 8);
  const buf = Buffer.alloc(202);
  let o = 0;
  disc.copy(buf, o);
  o += 8;
  ammProgramId.toBuffer().copy(buf, o);
  o += 32;
  poolAddress.toBuffer().copy(buf, o);
  o += 32;
  writer.toBuffer().copy(buf, o);
  o += 32;
  buf.writeBigUInt64LE(0n, o);
  o += 8; // anchor_epoch
  buf.writeBigUInt64LE(2n, o);
  o += 8; // cert_epoch
  buf.writeBigInt64LE(1n, o);
  o += 8; // issued_at
  buf.writeBigInt64LE(9_000_000_000n, o);
  o += 8; // expires_at (far future)
  buf.writeUInt8(0x3f, o);
  o += 1; // criteria_bitmap = ALL_CRITERIA_MASK
  buf.writeBigUInt64LE(1n, o);
  o += 8; // reissue_generation
  buf.writeUInt8(bump, o);
  o += 1; // bump
  // remaining 56 bytes are _reserved zeros

  return {
    pubkey: certPda,
    json: {
      pubkey: certPda.toBase58(),
      account: {
        lamports: 10_000_000,
        data: [buf.toString("base64"), "base64"],
        owner: SCANNER_PROGRAM_ID.toBase58(),
        executable: false,
        rentEpoch: 0,
      },
    },
  };
}

function buildDummyPoolAccountJson({ ammProgramId, poolAddress }) {
  const buf = Buffer.alloc(64);
  return {
    pubkey: poolAddress,
    json: {
      pubkey: poolAddress.toBase58(),
      account: {
        lamports: 10_000_000,
        data: [buf.toString("base64"), "base64"],
        owner: ammProgramId.toBase58(),
        executable: false,
        rentEpoch: 0,
      },
    },
  };
}

async function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

async function waitForHealth(url, timeoutMs = 60_000, logPath = null) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(url, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "getHealth" }),
      });
      const j = await res.json();
      if (j.result === "ok") return;
    } catch {
      // retry
    }
    await sleep(400);
  }
  let tail = "";
  if (logPath && fs.existsSync(logPath)) {
    tail = "\n--- validator log tail ---\n" + fs.readFileSync(logPath, "utf8").slice(-2000);
  }
  throw new Error(`Validator at ${url} did not become healthy within ${timeoutMs}ms${tail}`);
}

async function readClock(conn) {
  const info = await conn.getAccountInfo(SYSVAR_CLOCK, "processed");
  if (!info) throw new Error("Clock sysvar missing");
  const d = Buffer.from(info.data);
  const slot = Number(d.readBigUInt64LE(0));
  const epoch = Number(d.readBigUInt64LE(16));
  const unixTimestamp = Number(d.readBigInt64LE(32));
  return { slot, epoch, unixTimestamp };
}

async function readLatestSlotHash(conn) {
  const info = await conn.getAccountInfo(SYSVAR_SLOT_HASHES, "processed");
  if (!info) throw new Error("SlotHashes sysvar missing");
  const d = Buffer.from(info.data);
  const count = Number(d.readBigUInt64LE(0));
  if (count === 0) throw new Error("SlotHashes sysvar is empty");
  const slot = Number(d.readBigUInt64LE(8));
  const hash = new Uint8Array(d.subarray(16, 48));
  return { slot, hash };
}

function startValidator(args, logPath) {
  const out = fs.openSync(logPath, "w");
  const child = spawn(VALIDATOR_BIN, args, {
    stdio: ["ignore", out, out],
  });
  return child;
}

async function stopValidator(child) {
  if (!child || child.exitCode !== null) return;
  child.kill("SIGTERM");
  for (let i = 0; i < 40; i++) {
    if (child.exitCode !== null) return;
    await sleep(250);
  }
  child.kill("SIGKILL");
}

function parseCustomErrorCode(err) {
  const text = JSON.stringify(err?.logs || err?.transactionLogs || err?.message || err);
  const m = text.match(/custom program error:\s*0x([0-9a-fA-F]+)/i);
  if (m) return parseInt(m[1], 16);
  const m2 = text.match(/"Custom":(\d+)/);
  if (m2) return parseInt(m2[1], 10);
  return null;
}

async function sendConfirmed(conn, tx, signers) {
  const { blockhash } = await conn.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = signers[0].publicKey;
  await tx.sign(...signers);
  const sig = await conn.sendRawTransaction(await tx.serialize(), {
    skipPreflight: false,
    preflightCommitment: "confirmed",
  });
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    const res = await conn.getSignatureStatuses([sig]);
    const st = res?.value?.[0];
    if (st?.err) {
      throw new Error(`Tx ${sig} failed: ${JSON.stringify(st.err)}`);
    }
    if (st && (st.confirmationStatus === "confirmed" || st.confirmationStatus === "finalized")) {
      return sig;
    }
    await sleep(250);
  }
  throw new Error(`Tx ${sig} did not confirm within 30s`);
}

async function waitForSnapshot(conn, ledgerDir, sigs, timeoutMs = 90_000) {
  const deadline = Date.now() + timeoutMs;
  let minSlot = 0;
  while (Date.now() < deadline) {
    const res = await conn.getSignatureStatuses(sigs);
    const vals = res?.value || [];
    if (
      vals.length === sigs.length &&
      vals.every((st) => st && st.confirmationStatus === "finalized")
    ) {
      minSlot = Math.max(...vals.map((st) => Number(st.slot || 0)));
      break;
    }
    await sleep(300);
  }
  if (minSlot === 0) {
    throw new Error(`Signatures ${sigs.join(",")} did not finalize within ${timeoutMs}ms`);
  }
  while (Date.now() < deadline) {
    const files = fs.readdirSync(ledgerDir);
    for (const f of files) {
      const m = f.match(/^(?:incremental-)?snapshot-(?:\d+-)?(\d+)-/);
      if (m && Number(m[1]) >= minSlot) {
        await sleep(500);
        return Number(m[1]);
      }
    }
    await sleep(400);
  }
  throw new Error(`No ledger snapshot >= slot ${minSlot} written within ${timeoutMs}ms`);
}

async function sendExpectError(conn, tx, signers, expectedCode, label) {
  const { blockhash } = await conn.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = signers[0].publicKey;
  await tx.sign(...signers);
  const sim = await conn.simulateTransaction(tx);
  const code = parseCustomErrorCode({ logs: sim.value.logs, err: sim.value.err });
  if (code !== expectedCode) {
    throw new Error(
      `${label}: expected custom error ${expectedCode}, got ${code}. err=${JSON.stringify(
        sim.value.err,
      )} logs=${JSON.stringify(sim.value.logs)}`,
    );
  }
  return { customCode: code, logs: sim.value.logs || [] };
}

async function main() {
  // 1. Verify pinned 3.0.10/v0 ELFs
  const scannerSha = sha256File(SCANNER_SO);
  const vaultSha = sha256File(VAULT_SO);
  if (scannerSha !== EXPECTED_SCANNER_SHA256) {
    throw new Error(
      `grave_scanner.so SHA-256 mismatch: ${scannerSha} !== ${EXPECTED_SCANNER_SHA256}`,
    );
  }
  if (vaultSha !== EXPECTED_VAULT_SHA256) {
    throw new Error(`grave_vault.so SHA-256 mismatch: ${vaultSha} !== ${EXPECTED_VAULT_SHA256}`);
  }

  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), "gy-oracle003-drill-"));
  const ledgerDir = path.join(workDir, "ledger");

  // 2. Generate governance authority, 6 pairwise-distinct oracle keys, and synthetic pool fixture
  const authority = await Keypair.generate();
  const oldActivity = await Keypair.generate();
  const oldLaunchPrice = await Keypair.generate();
  const oldSnapshot = await Keypair.generate();
  const newActivity = await Keypair.generate();
  const newLaunchPrice = await Keypair.generate();
  const newSnapshot = await Keypair.generate();

  const allOraclePubkeys = [
    oldActivity,
    oldLaunchPrice,
    oldSnapshot,
    newActivity,
    newLaunchPrice,
    newSnapshot,
  ].map((k) => k.publicKey.toBase58());
  if (new Set(allOraclePubkeys).size !== 6) {
    throw new Error("Oracle keys must be 6 pairwise-distinct pubkeys");
  }

  // Synthetic non-V4 pool owned by SCANNER_PROGRAM_ID (executable) + pre-seeded EligibilityCert
  const dummyPool = (await Keypair.generate()).publicKey;
  const certFixture = buildEligibilityCertAccountJson({
    ammProgramId: SCANNER_PROGRAM_ID,
    poolAddress: dummyPool,
    writer: authority.publicKey,
  });
  const poolFixture = buildDummyPoolAccountJson({
    ammProgramId: SCANNER_PROGRAM_ID,
    poolAddress: dummyPool,
  });
  const certJsonPath = path.join(workDir, "eligibility_cert.json");
  const poolJsonPath = path.join(workDir, "dummy_pool.json");
  fs.writeFileSync(certJsonPath, JSON.stringify(certFixture.json));
  fs.writeFileSync(poolJsonPath, JSON.stringify(poolFixture.json));

  let conn = new Connection(RPC_URL, "confirmed");
  let validator = null;
  const evidence = {
    status: "IN_PROGRESS",
    executedAtUtc: new Date().toISOString(),
    elfDigests: {
      grave_scanner: scannerSha,
      grave_vault: vaultSha,
    },
    programIds: {
      grave_scanner: SCANNER_PROGRAM_ID.toBase58(),
      grave_vault: VAULT_PROGRAM_ID.toBase58(),
    },
    timelockSeconds: TIMELOCK_SECONDS,
    oracles: {
      v1: {
        activity: oldActivity.publicKey.toBase58(),
        launchPrice: oldLaunchPrice.publicKey.toBase58(),
        snapshot: oldSnapshot.publicKey.toBase58(),
      },
      v2: {
        activity: newActivity.publicKey.toBase58(),
        launchPrice: newLaunchPrice.publicKey.toBase58(),
        snapshot: newSnapshot.publicKey.toBase58(),
      },
    },
    stages: {},
  };

  try {
    // ---- BOOT 1 (Genesis) ----
    validator = startValidator(
      [
        "--ledger",
        ledgerDir,
        "--bind-address",
        "127.0.0.1",
        "--rpc-port",
        String(RPC_PORT),
        "--faucet-port",
        String(FAUCET_PORT),
        "--bpf-program",
        SCANNER_PROGRAM_ID.toBase58(),
        SCANNER_SO,
        "--bpf-program",
        VAULT_PROGRAM_ID.toBase58(),
        VAULT_SO,
        "--account",
        certFixture.pubkey.toBase58(),
        certJsonPath,
        "--account",
        poolFixture.pubkey.toBase58(),
        poolJsonPath,
        "--slots-per-epoch",
        "5000000",
        "--ticks-per-slot",
        "48",
        "--reset",
        "--quiet",
      ],
      path.join(workDir, "validator-boot1.log"),
    );
    await waitForHealth(RPC_URL);
    await sleep(1500);

    // Fund authority
    await conn.requestAirdrop(authority.publicKey, 20 * LAMPORTS_PER_SOL);
    for (let i = 0; i < 60; i++) {
      const bal = await conn.getBalance(authority.publicKey, "confirmed");
      if (bal >= 10 * LAMPORTS_PER_SOL) break;
      await sleep(250);
    }

    // Verify pre-seeded cert PDA matches SDK helper
    const derivedCert = eligibilityCertPda(SCANNER_PROGRAM_ID, SCANNER_PROGRAM_ID, dummyPool);
    if (!derivedCert.equals(certFixture.pubkey)) {
      throw new Error("eligibilityCertPda mismatch");
    }

    // ---- STAGE 1: Initialize both programs ----
    const initScannerSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildScannerInitializeIx({
          scannerProgramId: SCANNER_PROGRAM_ID,
          authority: authority.publicKey,
          payer: authority.publicKey,
        }),
      ),
      [authority],
    );
    const initVaultSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildVaultInitializeIx({
          vaultProgramId: VAULT_PROGRAM_ID,
          authority: authority.publicKey,
          payer: authority.publicKey,
        }),
      ),
      [authority],
    );

    const scCfg0 = decodeScannerProtocolConfig(
      (await conn.getAccountInfo(scannerProtocolConfigPda(SCANNER_PROGRAM_ID))).data,
    );
    const vtCfg0 = decodeVaultProtocolConfig(
      (await conn.getAccountInfo(vaultProtocolConfigPda(VAULT_PROGRAM_ID))).data,
    );
    if (
      Number(scCfg0.timelockSeconds) !== TIMELOCK_SECONDS ||
      Number(vtCfg0.timelockSeconds) !== TIMELOCK_SECONDS
    ) {
      throw new Error(
        `Unexpected default timelock: scanner=${scCfg0.timelockSeconds}, vault=${vtCfg0.timelockSeconds}`,
      );
    }
    evidence.stages.initialize = {
      scannerInitSig: initScannerSig,
      vaultInitSig: initVaultSig,
      scannerDefaultTimelock: Number(scCfg0.timelockSeconds),
      vaultDefaultTimelock: Number(vtCfg0.timelockSeconds),
    };

    // ---- STAGE 2: Queue + Cancel round-trip on both programs ----
    const qCancelScSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildScannerQueueConfigUpdateIx({
          scannerProgramId: SCANNER_PROGRAM_ID,
          authority: authority.publicKey,
          params: {
            activityOracle: oldActivity.publicKey,
            launchPriceOracle: oldLaunchPrice.publicKey,
          },
        }),
      ),
      [authority],
    );
    const qCancelVtSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildVaultQueueConfigUpdateIx({
          vaultProgramId: VAULT_PROGRAM_ID,
          authority: authority.publicKey,
          params: { snapshotOracle: oldSnapshot.publicKey },
        }),
      ),
      [authority],
    );
    const cancelScSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildScannerCancelConfigUpdateIx({
          scannerProgramId: SCANNER_PROGRAM_ID,
          authority: authority.publicKey,
        }),
      ),
      [authority],
    );
    const cancelVtSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildVaultCancelConfigUpdateIx({
          vaultProgramId: VAULT_PROGRAM_ID,
          authority: authority.publicKey,
        }),
      ),
      [authority],
    );
    if (
      (await conn.getAccountInfo(scannerPendingConfigUpdatePda(SCANNER_PROGRAM_ID))) !== null ||
      (await conn.getAccountInfo(vaultPendingConfigUpdatePda(VAULT_PROGRAM_ID))) !== null
    ) {
      throw new Error("PendingConfigUpdate PDA was not closed by cancel_config_update");
    }
    evidence.stages.cancelRoundTrip = {
      scannerQueueSig: qCancelScSig,
      scannerCancelSig: cancelScSig,
      vaultQueueSig: qCancelVtSig,
      vaultCancelSig: cancelVtSig,
      pendingPdasClosed: true,
    };

    // Helper for one full Queue -> Early-Reject -> +72h Warp -> Execute cycle
    async function runRotationRound(label, nextKeys, bootIndex) {
      const clockBefore = await readClock(conn);
      const qScSig = await sendConfirmed(
        conn,
        new Transaction().add(
          buildScannerQueueConfigUpdateIx({
            scannerProgramId: SCANNER_PROGRAM_ID,
            authority: authority.publicKey,
            params: {
              activityOracle: nextKeys.activity.publicKey,
              launchPriceOracle: nextKeys.launchPrice.publicKey,
            },
          }),
        ),
        [authority],
      );
      const qVtSig = await sendConfirmed(
        conn,
        new Transaction().add(
          buildVaultQueueConfigUpdateIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            authority: authority.publicKey,
            params: { snapshotOracle: nextKeys.snapshot.publicKey },
          }),
        ),
        [authority],
      );

      // Assert pre-ETA early execute reverts with 6035 / 7014
      const earlySc = await sendExpectError(
        conn,
        new Transaction().add(
          buildScannerExecuteConfigUpdateIx({
            scannerProgramId: SCANNER_PROGRAM_ID,
            authority: authority.publicKey,
          }),
        ),
        [authority],
        6035,
        `${label} scanner early execute`,
      );
      const earlyVt = await sendExpectError(
        conn,
        new Transaction().add(
          buildVaultExecuteConfigUpdateIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            authority: authority.publicKey,
          }),
        ),
        [authority],
        7014,
        `${label} vault early execute`,
      );

      // Wait until queue txs are finalized (rooted) so the ledger snapshot persists across restart
      await waitForSnapshot(conn, ledgerDir, [qScSig, qVtSig]);
      const preWarpClock = await readClock(conn);
      await stopValidator(validator);

      // Warp into a new epoch with >= 900,000 slots past the epoch boundary (~270,000s > 259,200s)
      const warpSlot = preWarpClock.slot + 900_000;
      validator = startValidator(
        [
          "--ledger",
          ledgerDir,
          "--bind-address",
          "127.0.0.1",
          "--rpc-port",
          String(RPC_PORT),
          "--faucet-port",
          String(FAUCET_PORT),
          "--warp-slot",
          String(warpSlot),
        ],
        path.join(workDir, `validator-boot${bootIndex}.log`),
      );
      await waitForHealth(RPC_URL, 60_000, path.join(workDir, `validator-boot${bootIndex}.log`));
      conn = new Connection(RPC_URL, "confirmed");
      await sleep(3000);

      const postWarpClock = await readClock(conn);
      const deltaSec = postWarpClock.unixTimestamp - clockBefore.unixTimestamp;
      if (deltaSec < TIMELOCK_SECONDS) {
        throw new Error(
          `${label}: clock warp delta ${deltaSec}s < required ${TIMELOCK_SECONDS}s (before=${clockBefore.unixTimestamp}, after=${postWarpClock.unixTimestamp})`,
        );
      }

      // Execute cutover
      const execScSig = await sendConfirmed(
        conn,
        new Transaction().add(
          buildScannerExecuteConfigUpdateIx({
            scannerProgramId: SCANNER_PROGRAM_ID,
            authority: authority.publicKey,
          }),
        ),
        [authority],
      );
      const execVtSig = await sendConfirmed(
        conn,
        new Transaction().add(
          buildVaultExecuteConfigUpdateIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            authority: authority.publicKey,
          }),
        ),
        [authority],
      );

      // Verify ProtocolConfig readback & closed PendingConfigUpdate PDAs
      const scCfg = decodeScannerProtocolConfig(
        (await conn.getAccountInfo(scannerProtocolConfigPda(SCANNER_PROGRAM_ID))).data,
      );
      const vtCfg = decodeVaultProtocolConfig(
        (await conn.getAccountInfo(vaultProtocolConfigPda(VAULT_PROGRAM_ID))).data,
      );
      if (
        !scCfg.activityOracle.equals(nextKeys.activity.publicKey) ||
        !scCfg.launchPriceOracle.equals(nextKeys.launchPrice.publicKey) ||
        !vtCfg.snapshotOracle.equals(nextKeys.snapshot.publicKey)
      ) {
        throw new Error(`${label}: ProtocolConfig oracle readback mismatch`);
      }
      if (
        (await conn.getAccountInfo(scannerPendingConfigUpdatePda(SCANNER_PROGRAM_ID))) !== null ||
        (await conn.getAccountInfo(vaultPendingConfigUpdatePda(VAULT_PROGRAM_ID))) !== null
      ) {
        throw new Error(`${label}: PendingConfigUpdate PDA still open after execute`);
      }

      return {
        queueSigs: { scanner: qScSig, vault: qVtSig },
        preEtaRejections: {
          scannerTimelockNotElapsed: earlySc.customCode,
          vaultTimelockNotElapsed: earlyVt.customCode,
        },
        clockWarp: {
          beforeSlot: preWarpClock.slot,
          beforeTs: clockBefore.unixTimestamp,
          afterSlot: postWarpClock.slot,
          afterTs: postWarpClock.unixTimestamp,
          deltaSeconds: deltaSec,
        },
        executeSigs: { scanner: execScSig, vault: execVtSig },
        readbackVerified: {
          activity_oracle: scCfg.activityOracle.toBase58(),
          launch_price_oracle: scCfg.launchPriceOracle.toBase58(),
          snapshot_oracle: vtCfg.snapshotOracle.toBase58(),
        },
        pendingPdasClosed: true,
      };
    }

    // ---- STAGE 3: Round 1 (authority -> v1) ----
    evidence.stages.round1_authority_to_v1 = await runRotationRound(
      "round1(authority->v1)",
      { activity: oldActivity, launchPrice: oldLaunchPrice, snapshot: oldSnapshot },
      2,
    );

    // ---- STAGE 4: Round 2 (v1 -> v2) ----
    evidence.stages.round2_v1_to_v2 = await runRotationRound(
      "round2(v1->v2)",
      { activity: newActivity, launchPrice: newLaunchPrice, snapshot: newSnapshot },
      3,
    );

    // ---- STAGE 5: Post-cutover retired-key rejection & active-key acceptance on-chain ----
    // 5a. GraveScanner::record_launch_price (C2 168B): retired oldLaunchPrice -> 6026, active newLaunchPrice -> OK
    const c2Pool = (await Keypair.generate()).publicKey;
    const c2Base = (await Keypair.generate()).publicKey;
    const c2Quote = new PublicKey("So11111111111111111111111111111111111111112");
    const nowClock = await readClock(conn);
    const launchPriceQ64x64 = 1n << 64n;
    const c2Msg = buildLaunchPriceMessage({
      ammProgramId: SCANNER_PROGRAM_ID,
      poolAddress: c2Pool,
      baseMint: c2Base,
      quoteMint: c2Quote,
      firstSwapSlot: 100,
      firstSwapUnixTs: 1_700_000_000,
      launchPriceQ64x64,
      issuedSlot: nowClock.slot,
    });

    const retiredC2Sig = ed25519Sign(oldLaunchPrice, c2Msg);
    const retiredC2Tx = new Transaction().add(
      buildLaunchPriceEd25519VerifyInstruction({
        signature: retiredC2Sig,
        oraclePublicKey: oldLaunchPrice.publicKey,
        recordInstructionIndex: 1,
      }),
      buildRecordLaunchPriceIx({
        scannerProgramId: SCANNER_PROGRAM_ID,
        ammProgramId: SCANNER_PROGRAM_ID,
        poolAddress: c2Pool,
        baseMint: c2Base,
        quoteMint: c2Quote,
        launchPriceQ64x64,
        msg: c2Msg,
        payer: authority.publicKey,
      }),
    );
    const retiredC2Res = await sendExpectError(
      conn,
      retiredC2Tx,
      [authority],
      6026,
      "retired launch_price_oracle C2",
    );

    const activeC2Sig = ed25519Sign(newLaunchPrice, c2Msg);
    const activeC2TxSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildLaunchPriceEd25519VerifyInstruction({
          signature: activeC2Sig,
          oraclePublicKey: newLaunchPrice.publicKey,
          recordInstructionIndex: 1,
        }),
        buildRecordLaunchPriceIx({
          scannerProgramId: SCANNER_PROGRAM_ID,
          ammProgramId: SCANNER_PROGRAM_ID,
          poolAddress: c2Pool,
          baseMint: c2Base,
          quoteMint: c2Quote,
          launchPriceQ64x64,
          msg: c2Msg,
          payer: authority.publicKey,
        }),
      ),
      [authority],
    );
    const lpPdaInfo = await conn.getAccountInfo(
      launchPricePda(SCANNER_PROGRAM_ID, SCANNER_PROGRAM_ID, c2Pool),
    );
    if (!lpPdaInfo) throw new Error("Active launch_price_oracle did not create LaunchPrice PDA");

    // 5b. GraveVault::salvage_pool (GY_SNAP1 192B): retired oldSnapshot -> 7025, active newSnapshot -> passes 7025 (hits 7017 AmmCpiUnimplemented)
    const mintRent = await conn.getMinimumBalanceForRentExemption(MINT_SIZE);
    const lpMintKp = await Keypair.generate();
    const memecoinMintKp = await Keypair.generate();
    const lpMint = lpMintKp.publicKey;
    const memecoinMint = memecoinMintKp.publicKey;
    const salvorLpAta = getAssociatedTokenAddressSync(lpMint, authority.publicKey);
    const lpSupply = 1_000_000n;
    await sendConfirmed(
      conn,
      new Transaction().add(
        SystemProgram.createAccount({
          fromPubkey: authority.publicKey,
          newAccountPubkey: lpMint,
          space: MINT_SIZE,
          lamports: mintRent,
          programId: TOKEN_PROGRAM_ID,
        }),
        createInitializeMint2Instruction(lpMint, 6, authority.publicKey, null),
        SystemProgram.createAccount({
          fromPubkey: authority.publicKey,
          newAccountPubkey: memecoinMint,
          space: MINT_SIZE,
          lamports: mintRent,
          programId: TOKEN_PROGRAM_ID,
        }),
        createInitializeMint2Instruction(memecoinMint, 6, authority.publicKey, null),
        createAssociatedTokenAccountInstruction(
          authority.publicKey,
          salvorLpAta,
          authority.publicKey,
          lpMint,
        ),
        createMintToInstruction(lpMint, salvorLpAta, authority.publicKey, lpSupply),
      ),
      [authority, lpMintKp, memecoinMintKp],
    );

    const { slot: anchorSlot, hash: anchorSlotHash } = await readLatestSlotHash(conn);
    const merkleRoot = crypto.randomBytes(32);
    const snapMsg = buildSnapshotAttestationMessage({
      ammProgramId: SCANNER_PROGRAM_ID,
      poolAddress: dummyPool,
      lpMint,
      lpSnapshotMerkleRoot: merkleRoot,
      lpTotalSupplyAtSnapshot: lpSupply,
      minLpBurnAmount: 10_000n,
      issuedSlot: anchorSlot,
      slotHash: anchorSlotHash,
    });
    const dummyRemaining13 = Array.from({ length: 13 }, () => ({
      pubkey: authority.publicKey,
      isSigner: false,
      isWritable: false,
    }));

    const salvageIx = buildSalvagePoolIx({
      vaultProgramId: VAULT_PROGRAM_ID,
      scannerProgramId: SCANNER_PROGRAM_ID,
      ammProgramId: SCANNER_PROGRAM_ID,
      poolAddress: dummyPool,
      salvor: authority.publicKey,
      salvorLpTokenAccount: salvorLpAta,
      lpMint,
      memecoinMint,
      lpSnapshotMerkleRoot: merkleRoot,
      lpTotalSupplyAtSnapshot: lpSupply,
      salvorLpAmount: lpSupply,
      minQuoteOutputLamports: 0n,
      snapshotMsg: snapMsg,
      jupiterRouteData: new Uint8Array(0),
      jupiterRouteAccountsLen: 0,
      raydiumV4RemainingAccounts: dummyRemaining13,
      jupiterRouteAccounts: [],
    });

    // Create & populate a v0 Address Lookup Table (matches production salvage_pool tx shape)
    const [createLutIx, lutAddress] = await AddressLookupTableProgram.createLookupTable({
      authority: authority.publicKey,
      payer: authority.publicKey,
      recentSlot: anchorSlot,
    });
    const lutAddresses = Array.from(
      new Map(
        salvageIx.keys.filter((k) => !k.isSigner).map((k) => [k.pubkey.toBase58(), k.pubkey]),
      ).values(),
    );
    const extendLutIx = AddressLookupTableProgram.extendLookupTable({
      payer: authority.publicKey,
      authority: authority.publicKey,
      lookupTable: lutAddress,
      addresses: lutAddresses,
    });
    await sendConfirmed(conn, new Transaction().add(createLutIx, extendLutIx), [authority]);
    await sleep(1200);
    const lutResp = await conn.getAddressLookupTable(lutAddress);
    if (!lutResp.value) throw new Error("Failed to load v0 Address Lookup Table");

    async function simulateSalvageExpectError(oracleKeypair, expectedCode, label) {
      const sig = ed25519Sign(oracleKeypair, snapMsg);
      const ed25519Ix = buildSnapshotEd25519VerifyInstruction({
        signature: sig,
        oraclePublicKey: oracleKeypair.publicKey,
        salvageInstructionIndex: 1,
      });
      const { blockhash } = await conn.getLatestBlockhash("confirmed");
      const msgV0 = new TransactionMessage({
        payerKey: authority.publicKey,
        recentBlockhash: blockhash,
        instructions: [ed25519Ix, salvageIx],
      }).compileToV0Message([lutResp.value]);
      const vtx = new VersionedTransaction(msgV0);
      await vtx.sign([authority]);
      const sim = await conn.simulateTransaction(vtx);
      const code = parseCustomErrorCode({ logs: sim.value.logs, err: sim.value.err });
      if (code !== expectedCode) {
        throw new Error(
          `${label}: expected custom error ${expectedCode}, got ${code}. err=${JSON.stringify(
            sim.value.err,
          )} logs=${JSON.stringify(sim.value.logs)}`,
        );
      }
      return { customCode: code, logs: sim.value.logs || [] };
    }

    const retiredSnapRes = await simulateSalvageExpectError(
      oldSnapshot,
      7025,
      "retired snapshot_oracle GY_SNAP1",
    );
    const activeSnapRes = await simulateSalvageExpectError(
      newSnapshot,
      7017,
      "active snapshot_oracle GY_SNAP1 (passes 7025 -> reaches 7017 AmmCpiUnimplemented)",
    );

    evidence.stages.postCutoverVerification = {
      retiredLaunchPriceOracleRejectedCode: retiredC2Res.customCode,
      activeLaunchPriceOracleAcceptedSig: activeC2TxSig,
      retiredSnapshotOracleRejectedCode: retiredSnapRes.customCode,
      activeSnapshotOraclePassedAuthToCode: activeSnapRes.customCode,
    };

    evidence.status = "PASS";
    console.log(JSON.stringify(evidence, null, 2));
  } finally {
    await stopValidator(validator);
    fs.rmSync(workDir, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error("ORACLE-003 LIVE DRILL FAILED:", err);
  process.exit(1);
});
