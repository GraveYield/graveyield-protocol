#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §1.1 & §6.7 — Jupiter v6 Fork-Only Swap Rehearsal Harness.
//
// Validates Mainnet-compatible Jupiter v6 integration end-to-end against a
// running local Solana Mainnet-fork validator (never live Mainnet or Devnet):
//   1. Fail-closed cluster & genesis guard (`local-mainnet-fork` loopback only)
//   2. Jupiter v6 program availability (`JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4`)
//   3. Mainnet-compatible `/quote` + `/swap-instructions` construction (or
//      deterministic replay from `--route-file`) + Phase 3 N1 & SLIP-001 vetting
//   4. Account dependency availability on the local fork (`getMultipleAccounts`)
//   5. Local-fork transaction simulation (`simulateTransaction`) + WSOL delta floor
//   6. Optional fork-only swap execution (`--execute`) with pre/post token
//      balance verification and `local-mainnet-fork` evidence stamping.

import { createHash, createPrivateKey, createPublicKey, sign as ed25519Sign } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import {
  MAINNET_JUPITER_V6_PROGRAM_ID,
  WSOL_MINT,
  assertLiveForkEndpoint,
  redactRpcUrlForLogs,
  stampLocalForkEvidence,
} from "./cluster_guard.mjs";
import { loadAndValidateManifestFile } from "./fixture_manifest.mjs";

export const JUPITER_REHEARSAL_SCHEMA_VERSION = "gy-m1-jupiter-rehearsal-v1";
export const MAX_SOLANA_LEGACY_TX_BYTES = 1232;
export const MAX_ROUTE_ACCOUNTS = 64;
export const BPS_DENOMINATOR = 10_000n;

const BPF_LOADER_OWNERS = new Set([
  "BPFLoader2111111111111111111111111111111111",
  "BPFLoaderUpgradeab1e11111111111111111111111",
]);

const SPL_TOKEN_OWNERS = new Set([
  "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
  "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
]);

const ALT_PROGRAM_ID = "AddressLookupTab1e1111111111111111111111111";
const BASE64_RE = /^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/;
const UNSIGNED_INT_RE = /^[0-9]+$/;

const B58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const B58_MAP = new Map([...B58_ALPHABET].map((ch, idx) => [ch, BigInt(idx)]));

/** PKCS#8 DER prefix for a raw 32-byte Ed25519 private key seed (RFC 8410). */
const ED25519_PKCS8_PREFIX = Buffer.from("302e020100300506032b657004220420", "hex");

export class JupiterRehearsalError extends Error {
  constructor(code, message, details = undefined) {
    super(`jupiter-rehearsal(${code}): ${message}`);
    this.name = "JupiterRehearsalError";
    this.code = code;
    if (details !== undefined) {
      this.details = details;
    }
  }
}

export function base58Decode(str) {
  if (typeof str !== "string" || str.length === 0) {
    throw new JupiterRehearsalError("invalid-base58", "base58 value must be a non-empty string");
  }
  let n = 0n;
  for (const ch of str) {
    const digit = B58_MAP.get(ch);
    if (digit === undefined) {
      throw new JupiterRehearsalError("invalid-base58", `invalid base58 character "${ch}"`);
    }
    n = n * 58n + digit;
  }
  const bytes = [];
  while (n > 0n) {
    bytes.push(Number(n & 0xffn));
    n >>= 8n;
  }
  bytes.reverse();
  let leadingZeros = 0;
  for (const ch of str) {
    if (ch === "1") leadingZeros++;
    else break;
  }
  const out = Buffer.alloc(leadingZeros + bytes.length, 0);
  for (let i = 0; i < bytes.length; i++) {
    out[leadingZeros + i] = bytes[i];
  }
  return out;
}

export function base58Encode(buf) {
  const bytes = Buffer.from(buf);
  let n = 0n;
  for (const b of bytes) {
    n = (n << 8n) | BigInt(b);
  }
  const chars = [];
  while (n > 0n) {
    chars.push(B58_ALPHABET[Number(n % 58n)]);
    n /= 58n;
  }
  chars.reverse();
  let leadingZeros = 0;
  for (const b of bytes) {
    if (b === 0) leadingZeros++;
    else break;
  }
  return "1".repeat(leadingZeros) + chars.join("");
}

export function assertValidPubkey(value, label = "pubkey") {
  if (typeof value !== "string" || value.trim().length === 0) {
    throw new JupiterRehearsalError("invalid-pubkey", `${label} must be a non-empty base58 string`);
  }
  const trimmed = value.trim();
  const raw = base58Decode(trimmed);
  if (raw.length !== 32) {
    throw new JupiterRehearsalError(
      "invalid-pubkey",
      `${label} must decode to 32 bytes (got ${raw.length})`,
    );
  }
  return { base58: trimmed, bytes: raw };
}

function sha256Hex(data) {
  return createHash("sha256").update(data).digest("hex");
}

function encodeCompactU16(value) {
  if (!Number.isSafeInteger(value) || value < 0 || value > 0xffff) {
    throw new JupiterRehearsalError("invalid-compact-u16", `out-of-range compact-u16: ${value}`);
  }
  const out = [];
  let rem = value;
  for (;;) {
    let elem = rem & 0x7f;
    rem >>= 7;
    if (rem === 0) {
      out.push(elem);
      break;
    }
    elem |= 0x80;
    out.push(elem);
  }
  return Buffer.from(out);
}

async function jsonRpcCall(rpcUrl, method, params, fetchImpl = globalThis.fetch) {
  if (typeof fetchImpl !== "function") {
    throw new JupiterRehearsalError("missing-fetch", "fetch implementation unavailable");
  }
  let res;
  try {
    res = await fetchImpl(rpcUrl, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method, params }),
    });
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    throw new JupiterRehearsalError(
      "rpc-unreachable",
      `RPC call ${method} to ${redactRpcUrlForLogs(rpcUrl)} failed: ${msg}`,
    );
  }
  if (!res.ok) {
    throw new JupiterRehearsalError("rpc-http-error", `RPC ${method} returned HTTP ${res.status}`);
  }
  const json = await res.json();
  if (json.error) {
    throw new JupiterRehearsalError(
      "rpc-error",
      `RPC ${method} error: ${JSON.stringify(json.error)}`,
      json.error,
    );
  }
  return json.result;
}

/**
 * Decode an SPL Token / Token-2022 account's `amount` (u64 LE at byte offset 64).
 */
