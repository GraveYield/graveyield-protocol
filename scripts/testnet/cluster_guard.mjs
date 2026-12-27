// SPDX-License-Identifier: Apache-2.0
//
// cluster_guard.mjs — Solana Testnet Scope A cluster-identity, key-hygiene,
// and authorization guards (Roadmap v2.1 P4.5.1 / GY-TN-READINESS-001).
//
// Category A module: zero network calls on import. All public Testnet scripts
// must pass these fail-closed checks before issuing any RPC or transaction.

import { createHash } from "node:crypto";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../sdk/package.json", import.meta.url));
const { PublicKey } = require("@solana/web3.js");
import { NS3 } from "../devnet/ns3_identities.mjs";

/** Canonical Solana cluster genesis hashes. */
export const TESTNET_GENESIS_HASH = "4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY";
export const DEVNET_GENESIS_HASH = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";
export const MAINNET_GENESIS_HASH = "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d";

export const BPF_LOADER_UPGRADEABLE_PROGRAM_ID = "BPFLoaderUpgradeab1e11111111111111111111111";
export const PROTOCOL_CONFIG_SEED = "protocol_config";
export const PROTOCOL_TREASURY_SEED = "protocol_treasury";
/** Legacy 0-byte rent-exempt minimum (6,960 lamports/byte * 128B account overhead). */
export const ZERO_BYTE_RENT_EXEMPT_LAMPORTS = 890_880n;
/**
 * Solana Testnet 0-byte rent-exempt minimum verified live via
 * `getMinimumBalanceForRentExemption(0)` at slot 481381338 (2,575 lamports/byte * 128B).
 */
export const TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS = 329_600n;

/**
 * NS-3 Devnet public keys that MUST NEVER be reused on Solana Testnet (TN-D-4).
 */
export const FORBIDDEN_DEVNET_NS3_IDS = new Set(Object.values(NS3));

/**
 * Pinned external Mainnet program IDs checked read-only (B-RO) on Testnet
 * to assess Scope C feasibility (GY-TN-READINESS-001 §3).
 */
export const TESTNET_EXTERNAL_PROGRAM_PROBES = [
  { label: "raydium_v4", programId: "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8" },
  { label: "jupiter_v6", programId: "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4" },
  { label: "openbook_v1", programId: "srmqPvymJeFKQ4zGQed1GFppgkRHL9kaELCbyksJtPX" },
  { label: "uncx_locker", programId: "LockrWmn6K5twhz3y9w1dQERbmgSaRkfnTeTKbpofwE" },
];

export class TestnetGuardError extends Error {
  constructor(code, message, details = {}) {
    super(`testnet-guard(${code}): ${message}`);
    this.name = "TestnetGuardError";
    this.code = code;
    this.details = details;
  }
}

/**
 * Fail-closed cluster-identity guard: rejects Mainnet-Beta, Devnet, or any
 * unknown genesis hash.
 */
export function assertTestnetGenesisHash(genesisHash) {
  if (typeof genesisHash !== "string" || genesisHash.trim().length === 0) {
    throw new TestnetGuardError("MISSING_GENESIS_HASH", "Genesis hash is empty or missing.");
  }
  const actual = genesisHash.trim();
  if (actual === MAINNET_GENESIS_HASH) {
    throw new TestnetGuardError(
      "WRONG_CLUSTER_MAINNET",
      "Refusing to run Testnet tooling against Solana Mainnet-Beta.",
      { actual, expected: TESTNET_GENESIS_HASH },
    );
  }
  if (actual === DEVNET_GENESIS_HASH) {
    throw new TestnetGuardError(
      "WRONG_CLUSTER_DEVNET",
      "Refusing to run Testnet tooling against Solana Devnet.",
      { actual, expected: TESTNET_GENESIS_HASH },
    );
  }
  if (actual !== TESTNET_GENESIS_HASH) {
    throw new TestnetGuardError(
      "WRONG_CLUSTER_UNKNOWN",
      `Genesis hash mismatch: got ${actual}, expected Solana Testnet (${TESTNET_GENESIS_HASH}).`,
      { actual, expected: TESTNET_GENESIS_HASH },
    );
  }
  return actual;
}

/**
 * Fail-closed RPC URL guard (TN-D-5): rejects Mainnet/Devnet URLs and non-HTTPS
 * remote endpoints (loopback HTTP allowed strictly for local offline tests).
 */
export function assertTestnetRpcUrl(rpcUrl, { allowLoopback = false } = {}) {
  if (typeof rpcUrl !== "string" || rpcUrl.trim().length === 0) {
    throw new TestnetGuardError("MISSING_RPC_URL", "Testnet RPC URL is required (TN-D-5).");
  }
  let parsed;
  try {
    parsed = new URL(rpcUrl.trim());
  } catch {
    throw new TestnetGuardError("INVALID_RPC_URL", `Malformed RPC URL: ${rpcUrl}`);
  }
  const host = parsed.hostname.toLowerCase();
  const full = parsed.href.toLowerCase();
  const isLoopback = host === "127.0.0.1" || host === "localhost" || host === "::1";
  if (
    parsed.protocol !== "https:" &&
    !(allowLoopback && isLoopback && parsed.protocol === "http:")
  ) {
    throw new TestnetGuardError(
      "INSECURE_RPC_URL",
      `Testnet RPC URL must use HTTPS (got ${parsed.protocol}).`,
      { protocol: parsed.protocol, host },
    );
  }
  if (full.includes("mainnet") || full.includes("devnet")) {
    throw new TestnetGuardError(
      "FORBIDDEN_CLUSTER_URL",
      `Refusing RPC URL referencing non-Testnet cluster: ${host}`,
      { host },
    );
  }
  return parsed.href;
}

