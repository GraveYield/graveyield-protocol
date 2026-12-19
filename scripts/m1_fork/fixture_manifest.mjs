#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §1.1, §1.2, §2.1 — Local Mainnet-fork fixture manifest
// validator and `solana-test-validator` argument builder.
//
// Validates:
//   1. Manifest schema v1 and `environment: "local-mainnet-fork"` provenance
//   2. Required Mainnet program ELFs at exact addresses:
//        - Raydium AMM V4 (675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8)
//        - OpenBook / Serum market program (matches pool.marketProgram)
//        - Jupiter v6 (JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4)
//      with ELF magic (\x7fELF) and SHA-256 verification
//   3. D-01 M1 sourcing predicate on the pool account:
//        pc_mint == WSOL && coin_mint != WSOL, cross-checked against raw
//        752-byte Raydium AmmInfo bytes (coin_mint@400, pc_mint@432, lp_mint@464)
//   4. SHA-256 integrity and path-traversal safety for every fixture file
//   5. Clock-integrity compliance (§1.2): `buildValidatorArgs` anchors initial
//      genesis boot (`--reset`) strictly to `manifest.forkSlot`, and emits ZERO
//      resume-time warp or clock-acceleration (`--slots-per-epoch`, `--ticks-per-slot`) flags.

import { createHash } from "node:crypto";
import { readFileSync, statSync } from "node:fs";
import { dirname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

import {
  LOCAL_MAINNET_FORK_CLUSTER,
  MAINNET_JUPITER_V6_PROGRAM_ID,
  MAINNET_RAYDIUM_V4_PROGRAM_ID,
  WSOL_MINT,
  assertNotRetiredProgramId,
} from "./cluster_guard.mjs";

export const M1_FIXTURE_MANIFEST_SCHEMA_VERSION = 1;

/** Authoritative Raydium AMM V4 AmmInfo byte offsets (752-byte layout). */
export const RAYDIUM_AMM_INFO_SIZE = 752;
export const RAYDIUM_AMM_OFFSETS = Object.freeze({
  COIN_VAULT: 336,
  PC_VAULT: 368,
  COIN_MINT: 400,
  PC_MINT: 432,
  LP_MINT: 464,
  OPEN_ORDERS: 496,
  MARKET: 528,
  MARKET_PROGRAM: 560,
  TARGET_ORDERS: 592,
});

const B58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

export function base58Encode(bytes) {
  if (bytes.length === 0) return "";
  const digits = [0];
  for (const byte of bytes) {
    let carry = byte;
    for (let j = 0; j < digits.length; j++) {
      carry += digits[j] << 8;
      digits[j] = carry % 58;
      carry = (carry / 58) | 0;
    }
    while (carry > 0) {
      digits.push(carry % 58);
      carry = (carry / 58) | 0;
    }
  }
  for (let i = 0; bytes[i] === 0 && i < bytes.length - 1; i++) {
    digits.push(0);
  }
  return digits
    .reverse()
    .map((d) => B58_ALPHABET[d])
    .join("");
}

export class FixtureManifestError extends Error {
  constructor(code, message) {
    super(`m1-fixture-manifest(${code}): ${message}`);
    this.name = "FixtureManifestError";
    this.code = code;
  }
}

export function sha256Hex(buf) {
  return createHash("sha256").update(buf).digest("hex");
}

function assertLowercaseSha256(name, value) {
  if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) {
    throw new FixtureManifestError(
      "invalid-sha256",
      `${name} must be a 64-character lowercase hex SHA-256 digest`,
    );
  }
}