export function decodeSplTokenAccountAmount(base64Data, ownerProgram) {
  if (!SPL_TOKEN_OWNERS.has(ownerProgram)) {
    throw new JupiterRehearsalError(
      "invalid-token-owner",
      `token account owner ${ownerProgram} is not SPL Token or Token-2022`,
    );
  }
  if (typeof base64Data !== "string" || !BASE64_RE.test(base64Data)) {
    throw new JupiterRehearsalError("invalid-token-data", "token account data is not valid base64");
  }
  const buf = Buffer.from(base64Data, "base64");
  if (buf.length < 72) {
    throw new JupiterRehearsalError(
      "invalid-token-data",
      `SPL token account must be >= 72 bytes (got ${buf.length})`,
    );
  }
  return buf.readBigUInt64LE(64);
}

/**
 * Read an SPL token account balance from the local fork.
 */
export async function readSplTokenBalance({ rpcUrl, tokenAccount, fetchImpl = globalThis.fetch }) {
  const { base58 } = assertValidPubkey(tokenAccount, "tokenAccount");
  const result = await jsonRpcCall(
    rpcUrl,
    "getAccountInfo",
    [base58, { encoding: "base64", commitment: "confirmed" }],
    fetchImpl,
  );
  const val = result?.value;
  if (!val || !Array.isArray(val.data) || typeof val.data[0] !== "string") {
    throw new JupiterRehearsalError(
      "missing-token-account",
      `token account ${base58} not found on local fork`,
    );
  }
  return decodeSplTokenAccountAmount(val.data[0], val.owner);
}

/**
 * Fetch a Mainnet-compatible Jupiter v6 quote and `/swap-instructions` bundle.
 */
export async function fetchJupiterV6Route({
  apiBaseUrl,
  inputMint,
  outputMint = WSOL_MINT,
  amount,
  slippageBps = 300,
  userPublicKey,
  destinationTokenAccount,
  maxAccounts = MAX_ROUTE_ACCOUNTS,
  asLegacyTransaction = true,
  swapInstructionsPath = "/swap-instructions",
  headers = undefined,
  fetchImpl = globalThis.fetch,
  timeoutMs = 15_000,
}) {
  if (typeof apiBaseUrl !== "string" || apiBaseUrl.trim().length === 0) {
    throw new JupiterRehearsalError("invalid-api-url", "apiBaseUrl must be a non-empty string");
  }
  const inMint = assertValidPubkey(inputMint, "inputMint").base58;
  const outMint = assertValidPubkey(outputMint, "outputMint").base58;
  const userKey = assertValidPubkey(userPublicKey, "userPublicKey").base58;
  const destAta = assertValidPubkey(destinationTokenAccount, "destinationTokenAccount").base58;
  const amountStr = typeof amount === "bigint" ? amount.toString() : String(amount);
  if (!UNSIGNED_INT_RE.test(amountStr) || BigInt(amountStr) <= 0n) {
    throw new JupiterRehearsalError("invalid-amount", "amount must be a positive integer");
  }
  if (!Number.isSafeInteger(slippageBps) || slippageBps < 0 || slippageBps > 5_000) {
    throw new JupiterRehearsalError(
      "invalid-slippage",
      `slippageBps must be an integer in [0, 5000], got ${String(slippageBps)}`,
    );
  }

  const base = apiBaseUrl.trim().replace(/\/+$/, "");
  const normalizedSwapPath = swapInstructionsPath.startsWith("/")
    ? swapInstructionsPath
    : `/${swapInstructionsPath}`;
  const quoteUrl =
    `${base}/quote?inputMint=${inMint}&outputMint=${outMint}` +
    `&amount=${amountStr}&slippageBps=${slippageBps}` +
    `&onlyDirectRoutes=true&maxAccounts=${maxAccounts}` +
    (asLegacyTransaction ? "&asLegacyTransaction=true" : "");

  const callWithTimeout = async (url, init) => {
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), timeoutMs);
    try {
      return await fetchImpl(url, { ...init, signal: ctrl.signal });
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      throw new JupiterRehearsalError(
        "jupiter-api-unreachable",
        `Jupiter API request to ${redactRpcUrlForLogs(url)} failed: ${msg}`,
      );
    } finally {
      clearTimeout(timer);
    }
  };

  const quoteRes = await callWithTimeout(quoteUrl, headers ? { headers } : {});
  if (!quoteRes.ok) {
    throw new JupiterRehearsalError(
      quoteRes.status === 400 ? "no-route" : "jupiter-api-error",
      `Jupiter /quote returned HTTP ${quoteRes.status}`,
      { status: quoteRes.status },
    );
  }
  const quoteResponse = await quoteRes.json();

  const swapRes = await callWithTimeout(`${base}${normalizedSwapPath}`, {
    method: "POST",
    headers: { ...(headers ?? {}), "content-type": "application/json" },
    body: JSON.stringify({
      quoteResponse,
      userPublicKey: userKey,
      destinationTokenAccount: destAta,
      wrapAndUnwrapSol: false,
      asLegacyTransaction,
    }),
  });
  if (!swapRes.ok) {
    throw new JupiterRehearsalError(
      "jupiter-api-error",
      `Jupiter ${normalizedSwapPath} returned HTTP ${swapRes.status}`,
      { status: swapRes.status },
    );
  }
  const swapBody = await swapRes.json();
  const bundle = {
    quoteResponse,
    swapInstruction: swapBody.swapInstruction,
    computeBudgetInstructions: Array.isArray(swapBody.computeBudgetInstructions)
      ? swapBody.computeBudgetInstructions
      : [],
    setupInstructions: Array.isArray(swapBody.setupInstructions) ? swapBody.setupInstructions : [],
    cleanupInstruction: swapBody.cleanupInstruction ?? null,
    addressLookupTableAddresses: Array.isArray(swapBody.addressLookupTableAddresses)
      ? swapBody.addressLookupTableAddresses
      : [],
  };
  return {
    ...bundle,
    routeSha256: sha256Hex(JSON.stringify(bundle)),
  };
}

