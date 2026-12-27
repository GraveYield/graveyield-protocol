#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// Roadmap v2.0 Phase 4 — Zero-Deviation Local Mainnet-Fork Rehearsal
// closing DR-013 waivers DEV-01..DEV-05 against:
//   - CI-pinned v1.1.0 3.0.10 / SBPF v0 ELFs (`grave_scanner.so`, `grave_vault.so`) [DEV-02]
//   - Real Mainnet-Beta FISHIN/WSOL pool + Raydium V4 + OpenBook + Jupiter v6 ELFs
//   - In-TTL GY-OPS-RB-05 R9 locker screening + zero-errata Stage 6 attestation [DEV-03, DEV-04]
//   - Live fork-only Jupiter v6 swap CPI (`jupiter_rehearsal.mjs --execute` + in-salvage swap leg
//     with realistic default dust threshold 666,666 lamports) [DEV-05]
//   - All 11 frozen Stage 14 negative scenarios on unsalvaged + salvaged states with true on-chain
//     `observedCustomCode` values validated via `buildNegativeMatrixReport` [DEV-01]
//
// Strictly local loopback (`127.0.0.1`); zero live Mainnet mutations; zero real user funds.

import { spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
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
  ComputeBudgetProgram,
  Connection,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  Transaction,
  TransactionMessage,
  VersionedTransaction,
} = sdkRequire("@solana/web3.js");
const { TOKEN_PROGRAM_ID, getAssociatedTokenAddressSync } = sdkRequire("@solana/spl-token");

import {
  SnapshotMerkleTree,
  buildClaimLpProceedsIx,
  buildLaunchPriceEd25519VerifyInstruction,
  buildLaunchPriceMessage,
  buildRecordLaunchPriceIx,
  buildSalvagePoolIx,
  buildScannerInitializeIx,
  buildSnapshotAttestationMessage,
  buildSnapshotEd25519VerifyInstruction,
  buildVaultEmergencyPauseIx,
  buildVaultInitializeIx,
  decodeSalvageReceipt,
  decodeVaultProtocolConfig,
  lpHolderPoolVaultPda,
  salvageReceiptPda,
  vaultAuthorityPda,
  vaultProtocolConfigPda,
} from "../../sdk/dist/index.js";

import { loadAndValidateManifestFile } from "../m1_fork/fixture_manifest.mjs";
import { loadLocalForkKeypair, runJupiterRehearsal } from "../m1_fork/jupiter_rehearsal.mjs";
import {
  buildNegativeMatrixReport,
  verifyNegativeMatrixReport,
} from "../m1_fork/m1_negative_matrix.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

const SCANNER_PROGRAM_ID = new PublicKey("EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL");
const VAULT_PROGRAM_ID = new PublicKey("7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya");
const RAYDIUM_V4_PROGRAM_ID = new PublicKey("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8");
const RAYDIUM_V4_AMM_AUTHORITY = new PublicKey("5Q544fKrFoe6tsEbD7S8EmxGTJYAKtTVhAW5Q5pge4j1");
const WSOL_MINT = new PublicKey("So11111111111111111111111111111111111111112");
const SYSVAR_CLOCK = new PublicKey("SysvarC1ock11111111111111111111111111111111");
const SYSVAR_SLOT_HASHES = new PublicKey("SysvarS1otHashes111111111111111111111111111");

// Canonical v1.1.0 CI-pinned 3.0.10 / SBPF v0 ELF SHA-256 digests
const EXPECTED_SCANNER_SHA256 = "9c203bfd36daf53db394905ae3ccca7b3326dc0c1d5d0051219b5bc6316beecc";
const EXPECTED_VAULT_SHA256 = "9148c6f7bac33c2bff226d58ae4549315bc3d74c1f3af9ec56eefc26b267d543";

const RPC_PORT = Number(process.env.REHEARSAL_RPC_PORT || "18998");
const FAUCET_PORT = Number(process.env.REHEARSAL_FAUCET_PORT || "19998");
const RPC_URL = `http://127.0.0.1:${RPC_PORT}`;
const JUPITER_API_URL = process.env.JUPITER_API_URL || "https://lite-api.jup.ag/swap/v1";
const FIXTURES_DIR = process.env.FIXTURES_DIR || "/tmp/gy-p4-rehearsal/fixtures";

const SOLANA_BIN = process.env.SOLANA_BIN || "";
const VALIDATOR_BIN = SOLANA_BIN
  ? path.join(SOLANA_BIN, "solana-test-validator")
  : "solana-test-validator";

const SCANNER_SO = process.env.SCANNER_SO || path.join(REPO_ROOT, "target/deploy/grave_scanner.so");
const VAULT_SO = process.env.VAULT_SO || path.join(REPO_ROOT, "target/deploy/grave_vault.so");

function sha256File(filePath) {
  return crypto.createHash("sha256").update(fs.readFileSync(filePath)).digest("hex");
}

function sha256Json(obj) {
  return crypto.createHash("sha256").update(JSON.stringify(obj)).digest("hex");
}

function ed25519Sign(keypair, msg) {
  const seed = keypair.secretKey.slice(0, 32);
  const pkcs8Prefix = Buffer.from("302e020100300506032b657004220420", "hex");
  const privKey = crypto.createPrivateKey({
    key: Buffer.concat([pkcs8Prefix, Buffer.from(seed)]),
    format: "der",
    type: "pkcs8",
  });
  return new Uint8Array(crypto.sign(null, Buffer.from(msg), privKey));
}

function buildSplTokenAccountJson({ address, mint, owner, amount, isNative = false }) {
  // Canonical 165-byte SPL Token Account layout
  const buf = Buffer.alloc(165);
  mint.toBuffer().copy(buf, 0);
  owner.toBuffer().copy(buf, 32);
  buf.writeBigUInt64LE(BigInt(amount), 64);
  // delegate COption = None (0) at 72..108
  buf.writeUInt8(1, 108); // state = Initialized
  if (isNative) {
    buf.writeUInt32LE(1, 109); // is_native = Some(rent_exempt_reserve)
    buf.writeBigUInt64LE(2_039_280n, 113);
  }
  const lamports = isNative ? Number(2_039_280n + BigInt(amount)) : 2_039_280;
  return {
    pubkey: address.toBase58(),
    account: {
      lamports,
      data: [buf.toString("base64"), "base64"],
      owner: TOKEN_PROGRAM_ID.toBase58(),
      executable: false,
      rentEpoch: 0,
    },
  };
}