function resolveContainedFile(fixturesDir, relFile, label) {
  if (typeof relFile !== "string" || relFile.trim().length === 0) {
    throw new FixtureManifestError("invalid-path", `${label} file path must be non-empty`);
  }
  const base = resolve(fixturesDir);
  const full = resolve(base, relFile);
  const prefix = base.endsWith(sep) ? base : `${base}${sep}`;
  if (full === base || !full.startsWith(prefix)) {
    throw new FixtureManifestError(
      "path-traversal",
      `${label} file "${relFile}" escapes fixtures directory`,
    );
  }
  let st;
  try {
    st = statSync(full);
  } catch {
    throw new FixtureManifestError("missing-file", `${label} file not found: ${relFile}`);
  }
  if (!st.isFile()) {
    throw new FixtureManifestError("not-a-file", `${label} path is not a regular file: ${relFile}`);
  }
  return full;
}

function assertBase58PubkeyString(name, value) {
  if (
    typeof value !== "string" ||
    value.length < 32 ||
    value.length > 44 ||
    !/^[1-9A-HJ-NP-Za-km-z]+$/.test(value)
  ) {
    throw new FixtureManifestError(
      "invalid-pubkey",
      `${name} must be a valid base58 pubkey string, got ${JSON.stringify(value)}`,
    );
  }
  return value;
}

function hasElfMagic(buf) {
  return (
    buf.length >= 4 && buf[0] === 0x7f && buf[1] === 0x45 && buf[2] === 0x4c && buf[3] === 0x46
  );
}

/**
 * Validate a local Mainnet-fork fixture manifest and every referenced file on
 * disk (fail-closed). Returns normalized manifest metadata + resolved paths.
 */