function validateWireInstruction(ix, label) {
  if (!ix || typeof ix !== "object") {
    throw new JupiterRehearsalError("malformed-route", `${label} must be an object`);
  }
  const programId = assertValidPubkey(ix.programId, `${label}.programId`).base58;
  if (typeof ix.data !== "string" || ix.data.length === 0 || !BASE64_RE.test(ix.data)) {
    throw new JupiterRehearsalError(
      "malformed-route",
      `${label}.data must be non-empty valid base64`,
    );
  }
  const dataBytes = Buffer.from(ix.data, "base64");
  if (dataBytes.length === 0) {
    throw new JupiterRehearsalError("malformed-route", `${label}.data decoded to 0 bytes`);
  }
  if (!Array.isArray(ix.accounts)) {
    throw new JupiterRehearsalError("malformed-route", `${label}.accounts must be an array`);
  }
  const accounts = ix.accounts.map((a, idx) => {
    if (
      !a ||
      typeof a !== "object" ||
      typeof a.isSigner !== "boolean" ||
      typeof a.isWritable !== "boolean"
    ) {
      throw new JupiterRehearsalError(
        "malformed-route",
        `${label}.accounts[${idx}] missing pubkey/isSigner/isWritable`,
      );
    }
    return {
      pubkey: assertValidPubkey(a.pubkey, `${label}.accounts[${idx}].pubkey`).base58,
      isSigner: a.isSigner,
      isWritable: a.isWritable,
    };
  });
  return { programId, accounts, data: ix.data, dataBytes };
}

/**
 * Validate a Jupiter v6 quote + `/swap-instructions` bundle against:
 *   - Jupiter v6 program pin (`JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4`)
 *   - Input/output mint orientation & positive integer amounts
 *   - Phase 3 (N1) route-account vetting (destination WSOL ATA writable + zero
 *     collisions with forbidden GraveVault custody/state accounts)
 *   - Phase 3 (SLIP-001) slippage floor derivation & optional pool-implied floor check
 */
export function parseAndValidateRouteBundle(
  bundle,
  {
    inputMint,
    outputMint = WSOL_MINT,
    slippageBps = 300,
    destinationTokenAccount,
    forbiddenAccounts = [],
    maxRouteAccounts = MAX_ROUTE_ACCOUNTS,
    impliedPoolWsolOutLamports = null,
  },
) {
  if (!bundle || typeof bundle !== "object") {
    throw new JupiterRehearsalError("malformed-route", "route bundle must be a JSON object");
  }
  const expectedInMint = assertValidPubkey(inputMint, "inputMint").base58;
  const expectedOutMint = assertValidPubkey(outputMint, "outputMint").base58;
  const destAta = assertValidPubkey(destinationTokenAccount, "destinationTokenAccount").base58;

  const q = bundle.quoteResponse;
  if (!q || typeof q !== "object") {
    throw new JupiterRehearsalError("malformed-route", "bundle.quoteResponse is required");
  }
  if (q.inputMint !== undefined && q.inputMint !== expectedInMint) {
    throw new JupiterRehearsalError(
      "mint-mismatch",
      `quote inputMint ${q.inputMint} does not match expected ${expectedInMint}`,
    );
  }
  if (q.outputMint !== undefined && q.outputMint !== expectedOutMint) {
    throw new JupiterRehearsalError(
      "mint-mismatch",
      `quote outputMint ${q.outputMint} does not match expected ${expectedOutMint}`,
    );
  }
  if (
    typeof q.inAmount !== "string" ||
    typeof q.outAmount !== "string" ||
    !UNSIGNED_INT_RE.test(q.inAmount) ||
    !UNSIGNED_INT_RE.test(q.outAmount)
  ) {
    throw new JupiterRehearsalError(
      "malformed-route",
      "quoteResponse.inAmount and outAmount must be unsigned integer strings",
    );
  }
  const inAmount = BigInt(q.inAmount);
  const outAmount = BigInt(q.outAmount);
  if (inAmount <= 0n || outAmount <= 0n) {
    throw new JupiterRehearsalError(
      "invalid-quote-amounts",
      "quote inAmount and outAmount must be positive",
    );
  }
  const effectiveSlippageBps =
    typeof q.slippageBps === "number" && Number.isSafeInteger(q.slippageBps)
      ? Math.min(q.slippageBps, slippageBps)
      : slippageBps;
  if (
    !Number.isSafeInteger(effectiveSlippageBps) ||
    effectiveSlippageBps < 0 ||
    effectiveSlippageBps > 5_000
  ) {
    throw new JupiterRehearsalError(
      "invalid-slippage",
      `effective slippageBps out of range: ${effectiveSlippageBps}`,
    );
  }

  const swapInstruction = validateWireInstruction(bundle.swapInstruction, "swapInstruction");
  if (swapInstruction.programId !== MAINNET_JUPITER_V6_PROGRAM_ID) {
    throw new JupiterRehearsalError(
      "wrong-jupiter-program",
      `swapInstruction.programId ${swapInstruction.programId} !== ${MAINNET_JUPITER_V6_PROGRAM_ID}`,
    );
  }
  if (swapInstruction.accounts.length === 0) {
    throw new JupiterRehearsalError(
      "malformed-route",
      "swapInstruction.accounts must be non-empty",
    );
  }
  if (swapInstruction.accounts.length > maxRouteAccounts) {
    throw new JupiterRehearsalError(
      "route-accounts-exceeded",
      `swapInstruction.accounts count ${swapInstruction.accounts.length} exceeds max ${maxRouteAccounts}`,
    );
  }

  // Phase 3 (N1) vetting: forbid GraveVault custody/state accounts in route.
  const forbiddenSet = new Set(
    forbiddenAccounts.map((k, idx) => assertValidPubkey(k, `forbiddenAccounts[${idx}]`).base58),
  );
  for (const acct of swapInstruction.accounts) {
    if (forbiddenSet.has(acct.pubkey)) {
      throw new JupiterRehearsalError(
        "n1-forbidden-account",
        `route includes forbidden vault custody/state account ${acct.pubkey}`,
      );
    }
  }

  // Phase 3 (N1) vetting: destination WSOL ATA MUST be present and writable.
  const hasWritableDest = swapInstruction.accounts.some(
    (a) => a.pubkey === destAta && a.isWritable,
  );
  if (!hasWritableDest) {
    throw new JupiterRehearsalError(
      "missing-destination-account",
      `swapInstruction.accounts does not include writable destination ${destAta}`,
    );
  }

  const computeBudgetInstructions = (bundle.computeBudgetInstructions ?? []).map((ix, i) =>
    validateWireInstruction(ix, `computeBudgetInstructions[${i}]`),
  );
  const setupInstructions = (bundle.setupInstructions ?? []).map((ix, i) =>
    validateWireInstruction(ix, `setupInstructions[${i}]`),
  );
  const cleanupInstruction = bundle.cleanupInstruction
    ? validateWireInstruction(bundle.cleanupInstruction, "cleanupInstruction")
    : null;
  const addressLookupTableAddresses = (bundle.addressLookupTableAddresses ?? []).map(
    (addr, i) => assertValidPubkey(addr, `addressLookupTableAddresses[${i}]`).base58,
  );

  const minOutLamports =
    (outAmount * (BPS_DENOMINATOR - BigInt(effectiveSlippageBps))) / BPS_DENOMINATOR;

  // Optional Phase 3 (SLIP-001) pool-implied floor check.
  if (impliedPoolWsolOutLamports !== null && impliedPoolWsolOutLamports !== undefined) {
    const implied = BigInt(impliedPoolWsolOutLamports);
    const protocolFloor =
      (implied * (BPS_DENOMINATOR - BigInt(effectiveSlippageBps))) / BPS_DENOMINATOR;
    if (minOutLamports < protocolFloor) {
      throw new JupiterRehearsalError(
        "slippage-floor-breached",
        `derived minOutLamports ${minOutLamports} is below SLIP-001 protocol floor ${protocolFloor}`,
        {
          minOutLamports: minOutLamports.toString(),
          protocolFloor: protocolFloor.toString(),
        },
      );
    }
  }

  return {
    inputMint: expectedInMint,
    outputMint: expectedOutMint,
    inAmount,
    outAmount,
    slippageBps: effectiveSlippageBps,
    minOutLamports,
    swapInstruction,
    computeBudgetInstructions,
    setupInstructions,
    cleanupInstruction,
    addressLookupTableAddresses,
    routeSha256: bundle.routeSha256 ?? sha256Hex(JSON.stringify(bundle)),
  };
}