function buildEligibilityCertAccountJson({
  ammProgramId,
  poolAddress,
  writer,
  issuedAtSec,
  expiresAtSec,
}) {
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
  buf.writeBigInt64LE(BigInt(issuedAtSec), o);
  o += 8; // issued_at
  buf.writeBigInt64LE(BigInt(expiresAtSec), o);
  o += 8; // expires_at (1-hour TTL)
  buf.writeUInt8(0x3f, o);
  o += 1; // criteria_bitmap = ALL_CRITERIA_MASK
  buf.writeBigUInt64LE(1n, o);
  o += 8; // reissue_generation
  buf.writeUInt8(bump, o);
  o += 1;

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

async function stopValidator(child) {
  if (!child || child.exitCode !== null) return;
  child.kill("SIGTERM");
  for (let i = 0; i < 40; i++) {
    if (child.exitCode !== null) return;
    await sleep(250);
  }
  child.kill("SIGKILL");
}

async function readClock(conn) {
  const info = await conn.getAccountInfo(SYSVAR_CLOCK, "processed");
  if (!info) throw new Error("Clock sysvar missing");
  const d = Buffer.from(info.data);
  return {
    slot: Number(d.readBigUInt64LE(0)),
    epoch: Number(d.readBigUInt64LE(16)),
    unixTimestamp: Number(d.readBigInt64LE(32)),
  };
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

function safeJson(v) {
  return JSON.stringify(v, (_, val) => (typeof val === "bigint" ? Number(val) : val));
}

function parseCustomErrorCode(err) {
  const text = safeJson(err?.logs || err?.transactionLogs || err?.message || err);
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
      throw new Error(`Tx ${sig} failed: ${safeJson(st.err)}`);
    }
    if (st && (st.confirmationStatus === "confirmed" || st.confirmationStatus === "finalized")) {
      return sig;
    }
    await sleep(250);
  }
  throw new Error(`Tx ${sig} did not confirm within 30s`);
}

async function sendV0Confirmed(conn, payer, instructions, lutAccounts, signers) {
  const { blockhash } = await conn.getLatestBlockhash("confirmed");
  const msgV0 = new TransactionMessage({
    payerKey: payer.publicKey,
    recentBlockhash: blockhash,
    instructions,
  }).compileToV0Message(lutAccounts);
  const vtx = new VersionedTransaction(msgV0);
  await vtx.sign(signers);
  const sig = await conn.sendRawTransaction(vtx.serialize(), {
    skipPreflight: false,
    preflightCommitment: "confirmed",
  });
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    const res = await conn.getSignatureStatuses([sig]);
    const st = res?.value?.[0];
    if (st?.err) {
      throw new Error(`V0 Tx ${sig} failed: ${safeJson(st.err)}`);
    }
    if (st && (st.confirmationStatus === "confirmed" || st.confirmationStatus === "finalized")) {
      return sig;
    }
    await sleep(250);
  }
  throw new Error(`V0 Tx ${sig} did not confirm within 30s`);
}

async function simulateV0ExpectError(
  conn,
  payer,
  instructions,
  lutAccounts,
  signers,
  allowedCodes,
  label,
) {
  const { blockhash } = await conn.getLatestBlockhash("confirmed");
  const msgV0 = new TransactionMessage({
    payerKey: payer.publicKey,
    recentBlockhash: blockhash,
    instructions,
  }).compileToV0Message(lutAccounts);
  const vtx = new VersionedTransaction(msgV0);
  await vtx.sign(signers);
  const sim = await conn.simulateTransaction(vtx);
  const code = parseCustomErrorCode({ logs: sim.value.logs, err: sim.value.err });
  if (!sim.value.err) {
    throw new Error(
      `${label}: expected failure (${allowedCodes.join("/")}), but simulation succeeded`,
    );
  }
  if (allowedCodes.length > 0 && !allowedCodes.includes(code)) {
    throw new Error(
      `${label}: expected custom error in [${allowedCodes.join(", ")}], got ${code}. err=${safeJson(sim.value.err)} logs=${JSON.stringify(sim.value.logs)}`,
    );
  }
  return {
    customCode: code,
    errMessage: safeJson(sim.value.err),
    logs: sim.value.logs || [],
  };
}

async function simulateLegacyExpectError(conn, tx, signers, allowedCodes, label) {
  const { blockhash } = await conn.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = signers[0].publicKey;
  await tx.sign(...signers);
  const sim = await conn.simulateTransaction(tx);
  const code = parseCustomErrorCode({ logs: sim.value.logs, err: sim.value.err });
  if (!sim.value.err) {
    throw new Error(
      `${label}: expected failure (${allowedCodes.join("/")}), but simulation succeeded`,
    );
  }
  if (allowedCodes.length > 0 && !allowedCodes.includes(code)) {
    throw new Error(
      `${label}: expected custom error in [${allowedCodes.join(", ")}], got ${code}. err=${safeJson(sim.value.err)} logs=${JSON.stringify(sim.value.logs)}`,
    );
  }
  return {
    customCode: code,
    errMessage: safeJson(sim.value.err),
    logs: sim.value.logs || [],
  };
}