export function validateFixtureManifest(manifest, fixturesDir) {
  if (!manifest || typeof manifest !== "object" || Array.isArray(manifest)) {
    throw new FixtureManifestError("malformed-manifest", "manifest must be a JSON object");
  }
  if (manifest.schemaVersion !== M1_FIXTURE_MANIFEST_SCHEMA_VERSION) {
    throw new FixtureManifestError(
      "unsupported-schema",
      `unsupported schemaVersion ${String(manifest.schemaVersion)} (expected ${M1_FIXTURE_MANIFEST_SCHEMA_VERSION})`,
    );
  }
  if (manifest.environment !== LOCAL_MAINNET_FORK_CLUSTER) {
    throw new FixtureManifestError(
      "invalid-environment",
      `environment must be "${LOCAL_MAINNET_FORK_CLUSTER}", got ${JSON.stringify(manifest.environment)}`,
    );
  }
  if (manifest.sourceCluster !== "mainnet-beta") {
    throw new FixtureManifestError(
      "invalid-source-cluster",
      `sourceCluster must be "mainnet-beta", got ${JSON.stringify(manifest.sourceCluster)}`,
    );
  }
  if (!Number.isSafeInteger(manifest.forkSlot) || manifest.forkSlot <= 0) {
    throw new FixtureManifestError(
      "invalid-fork-slot",
      `forkSlot must be a positive integer, got ${String(manifest.forkSlot)}`,
    );
  }
  if (
    typeof manifest.fetchedAtIso !== "string" ||
    Number.isNaN(Date.parse(manifest.fetchedAtIso))
  ) {
    throw new FixtureManifestError(
      "invalid-fetched-at",
      "fetchedAtIso must be a valid ISO timestamp",
    );
  }

  // ---- Pool & D-01 sourcing predicate
  const pool = manifest.pool;
  if (!pool || typeof pool !== "object") {
    throw new FixtureManifestError("missing-pool", "manifest.pool is required");
  }
  const poolAddress = assertBase58PubkeyString("pool.poolAddress", pool.poolAddress);
  const coinMint = assertBase58PubkeyString("pool.coinMint", pool.coinMint);
  const pcMint = assertBase58PubkeyString("pool.pcMint", pool.pcMint);
  const lpMint = assertBase58PubkeyString("pool.lpMint", pool.lpMint);
  const marketProgram = assertBase58PubkeyString("pool.marketProgram", pool.marketProgram);

  // D-01 exact predicate: pc_mint == WSOL && coin_mint != WSOL
  if (pcMint !== WSOL_MINT || coinMint === WSOL_MINT) {
    throw new FixtureManifestError(
      "d01-sourcing-violation",
      `D-01 requires pcMint == WSOL (${WSOL_MINT}) and coinMint != WSOL; got coinMint=${coinMint} pcMint=${pcMint}`,
    );
  }

  // ---- Programs
  if (!Array.isArray(manifest.programs) || manifest.programs.length < 3) {
    throw new FixtureManifestError(
      "missing-programs",
      "manifest.programs must include raydium_v4, openbook_market_program, and jupiter_v6",
    );
  }

  const seenProgramIds = new Set();
  const seenLabels = new Set();
  const verifiedPrograms = [];

  for (const prog of manifest.programs) {
    if (!prog || typeof prog !== "object") {
      throw new FixtureManifestError("malformed-program", "program entry must be an object");
    }
    const label = typeof prog.label === "string" ? prog.label.trim() : "";
    if (!label) {
      throw new FixtureManifestError("malformed-program", "program.label is required");
    }
    const programId = assertBase58PubkeyString(`programs[${label}].programId`, prog.programId);
    assertNotRetiredProgramId(programId, `programs[${label}].programId`);
    assertLowercaseSha256(`programs[${label}].sha256`, prog.sha256);

    if (seenProgramIds.has(programId)) {
      throw new FixtureManifestError("duplicate-program", `duplicate programId ${programId}`);
    }
    seenProgramIds.add(programId);
    seenLabels.add(label);

    const fullPath = resolveContainedFile(fixturesDir, prog.file, `programs[${label}]`);
    const bytes = readFileSync(fullPath);
    if (!hasElfMagic(bytes)) {
      throw new FixtureManifestError(
        "invalid-elf",
        `programs[${label}] (${prog.file}) does not start with ELF magic 0x7f454c46`,
      );
    }
    const actualSha = sha256Hex(bytes);
    if (actualSha !== prog.sha256) {
      throw new FixtureManifestError(
        "sha256-mismatch",
        `programs[${label}] SHA-256 mismatch: expected ${prog.sha256}, got ${actualSha}`,
      );
    }
    verifiedPrograms.push({ label, programId, file: prog.file, fullPath, sha256: actualSha });
  }

  // Required M1 §1.1 program presence
  const raydiumProg = verifiedPrograms.find((p) => p.label === "raydium_v4");
  if (!raydiumProg || raydiumProg.programId !== MAINNET_RAYDIUM_V4_PROGRAM_ID) {
    throw new FixtureManifestError(
      "missing-required-program",
      `raydium_v4 must be pinned at ${MAINNET_RAYDIUM_V4_PROGRAM_ID}`,
    );
  }
  const jupiterProg = verifiedPrograms.find((p) => p.label === "jupiter_v6");
  if (!jupiterProg || jupiterProg.programId !== MAINNET_JUPITER_V6_PROGRAM_ID) {
    throw new FixtureManifestError(
      "missing-required-program",
      `jupiter_v6 must be pinned at ${MAINNET_JUPITER_V6_PROGRAM_ID}`,
    );
  }
  const marketProg = verifiedPrograms.find((p) => p.label === "openbook_market_program");
  if (!marketProg || marketProg.programId !== marketProgram) {
    throw new FixtureManifestError(
      "missing-required-program",
      `openbook_market_program must match pool.marketProgram (${marketProgram})`,
    );
  }

  // ---- Accounts
  if (!Array.isArray(manifest.accounts) || manifest.accounts.length === 0) {
    throw new FixtureManifestError("missing-accounts", "manifest.accounts must be non-empty");
  }

  const seenAccounts = new Set();
  const verifiedAccounts = [];
  let verifiedPoolAccount = false;

  for (const acct of manifest.accounts) {
    if (!acct || typeof acct !== "object") {
      throw new FixtureManifestError("malformed-account", "account entry must be an object");
    }
    const label = typeof acct.label === "string" ? acct.label.trim() : "";
    if (!label) {
      throw new FixtureManifestError("malformed-account", "account.label is required");
    }
    const pubkey = assertBase58PubkeyString(`accounts[${label}].pubkey`, acct.pubkey);
    assertLowercaseSha256(`accounts[${label}].sha256`, acct.sha256);

    if (seenAccounts.has(pubkey)) {
      throw new FixtureManifestError("duplicate-account", `duplicate account pubkey ${pubkey}`);
    }
    seenAccounts.add(pubkey);

    const fullPath = resolveContainedFile(fixturesDir, acct.file, `accounts[${label}]`);
    const rawBytes = readFileSync(fullPath);
    const actualSha = sha256Hex(rawBytes);
    if (actualSha !== acct.sha256) {
      throw new FixtureManifestError(
        "sha256-mismatch",
        `accounts[${label}] SHA-256 mismatch: expected ${acct.sha256}, got ${actualSha}`,
      );
    }

    let parsed;
    try {
      parsed = JSON.parse(rawBytes.toString("utf8"));
    } catch {
      throw new FixtureManifestError(
        "malformed-account-json",
        `accounts[${label}] (${acct.file}) is not valid JSON`,
      );
    }
    if (
      parsed.pubkey !== pubkey ||
      !parsed.account ||
      !Array.isArray(parsed.account.data) ||
      typeof parsed.account.data[0] !== "string" ||
      parsed.account.data[1] !== "base64" ||
      typeof parsed.account.owner !== "string" ||
      !Number.isSafeInteger(parsed.account.lamports)
    ) {
      throw new FixtureManifestError(
        "malformed-account-json",
        `accounts[${label}] (${acct.file}) is not a valid solana-test-validator account JSON`,
      );
    }

    // Cross-verify the pool's raw 752-byte AmmInfo against D-01 & manifest metadata
    if (pubkey === poolAddress) {
      if (parsed.account.owner !== MAINNET_RAYDIUM_V4_PROGRAM_ID) {
        throw new FixtureManifestError(
          "pool-owner-mismatch",
          `pool account owner ${parsed.account.owner} != Raydium V4 ${MAINNET_RAYDIUM_V4_PROGRAM_ID}`,
        );
      }
      const dataBuf = Buffer.from(parsed.account.data[0], "base64");
      if (dataBuf.length !== RAYDIUM_AMM_INFO_SIZE) {
        throw new FixtureManifestError(
          "pool-size-mismatch",
          `pool account data is ${dataBuf.length} bytes (expected ${RAYDIUM_AMM_INFO_SIZE})`,
        );
      }
      const rawCoinMint = base58Encode(
        dataBuf.subarray(RAYDIUM_AMM_OFFSETS.COIN_MINT, RAYDIUM_AMM_OFFSETS.COIN_MINT + 32),
      );
      const rawPcMint = base58Encode(
        dataBuf.subarray(RAYDIUM_AMM_OFFSETS.PC_MINT, RAYDIUM_AMM_OFFSETS.PC_MINT + 32),
      );
      const rawLpMint = base58Encode(
        dataBuf.subarray(RAYDIUM_AMM_OFFSETS.LP_MINT, RAYDIUM_AMM_OFFSETS.LP_MINT + 32),
      );
      const rawMarketProgram = base58Encode(
        dataBuf.subarray(
          RAYDIUM_AMM_OFFSETS.MARKET_PROGRAM,
          RAYDIUM_AMM_OFFSETS.MARKET_PROGRAM + 32,
        ),
      );
      if (
        rawCoinMint !== coinMint ||
        rawPcMint !== pcMint ||
        rawLpMint !== lpMint ||
        rawMarketProgram !== marketProgram
      ) {
        throw new FixtureManifestError(
          "pool-bytes-mismatch",
          `pool AmmInfo bytes disagree with manifest (coin=${rawCoinMint}, pc=${rawPcMint}, lp=${rawLpMint}, marketProg=${rawMarketProgram})`,
        );
      }
      verifiedPoolAccount = true;
    }

    verifiedAccounts.push({
      label,
      pubkey,
      owner: parsed.account.owner,
      file: acct.file,
      fullPath,
      sha256: actualSha,
    });
  }

  if (!verifiedPoolAccount) {
    throw new FixtureManifestError(
      "missing-pool-account",
      `manifest.accounts does not include poolAddress ${poolAddress}`,
    );
  }

  return {
    schemaVersion: manifest.schemaVersion,
    environment: manifest.environment,
    sourceCluster: manifest.sourceCluster,
    forkSlot: manifest.forkSlot,
    fetchedAtIso: manifest.fetchedAtIso,
    pool: { poolAddress, coinMint, pcMint, lpMint, marketProgram },
    programs: verifiedPrograms,
    accounts: verifiedAccounts,
  };
}