/**
 * Step 1: Verify Jupiter v6 program is loaded and executable on the local fork.
 */
export async function verifyJupiterProgramAvailable({
  rpcUrl,
  manifestDir = null,
  fetchImpl = globalThis.fetch,
}) {
  const manifestSummary = manifestDir
    ? loadAndValidateManifestFile(resolve(manifestDir, "manifest.json"))
    : null;
  const info = await jsonRpcCall(
    rpcUrl,
    "getAccountInfo",
    [MAINNET_JUPITER_V6_PROGRAM_ID, { encoding: "base64", commitment: "confirmed" }],
    fetchImpl,
  );
  const val = info?.value;
  if (!val) {
    throw new JupiterRehearsalError(
      "jupiter-program-missing",
      `Jupiter v6 program ${MAINNET_JUPITER_V6_PROGRAM_ID} is not loaded on the local fork`,
    );
  }
  if (val.executable !== true) {
    throw new JupiterRehearsalError(
      "jupiter-program-not-executable",
      `Jupiter v6 account ${MAINNET_JUPITER_V6_PROGRAM_ID} is not marked executable`,
    );
  }
  if (!BPF_LOADER_OWNERS.has(val.owner)) {
    throw new JupiterRehearsalError(
      "jupiter-program-invalid-owner",
      `Jupiter v6 owner ${val.owner} is not a valid Solana BPF loader`,
    );
  }
  return {
    programId: MAINNET_JUPITER_V6_PROGRAM_ID,
    executable: true,
    owner: val.owner,
    lamports: val.lamports ?? null,
    manifestVerified: manifestSummary !== null,
    manifestForkSlot: manifestSummary?.manifest?.forkSlot ?? null,
  };
}

/**
 * Step 2: Verify every account dependency referenced by the Jupiter swap
 * instruction (and any ALTs) exists on the local fork.
 */
export async function verifyRouteAccountDependencies({
  rpcUrl,
  validatedRoute,
  allowedMissingPubkeys = [],
  fetchImpl = globalThis.fetch,
}) {
  const allowedMissing = new Set(
    allowedMissingPubkeys.map((k, idx) => assertValidPubkey(k, `allowedMissing[${idx}]`).base58),
  );
  const uniqueAccounts = [...new Set(validatedRoute.swapInstruction.accounts.map((a) => a.pubkey))];
  const alts = [...new Set(validatedRoute.addressLookupTableAddresses)];
  const allToFetch = [...new Set([...uniqueAccounts, ...alts])];

  const foundMap = new Map();
  for (let i = 0; i < allToFetch.length; i += 100) {
    const chunk = allToFetch.slice(i, i + 100);
    const res = await jsonRpcCall(
      rpcUrl,
      "getMultipleAccounts",
      [chunk, { encoding: "base64", commitment: "confirmed" }],
      fetchImpl,
    );
    const values = res?.value;
    if (!Array.isArray(values) || values.length !== chunk.length) {
      throw new JupiterRehearsalError(
        "rpc-error",
        `getMultipleAccounts returned unexpected shape for ${chunk.length} accounts`,
      );
    }
    for (let j = 0; j < chunk.length; j++) {
      foundMap.set(chunk[j], values[j]);
    }
  }

  const missingAccounts = [];
  const executableAccounts = [];
  for (const pubkey of uniqueAccounts) {
    const acct = foundMap.get(pubkey);
    if (!acct) {
      if (!allowedMissing.has(pubkey)) {
        missingAccounts.push(pubkey);
      }
    } else if (acct.executable === true) {
      executableAccounts.push(pubkey);
    }
  }

  const invalidAlts = [];
  for (const alt of alts) {
    const acct = foundMap.get(alt);
    if (!acct || acct.owner !== ALT_PROGRAM_ID) {
      invalidAlts.push(alt);
    }
  }

  if (missingAccounts.length > 0 || invalidAlts.length > 0) {
    throw new JupiterRehearsalError(
      "missing-route-dependencies",
      `local fork is missing ${missingAccounts.length} route account(s) and ${invalidAlts.length} ALT(s)`,
      { missingAccounts, invalidAlts },
    );
  }

  return {
    checkedAccounts: uniqueAccounts.length,
    executableDependencies: executableAccounts,
    checkedAlts: alts.length,
    missingAccounts: [],
    invalidAlts: [],
  };
}

/**
 * Load and validate a standard 64-byte Solana JSON keypair array (local-fork only).
 */