/**
 * Fail-closed Owner authorization gate (GY-TN-READINESS-001 §2):
 *   - B-RO requires GY_TESTNET_TND1_AUTHORIZED=YES
 *   - B-SC requires GY_TESTNET_TND1_AUTHORIZED=YES AND GY_TESTNET_BSC_AUTHORIZED=YES
 */
export function assertTestnetAuthorization({ mode, env = process.env }) {
  if (mode !== "B-RO" && mode !== "B-SC") {
    throw new TestnetGuardError("INVALID_AUTH_MODE", `Unsupported authorization mode: ${mode}`);
  }
  if (env.GY_TESTNET_TND1_AUTHORIZED !== "YES") {
    throw new TestnetGuardError(
      "MISSING_TND1_AUTH",
      "Public Testnet access requires explicit Owner TN-D-1 authorization (GY_TESTNET_TND1_AUTHORIZED=YES).",
      { mode },
    );
  }
  if (mode === "B-SC" && env.GY_TESTNET_BSC_AUTHORIZED !== "YES") {
    throw new TestnetGuardError(
      "MISSING_BSC_AUTH",
      "State-changing Testnet execution requires explicit Owner TN-BSC-GATES authorization (GY_TESTNET_BSC_AUTHORIZED=YES).",
      { mode },
    );
  }
  return true;
}

/**
 * Fail-closed Testnet identity & key-separation guard (TN-D-4 & ORACLE-003):
 *   - All required roles must be valid canonical base58 public keys.
 *   - Zero reuse of NS-3 Devnet keys/program IDs.
 *   - Strict separation between program IDs, governance authority, and the 3 oracle domains.
 */
export function assertDistinctTestnetIdentities(identities) {
  const requiredRoles = [
    "scannerProgramId",
    "vaultProgramId",
    "governanceAuthority",
    "activityOracle",
    "launchPriceOracle",
    "snapshotOracle",
  ];
  const parsed = {};
  const seen = new Map();

  for (const role of requiredRoles) {
    const raw = identities?.[role];
    if (typeof raw !== "string" || raw.trim().length === 0) {
      throw new TestnetGuardError("MISSING_IDENTITY", `Missing required Testnet role: ${role}`, {
        role,
      });
    }
    let pk;
    try {
      pk = new PublicKey(raw.trim());
    } catch {
      throw new TestnetGuardError(
        "INVALID_PUBKEY",
        `Invalid base58 public key for ${role}: ${raw}`,
        {
          role,
        },
      );
    }
    const canonical = pk.toBase58();
    if (canonical === PublicKey.default.toBase58()) {
      throw new TestnetGuardError(
        "ZERO_PUBKEY",
        `Zero/default public key is forbidden for ${role}.`,
        {
          role,
        },
      );
    }
    if (FORBIDDEN_DEVNET_NS3_IDS.has(canonical)) {
      throw new TestnetGuardError(
        "DEVNET_KEY_REUSE",
        `Role ${role} reuses NS-3 Devnet key ${canonical}; TN-D-4 requires fresh dedicated Testnet keys.`,
        { role, pubkey: canonical },
      );
    }
    if (seen.has(canonical)) {
      throw new TestnetGuardError(
        "DUPLICATE_ROLE_KEY",
        `Role ${role} duplicates key ${canonical} already assigned to ${seen.get(canonical)}.`,
        { role, existingRole: seen.get(canonical), pubkey: canonical },
      );
    }
    seen.set(canonical, role);
    parsed[role] = pk;
  }

  return parsed;
}

/**
 * Fail-closed fee-payer hygiene guard (TN-D-4): rejects NS-3 Devnet keys
 * (including NS3.deployer) or the zero/default pubkey as Testnet fee payer.
 */
export function assertNonDevnetPayer(payerPubkey) {
  const pk = payerPubkey instanceof PublicKey ? payerPubkey : new PublicKey(String(payerPubkey));
  const canonical = pk.toBase58();
  if (canonical === PublicKey.default.toBase58()) {
    throw new TestnetGuardError("ZERO_PUBKEY", "Zero/default public key is forbidden for payer.");
  }
  if (FORBIDDEN_DEVNET_NS3_IDS.has(canonical)) {
    throw new TestnetGuardError(
      "DEVNET_KEY_REUSE",
      `Fee payer reuses NS-3 Devnet key ${canonical}; TN-D-4 requires a fresh dedicated Testnet payer.`,
      { role: "payer", pubkey: canonical },
    );
  }
  return pk;
}

/** Synchronous PDA derivation mirroring scripts/devnet/ns3_identities.mjs. */
export function findProgramAddressSync(seeds, programId) {
  for (let bump = 255; bump >= 0; bump--) {
    const digest = createHash("sha256")
      .update(
        Buffer.concat([
          ...seeds,
          Buffer.from([bump]),
          programId.toBytes(),
          Buffer.from("ProgramDerivedAddress", "utf8"),
        ]),
      )
      .digest();
    if (!PublicKey.isOnCurve(digest)) {
      return [new PublicKey(digest), bump];
    }
  }
  throw new Error("unable to find program address: no off-curve bump found");
}

export function protocolConfigPda(programId) {
  return findProgramAddressSync([Buffer.from(PROTOCOL_CONFIG_SEED, "utf8")], programId)[0];
}

export function protocolTreasuryPda(vaultProgramId) {
  return findProgramAddressSync([Buffer.from(PROTOCOL_TREASURY_SEED, "utf8")], vaultProgramId)[0];
}

export function programDataPda(programId) {
  return findProgramAddressSync(
    [programId.toBytes()],
    new PublicKey(BPF_LOADER_UPGRADEABLE_PROGRAM_ID),
  )[0];
}