/**
 * Load and validate a `manifest.json` file from disk.
 */
export function loadAndValidateManifestFile(manifestPath) {
  const fullManifestPath = resolve(manifestPath);
  const fixturesDir = dirname(fullManifestPath);
  const raw = readFileSync(fullManifestPath, "utf8");
  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch {
    throw new FixtureManifestError(
      "malformed-manifest",
      `manifest at ${fullManifestPath} is not valid JSON`,
    );
  }
  return validateFixtureManifest(parsed, fixturesDir);
}

/**
 * Build the exact `solana-test-validator` argument list from a validated
 * manifest. Enforces loopback-only binding (`127.0.0.1`) and M1 §1.2 clock
 * integrity (boot-only `--warp-slot <forkSlot>` on `reset: true`; zero resume-time warp or clock-acceleration flags).
 */
export function buildValidatorArgs(
  validatedManifest,
  { ledgerDir, rpcPort = 8899, reset = false },
) {
  if (typeof ledgerDir !== "string" || ledgerDir.trim().length === 0) {
    throw new FixtureManifestError("invalid-ledger-dir", "ledgerDir must be a non-empty string");
  }
  if (!Number.isSafeInteger(rpcPort) || rpcPort < 1024 || rpcPort > 65535) {
    throw new FixtureManifestError(
      "invalid-rpc-port",
      `rpcPort must be 1024..65535, got ${rpcPort}`,
    );
  }
  const args = [
    "--bind-address",
    "127.0.0.1",
    "--rpc-port",
    String(rpcPort),
    "--ledger",
    resolve(ledgerDir),
    "--quiet",
  ];
  if (reset) {
    args.push("--reset", "--warp-slot", String(validatedManifest.forkSlot));
  }
  for (const prog of validatedManifest.programs) {
    args.push("--upgradeable-program", prog.programId, prog.fullPath, "none");
  }
  for (const acct of validatedManifest.accounts) {
    args.push("--account", acct.pubkey, acct.fullPath);
  }
  return args;
}