export function loadLocalForkKeypair(keypairPath) {
  let raw;
  try {
    raw = JSON.parse(readFileSync(keypairPath, "utf8"));
  } catch {
    throw new JupiterRehearsalError(
      "invalid-keypair",
      "could not read/parse local-fork payer keypair file",
    );
  }
  if (
    !Array.isArray(raw) ||
    raw.length !== 64 ||
    !raw.every((b) => Number.isInteger(b) && b >= 0 && b <= 255)
  ) {
    throw new JupiterRehearsalError(
      "invalid-keypair",
      "payer keypair must be a 64-byte integer JSON array",
    );
  }
  const secretKey = Uint8Array.from(raw);
  const seed = Buffer.from(secretKey.subarray(0, 32));
  const declaredPubkey = Buffer.from(secretKey.subarray(32, 64));
  const privateKeyObj = createPrivateKey({
    key: Buffer.concat([ED25519_PKCS8_PREFIX, seed]),
    format: "der",
    type: "pkcs8",
  });
  const derivedSpki = createPublicKey(privateKeyObj).export({ format: "der", type: "spki" });
  const derivedPubkey = derivedSpki.subarray(derivedSpki.length - 32);
  if (!derivedPubkey.equals(declaredPubkey)) {
    throw new JupiterRehearsalError(
      "invalid-keypair",
      "keypair public key bytes do not match Ed25519 seed",
    );
  }
  return {
    publicKey: base58Encode(derivedPubkey),
    secretKey,
    privateKeyObj,
  };
}

/**
 * Compile a Solana Legacy Transaction (zero external dependencies) and
 * optionally sign it with `signerKeypair` (`{ publicKey, privateKeyObj }`).
 */
export function buildLegacyTransaction({
  feePayer,
  recentBlockhash,
  instructions,
  signerKeypair = null,
}) {
  const payer = assertValidPubkey(feePayer, "feePayer").base58;
  const blockhashBytes = assertValidPubkey(recentBlockhash, "recentBlockhash").bytes;
  if (!Array.isArray(instructions) || instructions.length === 0) {
    throw new JupiterRehearsalError(
      "empty-instructions",
      "transaction requires at least one instruction",
    );
  }

  // Collect all unique accounts + privilege flags.
  const metaMap = new Map();
  const upsert = (pubkey, isSigner, isWritable) => {
    const existing = metaMap.get(pubkey);
    if (!existing) {
      metaMap.set(pubkey, { pubkey, isSigner, isWritable });
    } else {
      existing.isSigner = existing.isSigner || isSigner;
      existing.isWritable = existing.isWritable || isWritable;
    }
  };
  upsert(payer, true, true);
  for (const ix of instructions) {
    upsert(ix.programId, false, false);
    for (const a of ix.accounts) {
      upsert(a.pubkey, a.isSigner, a.isWritable);
    }
  }

  const writableSigners = [metaMap.get(payer)];
  const readonlySigners = [];
  const writableNonSigners = [];
  const readonlyNonSigners = [];

  for (const meta of metaMap.values()) {
    if (meta.pubkey === payer) continue;
    if (meta.isSigner && meta.isWritable) writableSigners.push(meta);
    else if (meta.isSigner && !meta.isWritable) readonlySigners.push(meta);
    else if (!meta.isSigner && meta.isWritable) writableNonSigners.push(meta);
    else readonlyNonSigners.push(meta);
  }

  const ordered = [
    ...writableSigners,
    ...readonlySigners,
    ...writableNonSigners,
    ...readonlyNonSigners,
  ];
  if (ordered.length > 255) {
    throw new JupiterRehearsalError(
      "too-many-accounts",
      `legacy transaction has ${ordered.length} unique accounts (max 255)`,
    );
  }
  const indexByKey = new Map(ordered.map((m, idx) => [m.pubkey, idx]));

  const numRequiredSignatures = writableSigners.length + readonlySigners.length;
  const numReadonlySignedAccounts = readonlySigners.length;
  const numReadonlyUnsignedAccounts = readonlyNonSigners.length;

  const header = Buffer.from([
    numRequiredSignatures,
    numReadonlySignedAccounts,
    numReadonlyUnsignedAccounts,
  ]);
  const keyBuffers = ordered.map((m) => base58Decode(m.pubkey));

  const compiledIxs = instructions.map((ix) => {
    const programIdIndex = indexByKey.get(ix.programId);
    const accountIndices = Buffer.from(ix.accounts.map((a) => indexByKey.get(a.pubkey)));
    const dataBytes = ix.dataBytes ?? Buffer.from(ix.data, "base64");
    return Buffer.concat([
      Buffer.from([programIdIndex]),
      encodeCompactU16(accountIndices.length),
      accountIndices,
      encodeCompactU16(dataBytes.length),
      dataBytes,
    ]);
  });

  const messageBytes = Buffer.concat([
    header,
    encodeCompactU16(ordered.length),
    ...keyBuffers,
    blockhashBytes,
    encodeCompactU16(compiledIxs.length),
    ...compiledIxs,
  ]);

  const signatures = [];
  for (let i = 0; i < numRequiredSignatures; i++) {
    const signerPubkey = ordered[i].pubkey;
    if (signerKeypair && signerKeypair.publicKey === signerPubkey) {
      const sig = ed25519Sign(null, messageBytes, signerKeypair.privateKeyObj);
      signatures.push(Buffer.from(sig));
    } else if (signerKeypair) {
      throw new JupiterRehearsalError(
        "missing-signer",
        `transaction requires additional signer ${signerPubkey} beyond feePayer ${payer}`,
      );
    } else {
      signatures.push(Buffer.alloc(64, 0));
    }
  }

  const txBytes = Buffer.concat([encodeCompactU16(signatures.length), ...signatures, messageBytes]);

  if (txBytes.length > MAX_SOLANA_LEGACY_TX_BYTES) {
    throw new JupiterRehearsalError(
      "transaction-too-large",
      `serialized legacy transaction is ${txBytes.length} bytes (max ${MAX_SOLANA_LEGACY_TX_BYTES})`,
      { byteLength: txBytes.length, maxBytes: MAX_SOLANA_LEGACY_TX_BYTES },
    );
  }

  return {
    txBytes,
    txBase64: txBytes.toString("base64"),
    signature: signerKeypair ? base58Encode(signatures[0]) : null,
    accountCount: ordered.length,
    byteLength: txBytes.length,
  };
}