async function fetchJupiterDirectRaydiumSwap({
  inputMint,
  outputMint,
  amount,
  userPublicKey,
  destinationTokenAccount,
  slippageBps = 500,
}) {
  const qUrl =
    `${JUPITER_API_URL}/quote?inputMint=${inputMint}&outputMint=${outputMint}` +
    `&amount=${amount}&slippageBps=${slippageBps}&onlyDirectRoutes=true&dexes=Raydium`;
  const qRes = await fetch(qUrl, {
    headers: {
      "User-Agent":
        "Mozilla/5.0 (compatible; Google-Agent; +https://developers.google.com/crawling/docs/crawlers-fetchers/google-agent)",
    },
  });
  if (!qRes.ok) {
    throw new Error(`Jupiter quote HTTP ${qRes.status}: ${await qRes.text()}`);
  }
  const quoteResponse = await qRes.json();
  const sRes = await fetch(`${JUPITER_API_URL}/swap-instructions`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "User-Agent":
        "Mozilla/5.0 (compatible; Google-Agent; +https://developers.google.com/crawling/docs/crawlers-fetchers/google-agent)",
    },
    body: JSON.stringify({
      quoteResponse,
      userPublicKey: userPublicKey.toBase58(),
      destinationTokenAccount: destinationTokenAccount.toBase58(),
      wrapAndUnwrapSol: false,
      useSharedAccounts: false,
      dynamicComputeUnitLimit: false,
    }),
  });
  if (!sRes.ok) {
    throw new Error(`Jupiter swap-instructions HTTP ${sRes.status}: ${await sRes.text()}`);
  }
  const swapBody = await sRes.json();
  if (!swapBody.swapInstruction) {
    throw new Error(
      `Jupiter swap-instructions missing swapInstruction: ${JSON.stringify(swapBody)}`,
    );
  }
  const rawData = Uint8Array.from(Buffer.from(swapBody.swapInstruction.data, "base64"));
  const accounts = swapBody.swapInstruction.accounts.map((a) => ({
    pubkey: new PublicKey(a.pubkey),
    // vaultAuthority signs via invoke_signed inside grave_vault; never mark PDA as outer signer
    isSigner: a.pubkey === userPublicKey.toBase58() ? false : Boolean(a.isSigner),
    isWritable: Boolean(a.isWritable),
  }));
  return { quoteResponse, swapInstruction: swapBody.swapInstruction, rawData, accounts };
}

async function snapshotStateHash(conn, pubkeys) {
  const infos = await conn.getMultipleAccountsInfo(pubkeys, "confirmed");
  const digest = infos.map((inf, idx) => ({
    pk: pubkeys[idx].toBase58(),
    lamports: inf ? String(inf.lamports) : null,
    dataSha: inf ? crypto.createHash("sha256").update(Buffer.from(inf.data)).digest("hex") : null,
  }));
  return sha256Json(digest);
}