// ---------------------------------------------------------------- CLI entrypoint
const isMain = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  const args = process.argv.slice(2);
  const mode = args[0];
  const manifestPath = args[1];
  if (!mode || !manifestPath) {
    console.error(
      "Usage: fixture_manifest.mjs --validate <manifest.json> | --validator-args <manifest.json> <ledgerDir> [rpcPort] [--reset]",
    );
    process.exit(2);
  }
  try {
    const validated = loadAndValidateManifestFile(manifestPath);
    if (mode === "--validate") {
      console.log(
        JSON.stringify(
          {
            ok: true,
            environment: validated.environment,
            forkSlot: validated.forkSlot,
            poolAddress: validated.pool.poolAddress,
            programs: validated.programs.length,
            accounts: validated.accounts.length,
          },
          null,
          2,
        ),
      );
    } else if (mode === "--validator-args") {
      const ledgerDir = args[2];
      const rpcPort = args[3] ? Number.parseInt(args[3], 10) : 8899;
      const reset = args.includes("--reset");
      const vArgs = buildValidatorArgs(validated, { ledgerDir, rpcPort, reset });
      // Emit NUL-delimited or JSON array for safe shell consumption
      console.log(JSON.stringify(vArgs));
    } else {
      console.error(`Unknown mode: ${mode}`);
      process.exit(2);
    }
  } catch (err) {
    console.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
}