function assembleSwapInstructions(validatedRoute, includeComputeBudget = true) {
  return [
    ...(includeComputeBudget ? validatedRoute.computeBudgetInstructions : []),
    ...validatedRoute.setupInstructions,
    validatedRoute.swapInstruction,
    ...(validatedRoute.cleanupInstruction ? [validatedRoute.cleanupInstruction] : []),
  ];
}

/**
 * Step 3: Simulate the swap transaction against the local Mainnet-fork validator.
 */
export async function simulateForkSwap({
  rpcUrl,
  validatedRoute,
  feePayer,
  destinationTokenAccount,
  includeComputeBudget = true,
  fetchImpl = globalThis.fetch,
}) {
  const endpoint = await assertLiveForkEndpoint(rpcUrl, fetchImpl);
  const destAta = assertValidPubkey(destinationTokenAccount, "destinationTokenAccount").base58;

  const preDestBalance = await readSplTokenBalance({
    rpcUrl: endpoint.rpcUrl,
    tokenAccount: destAta,
    fetchImpl,
  });

  const blockhashRes = await jsonRpcCall(
    endpoint.rpcUrl,
    "getLatestBlockhash",
    [{ commitment: "confirmed" }],
    fetchImpl,
  );
  const recentBlockhash = blockhashRes?.value?.blockhash;
  if (typeof recentBlockhash !== "string") {
    throw new JupiterRehearsalError("rpc-error", "getLatestBlockhash returned no blockhash");
  }

  const compiled = buildLegacyTransaction({
    feePayer,
    recentBlockhash,
    instructions: assembleSwapInstructions(validatedRoute, includeComputeBudget),
  });

  const simRes = await jsonRpcCall(
    endpoint.rpcUrl,
    "simulateTransaction",
    [
      compiled.txBase64,
      {
        encoding: "base64",
        sigVerify: false,
        replaceRecentBlockhash: true,
        commitment: "confirmed",
        accounts: { encoding: "base64", addresses: [destAta] },
      },
    ],
    fetchImpl,
  );
  const val = simRes?.value;
  if (!val) {
    throw new JupiterRehearsalError("simulation-failed", "simulateTransaction returned no value");
  }
  if (val.err !== null && val.err !== undefined) {
    throw new JupiterRehearsalError(
      "simulation-failed",
      `local-fork simulation reverted: ${JSON.stringify(val.err)}`,
      { err: val.err, logs: val.logs ?? [], unitsConsumed: val.unitsConsumed ?? null },
    );
  }

  const postDestAccount = Array.isArray(val.accounts) ? val.accounts[0] : null;
  if (
    !postDestAccount ||
    !Array.isArray(postDestAccount.data) ||
    typeof postDestAccount.data[0] !== "string"
  ) {
    throw new JupiterRehearsalError(
      "simulation-missing-post-account",
      `simulation did not return post-state for destination ${destAta}`,
    );
  }
  const postDestBalance = decodeSplTokenAccountAmount(
    postDestAccount.data[0],
    postDestAccount.owner,
  );
  if (postDestBalance < preDestBalance) {
    throw new JupiterRehearsalError(
      "simulation-negative-delta",
      `destination WSOL balance decreased during simulation (${preDestBalance} -> ${postDestBalance})`,
    );
  }
  const simulatedOutLamports = postDestBalance - preDestBalance;
  if (simulatedOutLamports < validatedRoute.minOutLamports) {
    throw new JupiterRehearsalError(
      "simulation-slippage-breached",
      `simulated output ${simulatedOutLamports} < minOutLamports ${validatedRoute.minOutLamports}`,
      {
        simulatedOutLamports: simulatedOutLamports.toString(),
        minOutLamports: validatedRoute.minOutLamports.toString(),
      },
    );
  }

  return {
    passed: true,
    unitsConsumed: val.unitsConsumed ?? null,
    txByteLength: compiled.byteLength,
    accountCount: compiled.accountCount,
    preDestBalance: preDestBalance.toString(),
    postDestBalance: postDestBalance.toString(),
    simulatedOutLamports: simulatedOutLamports.toString(),
    minOutLamports: validatedRoute.minOutLamports.toString(),
    logCount: Array.isArray(val.logs) ? val.logs.length : 0,
  };
}

/**
 * Step 4 (opt-in `--execute`): Execute the swap transaction exclusively on the
 * local Mainnet-fork validator and verify pre/post balances.
 */