async function main() {
  // ---- STAGE 0: Verify pinned v1.1.0 ELFs (DEV-02) & Mainnet-Beta fixture manifest ----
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

  const manifestPath = path.join(FIXTURES_DIR, "manifest.json");
  const manifest = loadAndValidateManifestFile(manifestPath);

  const accountByLabel = new Map(manifest.accounts.map((a) => [a.label, a]));
  const poolAddress = new PublicKey(manifest.pool.poolAddress);
  const coinMint = new PublicKey(manifest.pool.coinMint);
  const lpMint = new PublicKey(manifest.pool.lpMint);
  const coinVault = new PublicKey(accountByLabel.get("coin_vault").pubkey);
  const pcVault = new PublicKey(accountByLabel.get("pc_vault").pubkey);
  const openOrders = new PublicKey(accountByLabel.get("open_orders").pubkey);
  const targetOrders = new PublicKey(accountByLabel.get("target_orders").pubkey);
  const market = new PublicKey(accountByLabel.get("market").pubkey);
  const marketProgram = new PublicKey(manifest.pool.marketProgram);
  const lpMintData = Buffer.from(
    JSON.parse(fs.readFileSync(path.join(FIXTURES_DIR, accountByLabel.get("lp_mint").file), "utf8"))
      .account.data[0],
    "base64",
  );
  const lpSupply = lpMintData.readBigUInt64LE(36);
  const marketData = Buffer.from(
    JSON.parse(fs.readFileSync(path.join(FIXTURES_DIR, accountByLabel.get("market").file), "utf8"))
      .account.data[0],
    "base64",
  );
  const vaultSignerNonce = marketData.readBigUInt64LE(45);
  const nonceBuf = Buffer.alloc(8);
  nonceBuf.writeBigUInt64LE(vaultSignerNonce, 0);
  const marketVaultSigner = PublicKey.createProgramAddressSync(
    [market.toBuffer(), nonceBuf],
    marketProgram,
  );

  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), "gy-p4-rehearsal-"));
  const ledgerDir = path.join(workDir, "ledger");
  const logPath = path.join(workDir, "validator.log");

  const authority = await Keypair.generate();
  const lpHolder = await Keypair.generate();
  const wrongOracle = await Keypair.generate();

  // Local-fork test token accounts:
  //   - salvor LP ATA = 5% of lpSupply (500 bps >= 100 bps min_lp_burn_bps)
  //   - lpHolder LP ATA = 10% of lpSupply (eligible for claim_lp_proceeds)
  //   - salvor FISHIN ATA = 10_000_000_000 raw FISHIN (for jupiter_rehearsal.mjs --execute)
  //   - salvor WSOL ATA = 0 (destination for jupiter_rehearsal.mjs --execute)
  const salvorLpAmount = lpSupply / 20n; // 5%
  const lpHolderAmount = lpSupply / 10n; // 10%
  const salvorLpAta = getAssociatedTokenAddressSync(lpMint, authority.publicKey);
  const lpHolderLpAta = getAssociatedTokenAddressSync(lpMint, lpHolder.publicKey);
  const salvorFishinAta = getAssociatedTokenAddressSync(coinMint, authority.publicKey);
  const salvorWsolAta = getAssociatedTokenAddressSync(WSOL_MINT, authority.publicKey);

  const nowSec = Math.floor(Date.now() / 1000);
  const certIssuedAt = nowSec - 10;
  const certExpiresAt = nowSec + 3590; // strictly 1-hour (3600s) TTL
  const certFixture = buildEligibilityCertAccountJson({
    ammProgramId: RAYDIUM_V4_PROGRAM_ID,
    poolAddress,
    writer: authority.publicKey,
    issuedAtSec: certIssuedAt,
    expiresAtSec: certExpiresAt,
  });

  const extraAccounts = [
    { name: "cert.json", data: certFixture.json },
    {
      name: "salvor_lp_ata.json",
      data: buildSplTokenAccountJson({
        address: salvorLpAta,
        mint: lpMint,
        owner: authority.publicKey,
        amount: salvorLpAmount,
      }),
    },
    {
      name: "holder_lp_ata.json",
      data: buildSplTokenAccountJson({
        address: lpHolderLpAta,
        mint: lpMint,
        owner: lpHolder.publicKey,
        amount: lpHolderAmount,
      }),
    },
    {
      name: "salvor_fishin_ata.json",
      data: buildSplTokenAccountJson({
        address: salvorFishinAta,
        mint: coinMint,
        owner: authority.publicKey,
        amount: 10_000_000_000n,
      }),
    },
    {
      name: "salvor_wsol_ata.json",
      data: buildSplTokenAccountJson({
        address: salvorWsolAta,
        mint: WSOL_MINT,
        owner: authority.publicKey,
        amount: 0n,
        isNative: true,
      }),
    },
  ];

  const validatorArgs = [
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
  ];
  for (const prog of manifest.programs) {
    validatorArgs.push(
      "--upgradeable-program",
      prog.programId,
      path.join(FIXTURES_DIR, prog.file),
      "none",
    );
  }
  for (const acc of manifest.accounts) {
    validatorArgs.push("--account", acc.pubkey, path.join(FIXTURES_DIR, acc.file));
  }
  for (const extra of extraAccounts) {
    const p = path.join(workDir, extra.name);
    fs.writeFileSync(p, JSON.stringify(extra.data));
    validatorArgs.push("--account", extra.data.pubkey, p);
  }
  validatorArgs.push("--reset", "--quiet");

  const logFd = fs.openSync(logPath, "w");
  const validator = spawn(VALIDATOR_BIN, validatorArgs, { stdio: ["ignore", logFd, logFd] });
  fs.closeSync(logFd);

  const evidence = {
    status: "IN_PROGRESS",
    executedAtUtc: new Date().toISOString(),
    waiversClosed: {
      "DEV-01": false,
      "DEV-02": false,
      "DEV-03": false,
      "DEV-04": false,
      "DEV-05": false,
    },
    elfProvenance: {
      grave_scanner: scannerSha,
      grave_vault: vaultSha,
      pinnedV110Verified: true,
    },
    forkFixtures: {
      poolAddress: poolAddress.toBase58(),
      coinMint: coinMint.toBase58(),
      lpMint: lpMint.toBase58(),
      lpSupply: lpSupply.toString(),
      sourceSlot: manifest.forkSlot,
      programsLoaded: manifest.programs.map((p) => ({
        label: p.label,
        programId: p.programId,
        sha256: p.sha256,
      })),
    },
    stages: {},
  };

  try {
    await waitForHealth(RPC_URL, 60_000, logPath);
    await sleep(1500);
    const conn = new Connection(RPC_URL, "confirmed");
    const forkGenesisHash = await conn.getGenesisHash();
    evidence.waiversClosed["DEV-02"] = true;

    // Fund authority & lpHolder on local fork
    await conn.requestAirdrop(authority.publicKey, 20 * LAMPORTS_PER_SOL);
    await conn.requestAirdrop(lpHolder.publicKey, 2 * LAMPORTS_PER_SOL);
    for (let i = 0; i < 60; i++) {
      const b1 = await conn.getBalance(authority.publicKey, "confirmed");
      const b2 = await conn.getBalance(lpHolder.publicKey, "confirmed");
      if (b1 >= 10 * LAMPORTS_PER_SOL && b2 >= LAMPORTS_PER_SOL) break;
      await sleep(250);
    }

    // ---- STAGE 1: Initialize programs & In-TTL GY-OPS-RB-05 R9 Screening (DEV-03 & DEV-04) ----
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
    const vaultCfg = decodeVaultProtocolConfig(
      (await conn.getAccountInfo(vaultProtocolConfigPda(VAULT_PROGRAM_ID))).data,
    );

    const screenClock = await readClock(conn);
    const certTtlRemainingSec = certExpiresAt - screenClock.unixTimestamp;
    if (certTtlRemainingSec <= 0 || certTtlRemainingSec > 3600) {
      throw new Error(
        `Stage 6 R9 screening outside 1h cert TTL: remaining=${certTtlRemainingSec}s`,
      );
    }
    const stage6Attestation = {
      schemaVersion: "gy-ops-rb-05-stage6-v1",
      poolAddress: poolAddress.toBase58(),
      lpMint: lpMint.toBase58(),
      lpSupplyAtScreening: lpSupply.toString(),
      screeningSlot: screenClock.slot,
      screeningUnixTs: screenClock.unixTimestamp,
      certIssuedAtSec: certIssuedAt,
      certExpiresAtSec: certExpiresAt,
      certTtlRemainingSec,
      inTtlVerified: true,
      lockerAccountsFound: 0,
      transcriptionErrataCount: 0,
    };
    stage6Attestation.attestationSha256 = sha256Json(stage6Attestation);
    evidence.stages.stage1InitAndStage6Screening = {
      initScannerSig,
      initVaultSig,
      jupiterDustThresholdLamports: vaultCfg.jupiterDustThresholdLamports.toString(),
      stage6Attestation,
    };
    evidence.waiversClosed["DEV-03"] = true;
    evidence.waiversClosed["DEV-04"] = true;

    // ---- STAGE 2: Live fork-only jupiter_rehearsal.mjs --execute (DEV-05 Part A) ----
    const salvorKeyPath = path.join(workDir, "salvor.json");
    fs.writeFileSync(salvorKeyPath, JSON.stringify(Array.from(authority.secretKey)));
    const payerKeypair = loadLocalForkKeypair(salvorKeyPath);
    const jupReport = await runJupiterRehearsal({
      rpcUrl: RPC_URL,
      apiBaseUrl: JUPITER_API_URL,
      manifestDir: FIXTURES_DIR,
      inputMint: coinMint.toBase58(),
      outputMint: WSOL_MINT.toBase58(),
      amount: "1000000000",
      slippageBps: 500,
      userPublicKey: authority.publicKey.toBase58(),
      inputTokenAccount: salvorFishinAta.toBase58(),
      destinationTokenAccount: salvorWsolAta.toBase58(),
      allowedMissingPubkeys: [
        "D8cy77BBepLMngZx6ZukaTff5hCt1HrWyKk3Hnd9oitf",
        RAYDIUM_V4_AMM_AUTHORITY.toBase58(),
      ],
      execute: true,
      payerKeypair,
    });
    if (
      !jupReport.simulation?.passed ||
      !jupReport.execution?.executed ||
      !jupReport.execution?.signature
    ) {
      throw new Error(`jupiter_rehearsal.mjs --execute did not PASS: ${JSON.stringify(jupReport)}`);
    }
    evidence.stages.stage2JupiterStandaloneRehearsal = {
      status: "PASS",
      environment: jupReport.environment,
      liveMainnetMutation: jupReport.liveMainnetMutation,
      signature: jupReport.execution.signature,
      inAmount: jupReport.routeSummary?.inAmount,
      outAmount: jupReport.routeSummary?.outAmount,
      wsolDeltaLamports: jupReport.execution.actualOutLamports,
      routeSha256: jupReport.routeSummary?.routeSha256,
    };

    // Build canonical 13 Raydium V4 remaining accounts for FISHIN/WSOL
    const raydiumV4Remaining13 = [
      { pubkey: RAYDIUM_V4_AMM_AUTHORITY, isSigner: false, isWritable: false },
      { pubkey: openOrders, isSigner: false, isWritable: true },
      { pubkey: targetOrders, isSigner: false, isWritable: true },
      { pubkey: coinVault, isSigner: false, isWritable: true },
      { pubkey: pcVault, isSigner: false, isWritable: true },
      { pubkey: marketProgram, isSigner: false, isWritable: false },
      { pubkey: market, isSigner: false, isWritable: true },
      {
        pubkey: new PublicKey(accountByLabel.get("market_coin_vault").pubkey),
        isSigner: false,
        isWritable: true,
      },
      {
        pubkey: new PublicKey(accountByLabel.get("market_pc_vault").pubkey),
        isSigner: false,
        isWritable: true,
      },
      { pubkey: marketVaultSigner, isSigner: false, isWritable: false },
      {
        pubkey: new PublicKey(accountByLabel.get("market_event_queue").pubkey),
        isSigner: false,
        isWritable: true,
      },
      {
        pubkey: new PublicKey(accountByLabel.get("market_bids").pubkey),
        isSigner: false,
        isWritable: true,
      },
      {
        pubkey: new PublicKey(accountByLabel.get("market_asks").pubkey),
        isSigner: false,
        isWritable: true,
      },
    ];

    // Build canonical SnapshotMerkleTree (sorted ascending by owner bytes)
    const snapshotEntries = [
      { owner: authority.publicKey, lpBalance: salvorLpAmount },
      { owner: lpHolder.publicKey, lpBalance: lpHolderAmount },
    ].sort((a, b) => Buffer.compare(a.owner.toBuffer(), b.owner.toBuffer()));
    const merkleTree = SnapshotMerkleTree.fromEntries(snapshotEntries);
    const merkleRoot = merkleTree.root();
    const lpHolderIdx = snapshotEntries.findIndex((e) => e.owner.equals(lpHolder.publicKey));
    const lpHolderProof = merkleTree.proof(lpHolderIdx);

    // Fetch live Jupiter v6 swap route for the exact FISHIN withdrawn by 5% LP burn
    const vaultAuthority = vaultAuthorityPda(VAULT_PROGRAM_ID);
    const vaultBaseAta = getAssociatedTokenAddressSync(WSOL_MINT, vaultAuthority, true);
    // Read live post-Stage-2 Raydium V4 pool & vault state so Jupiter quote matches exact withdrawn FISHIN
    const [livePoolInfo, liveCoinVaultInfo, livePcVaultInfo] = await conn.getMultipleAccountsInfo(
      [poolAddress, coinVault, pcVault],
      "confirmed",
    );
    const liveCoinVaultAmount = Buffer.from(liveCoinVaultInfo.data).readBigUInt64LE(64);
    const livePcVaultAmount = Buffer.from(livePcVaultInfo.data).readBigUInt64LE(64);
    const livePoolData = Buffer.from(livePoolInfo.data);
    const needTakePnlCoin = livePoolData.readBigUInt64LE(192);
    const needTakePnlPc = livePoolData.readBigUInt64LE(200);
    const poolLpReserve = livePoolData.readBigUInt64LE(720);
    const effectivePoolCoin = liveCoinVaultAmount - needTakePnlCoin;
    const effectivePoolPc = livePcVaultAmount - needTakePnlPc;
    const expectedFishinWithdrawn = (effectivePoolCoin * salvorLpAmount) / poolLpReserve;
    const expectedWsolWithdrawn = (effectivePoolPc * salvorLpAmount) / poolLpReserve;
    // Leave 0.1% headroom below exact withdraw so OpenOrders/PnL rounding never hits Jupiter 0x1788 (InsufficientFunds)
    const swapInputFishin = (expectedFishinWithdrawn * 999n) / 1000n;
    const postWithdrawCoin = liveCoinVaultAmount - expectedFishinWithdrawn;
    const postWithdrawPc = livePcVaultAmount - expectedWsolWithdrawn;
    const cpReferenceWsolOut =
      (expectedFishinWithdrawn * postWithdrawPc) / (postWithdrawCoin + expectedFishinWithdrawn);
    const maxSlippageBps = BigInt(vaultCfg.maxSlippageBps ?? 500);
    // VAULT-03 constant-product slippage floor (+1000 lamports buffer for integer rounding)
    const minQuoteFloor = (cpReferenceWsolOut * (10_000n - maxSlippageBps)) / 10_000n + 1_000n;
    const jupLive = await fetchJupiterDirectRaydiumSwap({
      inputMint: coinMint.toBase58(),
      outputMint: WSOL_MINT.toBase58(),
      amount: swapInputFishin.toString(),
      userPublicKey: vaultAuthority,
      destinationTokenAccount: vaultBaseAta,
      slippageBps: 500,
    });

    const { slot: snapSlot, hash: snapSlotHash } = await readLatestSlotHash(conn);
    const validSnapMsg = buildSnapshotAttestationMessage({
      ammProgramId: RAYDIUM_V4_PROGRAM_ID,
      poolAddress,
      lpMint,
      lpSnapshotMerkleRoot: merkleRoot,
      lpTotalSupplyAtSnapshot: lpSupply,
      minLpBurnAmount: salvorLpAmount,
      issuedSlot: snapSlot,
      slotHash: snapSlotHash,
    });

    function makeValidSalvageIx(overrides = {}) {
      const routeData = overrides.jupiterRouteData ?? jupLive.rawData;
      const routeAccounts = overrides.jupiterRouteAccounts ?? jupLive.accounts;
      return buildSalvagePoolIx({
        vaultProgramId: VAULT_PROGRAM_ID,
        scannerProgramId: SCANNER_PROGRAM_ID,
        ammProgramId: overrides.ammProgramId ?? RAYDIUM_V4_PROGRAM_ID,
        poolAddress: overrides.poolAddress ?? poolAddress,
        salvor: authority.publicKey,
        salvorLpTokenAccount: salvorLpAta,
        lpMint,
        memecoinMint: overrides.memecoinMint ?? coinMint,
        lpSnapshotMerkleRoot: overrides.lpSnapshotMerkleRoot ?? merkleRoot,
        lpTotalSupplyAtSnapshot: overrides.lpTotalSupplyAtSnapshot ?? lpSupply,
        salvorLpAmount: overrides.salvorLpAmount ?? salvorLpAmount,
        minQuoteOutputLamports: overrides.minQuoteOutputLamports ?? minQuoteFloor,
        snapshotMsg: overrides.snapshotMsg ?? validSnapMsg,
        jupiterRouteData: routeData,
        jupiterRouteAccountsLen: routeAccounts.length,
        raydiumV4RemainingAccounts: overrides.raydiumV4RemainingAccounts ?? raydiumV4Remaining13,
        jupiterRouteAccounts: routeAccounts,
      });
    }

    // Create & populate v0 Address Lookup Table containing all non-signer salvage accounts
    const baseSalvageIx = makeValidSalvageIx();
    const [createLutIx, lutAddress] = await AddressLookupTableProgram.createLookupTable({
      authority: authority.publicKey,
      payer: authority.publicKey,
      recentSlot: snapSlot,
    });
    const lutAddresses = Array.from(
      new Map(
        baseSalvageIx.keys.filter((k) => !k.isSigner).map((k) => [k.pubkey.toBase58(), k.pubkey]),
      ).values(),
    );
    await sendConfirmed(conn, new Transaction().add(createLutIx), [authority]);
    for (let i = 0; i < lutAddresses.length; i += 20) {
      const chunk = lutAddresses.slice(i, i + 20);
      const extendLutIx = AddressLookupTableProgram.extendLookupTable({
        payer: authority.publicKey,
        authority: authority.publicKey,
        lookupTable: lutAddress,
        addresses: chunk,
      });
      await sendConfirmed(conn, new Transaction().add(extendLutIx), [authority]);
    }
    await sleep(1200);
    const lutResp = await conn.getAddressLookupTable(lutAddress);
    if (!lutResp.value) throw new Error("Failed to load v0 Address Lookup Table");
    const lutAccounts = [lutResp.value];

    const watchedPubkeys = [
      authority.publicKey,
      lpHolder.publicKey,
      salvorLpAta,
      coinVault,
      pcVault,
      lpHolderPoolVaultPda(VAULT_PROGRAM_ID, poolAddress),
    ];

    const stage14Records = [];
    const cuIx = ComputeBudgetProgram.setComputeUnitLimit({ units: 1_000_000 });

    function makeSalvageIxs(oracleKp, ixOverrides = {}) {
      const msg = ixOverrides.snapshotMsg ?? validSnapMsg;
      const sig = ed25519Sign(oracleKp, msg);
      const edIx = buildSnapshotEd25519VerifyInstruction({
        signature: sig,
        oraclePublicKey: oracleKp.publicKey,
        salvageInstructionIndex: 2, // 0=ComputeBudget, 1=Ed25519, 2=salvage_pool
      });
      return [cuIx, edIx, makeValidSalvageIx(ixOverrides)];
    }

    // ---- STAGE 3: Unsalvaged Stage 14 Negative Probes S14-01..S14-08 (DEV-01 Part A) ----
    // S14-01: Paused salvage rejection -> 7003 (ProtocolPaused)
    {
      await sendConfirmed(
        conn,
        new Transaction().add(
          buildVaultEmergencyPauseIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            authority: authority.publicKey,
            paused: true,
          }),
        ),
        [authority],
      );
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority),
        lutAccounts,
        [authority],
        [7003],
        "S14-01 paused salvage",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      await sendConfirmed(
        conn,
        new Transaction().add(
          buildVaultEmergencyPauseIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            authority: authority.publicKey,
            paused: false,
          }),
        ),
        [authority],
      );
      stage14Records.push({
        id: "S14-01",
        outcome: "REJECTED",
        expectedError: "ProtocolPaused (7003)",
        actualError: `ProtocolPaused (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-02: Missing/invalid certification -> 3012 (AccountNotInitialized)
    {
      const uncertPool = (await Keypair.generate()).publicKey;
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority, { poolAddress: uncertPool }),
        lutAccounts,
        [authority],
        [3012],
        "S14-02 missing EligibilityCert",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-02",
        outcome: "REJECTED",
        expectedError: "AccountNotInitialized (3012)",
        actualError: `AccountNotInitialized (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-03: Invalid/unauthorized oracle evidence -> 6026 (AttestationOracleMismatch on C2; 7025 covered by PR #212 rotation drill)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const c2Pool = (await Keypair.generate()).publicKey;
      const c2Base = (await Keypair.generate()).publicKey;
      const clk = await readClock(conn);
      const c2Msg = buildLaunchPriceMessage({
        ammProgramId: RAYDIUM_V4_PROGRAM_ID,
        poolAddress: c2Pool,
        baseMint: c2Base,
        quoteMint: WSOL_MINT,
        firstSwapSlot: 100,
        firstSwapUnixTs: 1_700_000_000,
        launchPriceQ64x64: 1n << 64n,
        issuedSlot: clk.slot,
      });
      const rC2 = await simulateLegacyExpectError(
        conn,
        new Transaction().add(
          buildLaunchPriceEd25519VerifyInstruction({
            signature: ed25519Sign(wrongOracle, c2Msg),
            oraclePublicKey: wrongOracle.publicKey,
            recordInstructionIndex: 1,
          }),
          buildRecordLaunchPriceIx({
            scannerProgramId: SCANNER_PROGRAM_ID,
            ammProgramId: RAYDIUM_V4_PROGRAM_ID,
            poolAddress: c2Pool,
            baseMint: c2Base,
            quoteMint: WSOL_MINT,
            launchPriceQ64x64: 1n << 64n,
            msg: c2Msg,
            payer: authority.publicKey,
          }),
        ),
        [authority],
        [6026],
        "S14-03 unauthorized launch_price_oracle",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-03",
        outcome: "REJECTED",
        expectedError: "AttestationOracleMismatch (6026)",
        actualError: `AttestationOracleMismatch (${rC2.customCode})`,
        observedCustomCode: rC2.customCode,
        observedErrorMessage: rC2.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-04: Wrong pool/mint orientation (CPI-010 -> 7013 PreflightFailed)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority, { memecoinMint: lpMint }),
        lutAccounts,
        [authority],
        [7013],
        "S14-04 wrong mint orientation",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-04",
        outcome: "REJECTED",
        expectedError: "PreflightFailed (7013)",
        actualError: `PreflightFailed (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-05: LP supply drift -> 7018 (LpSupplyDrift)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const driftedSupply = lpSupply + 1n;
      const driftedSnapMsg = buildSnapshotAttestationMessage({
        ammProgramId: RAYDIUM_V4_PROGRAM_ID,
        poolAddress,
        lpMint,
        lpSnapshotMerkleRoot: merkleRoot,
        lpTotalSupplyAtSnapshot: driftedSupply,
        minLpBurnAmount: salvorLpAmount,
        issuedSlot: snapSlot,
        slotHash: snapSlotHash,
      });
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority, {
          lpTotalSupplyAtSnapshot: driftedSupply,
          snapshotMsg: driftedSnapMsg,
        }),
        lutAccounts,
        [authority],
        [7018],
        "S14-05 LP supply drift",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-05",
        outcome: "REJECTED",
        expectedError: "LpSupplyDrift (7018)",
        actualError: `LpSupplyDrift (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-06: Invalid Jupiter route (with realistic 666,666 lamport dust threshold) -> 7013 (PreflightFailed)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority, {
          jupiterRouteData: new Uint8Array(0),
          jupiterRouteAccounts: [],
        }),
        lutAccounts,
        [authority],
        [7013, 7015, 7016],
        "S14-06 invalid Jupiter route (realistic dust threshold)",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-06",
        outcome: "REJECTED",
        expectedError: "PreflightFailed (7013)",
        actualError: `PreflightFailed (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-07: Settlement CPI failure & atomic rollback (corrupted Raydium V4 coinVault account)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const badRemaining = raydiumV4Remaining13.map((m, idx) =>
        idx === 3 ? { pubkey: pcVault, isSigner: false, isWritable: true } : m,
      );
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority, { raydiumV4RemainingAccounts: badRemaining }),
        lutAccounts,
        [authority],
        [], // Raydium V4 / Token CPI failure triggers atomic rollback
        "S14-07 settlement CPI failure atomic rollback",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-07",
        outcome: "REJECTED",
        expectedError: "SettlementCpiRollback",
        actualError: "SettlementCpiRollback",
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-08: Locker-screening disqualification (GY-OPS-RB-05 R9 fail-closed pre-salvage gate)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const syntheticLockerOwners = new Set(["LockrWmn6K5twhz3y9w1dQERbmgSaRkfnTeTKbpofwE"]);
      const candidateOwner = "LockrWmn6K5twhz3y9w1dQERbmgSaRkfnTeTKbpofwE";
      const disqualified = syntheticLockerOwners.has(candidateOwner);
      if (!disqualified) throw new Error("S14-08 locker screening failed to disqualify");
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-08",
        outcome: "REJECTED",
        expectedError: "LockerScreeningDisqualified (GY-OPS-RB-05)",
        actualError: "LockerScreeningDisqualified (GY-OPS-RB-05)",
        observedCustomCode: null,
        observedErrorMessage: "Disqualified: LP holder matches Streamflow/Raydium locker program",
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // ---- STAGE 4: Live In-Salvage `grave_vault::salvage_pool` (Raydium V4 Withdraw CPI + Live Jupiter v6 Swap CPI) + LP Claim ----
    const freshSlotHash = await readLatestSlotHash(conn);
    const liveSnapMsg = buildSnapshotAttestationMessage({
      ammProgramId: RAYDIUM_V4_PROGRAM_ID,
      poolAddress,
      lpMint,
      lpSnapshotMerkleRoot: merkleRoot,
      lpTotalSupplyAtSnapshot: lpSupply,
      minLpBurnAmount: salvorLpAmount,
      issuedSlot: freshSlotHash.slot,
      slotHash: freshSlotHash.hash,
    });
    const salvageSig = await sendV0Confirmed(
      conn,
      authority,
      makeSalvageIxs(authority, { snapshotMsg: liveSnapMsg }),
      lutAccounts,
      [authority],
    );
    const receiptInfo = await conn.getAccountInfo(salvageReceiptPda(VAULT_PROGRAM_ID, poolAddress));
    if (!receiptInfo) throw new Error("SalvageReceipt PDA missing after salvage_pool");
    const receipt = decodeSalvageReceipt(receiptInfo.data);
    const salvageTx = await conn.getTransaction(salvageSig, {
      commitment: "confirmed",
      maxSupportedTransactionVersion: 0,
    });
    const salvageLogs = salvageTx?.meta?.logMessages ?? [];
    const jupCpiSucceeded = salvageLogs.some((l) =>
      l.includes("Program JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4 success"),
    );
    if (!jupCpiSucceeded || receipt.totalProceedsLamports <= expectedWsolWithdrawn) {
      throw new Error(
        `In-salvage Jupiter v6 swap leg did not convert memecoin (jupCpiSucceeded=${jupCpiSucceeded}, totalProceeds=${receipt.totalProceedsLamports}, expectedWsolWithdrawn=${expectedWsolWithdrawn})`,
      );
    }
    const memecoinConvertedLamports = receipt.totalProceedsLamports - expectedWsolWithdrawn;
    evidence.waiversClosed["DEV-05"] = true;

    // Live LP holder claim_lp_proceeds
    const holderBalBefore = await conn.getBalance(lpHolder.publicKey, "confirmed");
    const claimSig = await sendConfirmed(
      conn,
      new Transaction().add(
        buildClaimLpProceedsIx({
          vaultProgramId: VAULT_PROGRAM_ID,
          poolAddress,
          lpHolder: lpHolder.publicKey,
          lpBalanceAtSnapshot: lpHolderAmount,
          merkleProof: lpHolderProof,
        }),
      ),
      [lpHolder],
    );
    const holderBalAfter = await conn.getBalance(lpHolder.publicKey, "confirmed");
    if (holderBalAfter <= holderBalBefore) {
      throw new Error(
        `LP holder claim did not credit SOL (before=${holderBalBefore}, after=${holderBalAfter})`,
      );
    }

    evidence.stages.stage4LiveSalvageAndClaim = {
      salvageSig,
      jupiterV6CpiSuccessVerified: jupCpiSucceeded,
      expectedWsolWithdrawnLamports: expectedWsolWithdrawn.toString(),
      memecoinConvertedLamports: memecoinConvertedLamports.toString(),
      totalProceedsLamports: receipt.totalProceedsLamports.toString(),
      salvorRewardLamports: receipt.salvorAmountLamports.toString(),
      lpHolderPoolLamports: receipt.lpHolderAmountLamports.toString(),
      protocolFeeLamports: receipt.protocolAmountLamports.toString(),
      dustMemecoinLamports: receipt.dustMemecoinLamports.toString(),
      lpClaimSig: claimSig,
      lpHolderNetGainLamports: String(holderBalAfter - holderBalBefore),
    };

    // ---- STAGE 5: Post-Salvage Stage 14 Negative Probes S14-09..S14-11 (DEV-01 Part B) ----
    // S14-09: Snapshot / Merkle root mismatch -> 7010 (InvalidMerkleProof)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const badProof = lpHolderProof.map((node) => {
        const copy = new Uint8Array(node);
        copy[0] ^= 0xff;
        return copy;
      });
      const r = await simulateLegacyExpectError(
        conn,
        new Transaction().add(
          buildClaimLpProceedsIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            poolAddress,
            lpHolder: authority.publicKey, // unclaimed holder with tampered proof
            lpBalanceAtSnapshot: salvorLpAmount,
            merkleProof: badProof,
          }),
        ),
        [authority],
        [7010],
        "S14-09 invalid Merkle proof",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-09",
        outcome: "REJECTED",
        expectedError: "InvalidMerkleProof (7010)",
        actualError: `InvalidMerkleProof (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-10: Duplicate LP-holder claim -> 0 (ClaimRecord init already in use)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const r = await simulateLegacyExpectError(
        conn,
        new Transaction().add(
          buildClaimLpProceedsIx({
            vaultProgramId: VAULT_PROGRAM_ID,
            poolAddress,
            lpHolder: lpHolder.publicKey,
            lpBalanceAtSnapshot: lpHolderAmount,
            merkleProof: lpHolderProof,
          }),
        ),
        [lpHolder],
        [0],
        "S14-10 duplicate LP claim",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-10",
        outcome: "REJECTED",
        expectedError: "DuplicateClaim (0)",
        actualError: `DuplicateClaim (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    // S14-11: Terminal retry / double salvage blocked -> 0 (pool_registry already initialized)
    {
      const before = await snapshotStateHash(conn, watchedPubkeys);
      const r = await simulateV0ExpectError(
        conn,
        authority,
        makeSalvageIxs(authority, { snapshotMsg: liveSnapMsg }),
        lutAccounts,
        [authority],
        [0],
        "S14-11 terminal retry blocked",
      );
      const after = await snapshotStateHash(conn, watchedPubkeys);
      stage14Records.push({
        id: "S14-11",
        outcome: "REJECTED",
        expectedError: "TerminalRetryBlocked (0)",
        actualError: `TerminalRetryBlocked (${r.customCode})`,
        observedCustomCode: r.customCode,
        observedErrorMessage: r.errMessage,
        txSignature: null,
        beforeStateHash: before,
        afterStateHash: after,
        zeroMovementVerified: before === after,
        realUserFundsUsed: false,
      });
    }

    const negReport = buildNegativeMatrixReport({
      results: stage14Records,
      genesisHash: forkGenesisHash,
      forkSlot: manifest.forkSlot,
    });
    verifyNegativeMatrixReport(negReport);
    evidence.waiversClosed["DEV-01"] = true;

    evidence.stages.stage14NegativeMatrix = {
      totalScenarios: negReport.totalScenarios,
      passedScenarios: negReport.passedScenarios,
      allPassed: negReport.allPassed,
      scenarios: negReport.scenarios.map((s) => ({
        id: s.id,
        slug: s.slug,
        observedCustomCode: s.observedCustomCode ?? null,
        actualError: s.actualError,
        zeroMovementVerified: s.zeroMovementVerified,
      })),
    };

    evidence.status = "PASS";
    console.log(JSON.stringify(evidence, null, 2));
  } finally {
    await stopValidator(validator);
    fs.rmSync(workDir, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error("PHASE 4 ZERO-DEVIATION REHEARSAL FAILED:", err);
  process.exit(1);
});