export async function executeForkOnlySwap({
  rpcUrl,
  validatedRoute,
  payerKeypair,
  inputTokenAccount,
  destinationTokenAccount,
  includeComputeBudget = true,
  fetchImpl = globalThis.fetch,
  confirmTimeoutMs = 30_000,
  pollIntervalMs = 250,
}) {
  // Re-verify fork endpoint immediately before signing/sending.
  const endpoint = await assertLiveForkEndpoint(rpcUrl, fetchImpl);
  const inputAta = assertValidPubkey(inputTokenAccount, "inputTokenAccount").base58;
  const destAta = assertValidPubkey(destinationTokenAccount, "destinationTokenAccount").base58;

  const preInputBalance = await readSplTokenBalance({
    rpcUrl: endpoint.rpcUrl,
    tokenAccount: inputAta,
    fetchImpl,
  });
  const preDestBalance = await readSplTokenBalance({
    rpcUrl: endpoint.rpcUrl,
    tokenAccount: destAta,
    fetchImpl,
  });

  const blockhashRes = await jsonRpcCall(
    endpoint.rpcUrl,
    "getLatestBlockhash",
    [{ commitment: "confirmed" }],
    fetchImpl,
  );
  const recentBlockhash = blockhashRes?.value?.blockhash;
  if (typeof recentBlockhash !== "string") {
    throw new JupiterRehearsalError("rpc-error", "getLatestBlockhash returned no blockhash");
  }

  const signed = buildLegacyTransaction({
    feePayer: payerKeypair.publicKey,
    recentBlockhash,
    instructions: assembleSwapInstructions(validatedRoute, includeComputeBudget),
    signerKeypair: payerKeypair,
  });

  const txSig = await jsonRpcCall(
    endpoint.rpcUrl,
    "sendTransaction",
    [
      signed.txBase64,
      { encoding: "base64", skipPreflight: false, preflightCommitment: "confirmed" },
    ],
    fetchImpl,
  );
  if (typeof txSig !== "string" || txSig.length === 0) {
    throw new JupiterRehearsalError("send-failed", "sendTransaction returned empty signature");
  }

  const deadline = Date.now() + confirmTimeoutMs;
  let confirmationStatus = null;
  let slot = null;
  while (Date.now() <= deadline) {
    const statusRes = await jsonRpcCall(
      endpoint.rpcUrl,
      "getSignatureStatuses",
      [[txSig], { searchTransactionHistory: true }],
      fetchImpl,
    );
    const st = statusRes?.value?.[0];
    if (st) {
      if (st.err !== null && st.err !== undefined) {
        throw new JupiterRehearsalError(
          "tx-failed-on-fork",
          `fork swap tx ${txSig} failed: ${JSON.stringify(st.err)}`,
          { signature: txSig, err: st.err },
        );
      }
      if (st.confirmationStatus === "confirmed" || st.confirmationStatus === "finalized") {
        confirmationStatus = st.confirmationStatus;
        slot = st.slot ?? null;
        break;
      }
    }
    await new Promise((r) => setTimeout(r, pollIntervalMs));
  }
  if (!confirmationStatus) {
    throw new JupiterRehearsalError(
      "tx-confirm-timeout",
      `fork swap tx ${txSig} was not confirmed within ${confirmTimeoutMs}ms`,
    );
  }

  const postInputBalance = await readSplTokenBalance({
    rpcUrl: endpoint.rpcUrl,
    tokenAccount: inputAta,
    fetchImpl,
  });
  const postDestBalance = await readSplTokenBalance({
    rpcUrl: endpoint.rpcUrl,
    tokenAccount: destAta,
    fetchImpl,
  });

  if (postInputBalance >= preInputBalance) {
    throw new JupiterRehearsalError(
      "swap-no-input-spent",
      `input token balance did not decrease (${preInputBalance} -> ${postInputBalance})`,
    );
  }
  if (postDestBalance < preDestBalance) {
    throw new JupiterRehearsalError(
      "swap-negative-output",
      `destination WSOL balance decreased (${preDestBalance} -> ${postDestBalance})`,
    );
  }

  const inputSpent = preInputBalance - postInputBalance;
  const actualOutLamports = postDestBalance - preDestBalance;
  if (actualOutLamports < validatedRoute.minOutLamports) {
    throw new JupiterRehearsalError(
      "swap-slippage-breached",
      `executed swap output ${actualOutLamports} < minOutLamports ${validatedRoute.minOutLamports}`,
      {
        signature: txSig,
        actualOutLamports: actualOutLamports.toString(),
        minOutLamports: validatedRoute.minOutLamports.toString(),
      },
    );
  }

  return {
    executed: true,
    signature: txSig,
    confirmationStatus,
    slot,
    preInputBalance: preInputBalance.toString(),
    postInputBalance: postInputBalance.toString(),
    inputSpent: inputSpent.toString(),
    preDestBalance: preDestBalance.toString(),
    postDestBalance: postDestBalance.toString(),
    actualOutLamports: actualOutLamports.toString(),
    minOutLamports: validatedRoute.minOutLamports.toString(),
  };
}

/**
 * Full GY-M1-SPEC-001 §1.1 & §6.7 Jupiter v6 fork-only rehearsal pipeline.
 */
export async function runJupiterRehearsal({
  rpcUrl,
  apiBaseUrl = null,
  routeBundle = null,
  manifestDir = null,
  inputMint,
  outputMint = WSOL_MINT,
  amount = null,
  slippageBps = 300,
  userPublicKey,
  inputTokenAccount = null,
  destinationTokenAccount,
  forbiddenAccounts = [],
  allowedMissingPubkeys = [],
  impliedPoolWsolOutLamports = null,
  execute = false,
  payerKeypair = null,
  includeComputeBudget = true,
  fetchImpl = globalThis.fetch,
  now = new Date(),
}) {
  // 0. Fail-closed loopback & non-Mainnet/non-Devnet genesis guard.
  const endpoint = await assertLiveForkEndpoint(rpcUrl, fetchImpl);
  const currentSlot = await jsonRpcCall(
    endpoint.rpcUrl,
    "getSlot",
    [{ commitment: "confirmed" }],
    fetchImpl,
  );
  if (!Number.isSafeInteger(currentSlot) || currentSlot <= 0) {
    throw new JupiterRehearsalError("rpc-error", `getSlot returned invalid slot: ${currentSlot}`);
  }

  // 1. Program availability on local fork.
  const programCheck = await verifyJupiterProgramAvailable({
    rpcUrl: endpoint.rpcUrl,
    manifestDir,
    fetchImpl,
  });

  // 2. Mainnet-compatible quote + /swap-instructions construction or replay.
  const rawBundle =
    routeBundle ??
    (await fetchJupiterV6Route({
      apiBaseUrl,
      inputMint,
      outputMint,
      amount,
      slippageBps,
      userPublicKey,
      destinationTokenAccount,
      fetchImpl,
    }));

  const validatedRoute = parseAndValidateRouteBundle(rawBundle, {
    inputMint,
    outputMint,
    slippageBps,
    destinationTokenAccount,
    forbiddenAccounts,
    impliedPoolWsolOutLamports,
  });

  // 3. Account dependency availability on local fork.
  const dependencyCheck = await verifyRouteAccountDependencies({
    rpcUrl: endpoint.rpcUrl,
    validatedRoute,
    allowedMissingPubkeys,
    fetchImpl,
  });

  // 4. Local-fork transaction simulation.
  const simulation = await simulateForkSwap({
    rpcUrl: endpoint.rpcUrl,
    validatedRoute,
    feePayer: payerKeypair ? payerKeypair.publicKey : userPublicKey,
    destinationTokenAccount,
    includeComputeBudget,
    fetchImpl,
  });

  // 5. Optional fork-only swap execution.
  let execution = { executed: false };
  if (execute) {
    if (!payerKeypair) {
      throw new JupiterRehearsalError(
        "missing-payer-keypair",
        "--execute requires a local-fork-only payer keypair",
      );
    }
    if (!inputTokenAccount) {
      throw new JupiterRehearsalError(
        "missing-input-ata",
        "--execute requires inputTokenAccount to verify pre/post balance delta",
      );
    }
    execution = await executeForkOnlySwap({
      rpcUrl: endpoint.rpcUrl,
      validatedRoute,
      payerKeypair,
      inputTokenAccount,
      destinationTokenAccount,
      includeComputeBudget,
      fetchImpl,
    });
  }

  const report = stampLocalForkEvidence(
    {
      schemaVersion: JUPITER_REHEARSAL_SCHEMA_VERSION,
      rpcEndpoint: redactRpcUrlForLogs(endpoint.rpcUrl),
      routeSource: routeBundle ? "route-file" : redactRpcUrlForLogs(apiBaseUrl ?? ""),
      programCheck,
      routeSummary: {
        inputMint: validatedRoute.inputMint,
        outputMint: validatedRoute.outputMint,
        inAmount: validatedRoute.inAmount.toString(),
        outAmount: validatedRoute.outAmount.toString(),
        slippageBps: validatedRoute.slippageBps,
        minOutLamports: validatedRoute.minOutLamports.toString(),
        swapAccountCount: validatedRoute.swapInstruction.accounts.length,
        altCount: validatedRoute.addressLookupTableAddresses.length,
        routeSha256: validatedRoute.routeSha256,
      },
      dependencyCheck,
      simulation,
      execution,
    },
    {
      genesisHash: endpoint.genesisHash,
      forkSlot: programCheck.manifestForkSlot ?? currentSlot,
      now,
    },
  );

  return report;
}

function parseCliArgs(argv) {
  const opts = {
    rpcUrl: "http://127.0.0.1:8899",
    apiBaseUrl: null,
    routeFile: null,
    manifestDir: null,
    inputMint: null,
    outputMint: WSOL_MINT,
    amount: null,
    slippageBps: 300,
    userPublicKey: null,
    inputTokenAccount: null,
    destinationTokenAccount: null,
    allowedMissingPubkeys: [],
    execute: false,
    payerKeypairPath: null,
    outFile: null,
    help: false,
  };
  const requireArg = (flag, idx) => {
    const v = argv[idx + 1];
    if (v === undefined || v.startsWith("--")) {
      throw new JupiterRehearsalError("invalid-cli", `${flag} requires a value`);
    }
    return v;
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    switch (a) {
      case "--rpc":
        opts.rpcUrl = requireArg(a, i++);
        break;
      case "--api-url":
        opts.apiBaseUrl = requireArg(a, i++);
        break;
      case "--route-file":
        opts.routeFile = requireArg(a, i++);
        break;
      case "--manifest-dir":
        opts.manifestDir = requireArg(a, i++);
        break;
      case "--input-mint":
        opts.inputMint = requireArg(a, i++);
        break;
      case "--output-mint":
        opts.outputMint = requireArg(a, i++);
        break;
      case "--amount":
        opts.amount = requireArg(a, i++);
        break;
      case "--slippage-bps":
        opts.slippageBps = Number(requireArg(a, i++));
        break;
      case "--user":
        opts.userPublicKey = requireArg(a, i++);
        break;
      case "--input-ata":
        opts.inputTokenAccount = requireArg(a, i++);
        break;
      case "--dest-ata":
        opts.destinationTokenAccount = requireArg(a, i++);
        break;
      case "--allow-missing":
        opts.allowedMissingPubkeys.push(requireArg(a, i++));
        break;
      case "--execute":
        opts.execute = true;
        break;
      case "--payer-keypair":
        opts.payerKeypairPath = requireArg(a, i++);
        break;
      case "--out":
        opts.outFile = requireArg(a, i++);
        break;
      case "--help":
      case "-h":
        opts.help = true;
        break;
      default:
        throw new JupiterRehearsalError("invalid-cli", `unknown flag: ${a}`);
    }
  }
  return opts;
}

async function main() {
  const opts = parseCliArgs(process.argv.slice(2));
  if (opts.help) {
    console.log(
      [
        "Usage: node scripts/m1_fork/jupiter_rehearsal.mjs [options]",
        "  --rpc <url>             Local fork loopback RPC (default http://127.0.0.1:8899)",
        "  --api-url <url>         Jupiter v6 compatible API base URL (e.g. https://lite-api.jup.ag/swap/v1)",
        "  --route-file <path>     Offline JSON route bundle (alternative to --api-url)",
        "  --manifest-dir <dir>    Optional M1 fixture manifest directory to cross-check",
        "  --input-mint <pubkey>   Input (memecoin) mint address",
        "  --output-mint <pubkey>  Output mint (default WSOL)",
        "  --amount <u64>          Raw input token amount (required with --api-url)",
        "  --slippage-bps <int>    Max slippage bps (default 300)",
        "  --user <pubkey>         User / authority pubkey",
        "  --dest-ata <pubkey>     Destination WSOL token account",
        "  --input-ata <pubkey>    Input token account (required with --execute)",
        "  --allow-missing <pk>    Allow zero-lamport PDA pubkey to be absent (repeatable)",
        "  --execute               Submit swap tx on the local fork after simulation passes",
        "  --payer-keypair <path>  Local-fork-only 64-byte JSON keypair (required with --execute)",
        "  --out <path>            Write JSON evidence report to path",
      ].join("\n"),
    );
    return;
  }
  const routeBundle = opts.routeFile ? JSON.parse(readFileSync(opts.routeFile, "utf8")) : null;
  const payerKeypair = opts.payerKeypairPath ? loadLocalForkKeypair(opts.payerKeypairPath) : null;
  const report = await runJupiterRehearsal({
    rpcUrl: opts.rpcUrl,
    apiBaseUrl: opts.apiBaseUrl,
    routeBundle,
    manifestDir: opts.manifestDir,
    inputMint: opts.inputMint,
    outputMint: opts.outputMint,
    amount: opts.amount,
    slippageBps: opts.slippageBps,
    userPublicKey: opts.userPublicKey ?? payerKeypair?.publicKey,
    inputTokenAccount: opts.inputTokenAccount,
    destinationTokenAccount: opts.destinationTokenAccount,
    allowedMissingPubkeys: opts.allowedMissingPubkeys,
    execute: opts.execute,
    payerKeypair,
  });

  const serialized = JSON.stringify(report, null, 2);
  if (opts.outFile) {
    const abs = resolve(opts.outFile);
    mkdirSync(dirname(abs), { recursive: true });
    writeFileSync(abs, serialized + "\n", "utf8");
  }
  console.log(serialized);
}

const thisFile = fileURLToPath(import.meta.url);
if (process.argv[1] && resolve(process.argv[1]) === resolve(thisFile)) {
  main().catch((err) => {
    console.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  });
}
