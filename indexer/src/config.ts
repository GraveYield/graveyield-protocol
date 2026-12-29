// SPDX-License-Identifier: Apache-2.0
//
// Phase 9 indexer configuration.
//
// The indexer reads its configuration from environment variables with
// safe defaults. Under Q-05 / D-09 (GY-M1-SPEC-001 §3, §7.3), `grave-indexer`
// is the sole canonical discovery and C1 evidence pipeline:
//
//   * RPC_URL — the Solana RPC endpoint (devnet or mainnet-beta)
//   * SCANNER_PROGRAM_ID — the on-chain GraveScanner program ID
//   * CANONICAL_C1_EVIDENCE_DIR — directory containing canonical `grave-indexer`
//     signed C1 EvidenceBundle JSON files (`evidence-<pool>.json`)
//   * ACTIVITY_ORACLE_PUBLIC_KEY — expected canonical C1 oracle public key
//     (public data only; no secret key needed here)
//   * ALLOW_LEGACY_LOCAL_C1_SIGNING — explicit opt-in ("true") to allow legacy
//     local signing via ACTIVITY_ORACLE_KEY (default false; fail-closed for M1)
//   * MIN_TVL_LAMPORTS — the local TVL floor (defaults to the spec default)
//   * MAX_CANDIDATES_PER_CYCLE — how many candidates to submit per scan
//   * POLL_INTERVAL_MS — how often to re-scan

import { PublicKey } from "@solana/web3.js";
import bs58 from "bs58";
import nacl from "tweetnacl";

/** NS-3 GraveScanner program ID (assigned, DR-002; deployment pending). */
export const DEVNET_SCANNER_PROGRAM_ID = new PublicKey(
  "EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL",
);

/** NS-3 GraveVault program ID (assigned, DR-002; deployment pending). */
export const DEVNET_VAULT_PROGRAM_ID = new PublicKey(
  "7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya",
);

/** Spec default: minimum TVL in lamports (0.5 SOL). */
export const DEFAULT_MIN_TVL_LAMPORTS = 500_000_000n;

/** Spec default: inactivity threshold in seconds (90 days). */
export const DEFAULT_INACTIVITY_SECONDS = 7_776_000n;

/** Spec default: price collapse in bps (99% = 9,900). */
export const DEFAULT_PRICE_COLLAPSE_BPS = 9_900;

/** Spec default: LP burn dust threshold (1,000 raw LP tokens). */
export const DEFAULT_LP_BURN_DUST_THRESHOLD = 1_000n;

/** Spec default: minimum epoch confirmation (2 consecutive epochs). */
export const DEFAULT_MIN_EPOCH_CONFIRMATION = 2n;

/**
 * D-01 M1 sourcing enforcement default — ON for the M1 milestone.
 * The exact predicate: exactly one WSOL mint, WSOL on pc_mint (quote
 * side), coin_mint non-WSOL. Disable ONLY for non-M1 operation.
 */
export const DEFAULT_M1_SOURCING_ENFORCED = true;

/**
 * Q-05 / D-09 canonical C1 enforcement default — legacy local C1 signing is
 * OFF by default so `graveyield-protocol/indexer` consumes canonical
 * `grave-indexer` C1 evidence bundles rather than holding oracle secret keys.
 */
export const DEFAULT_ALLOW_LEGACY_LOCAL_C1_SIGNING = false;

/** Indexer configuration — read from env with safe defaults. */
export interface IndexerConfig {
  /** Solana RPC endpoint. */
  rpcUrl: string;
  /** Cluster identifier (supports local-mainnet-fork for M1 §7.8). */
  cluster: "devnet" | "mainnet-beta" | "local-mainnet-fork";
  /** GraveScanner program ID. */
  scannerProgramId: PublicKey;
  /** GraveVault program ID (read-only — for ProtocolConfig decoding). */
  vaultProgramId: PublicKey;
  /**
   * Directory containing canonical `grave-indexer` C1 EvidenceBundle JSON
   * files (`evidence-<poolAddress>.json`). Preferred Q-05 evidence source.
   */
  canonicalC1EvidenceDir?: string | null;
  /**
   * Explicit opt-in to allow legacy local C1 signing via `activityOracleSecretKey`
   * / `opts.oracleKeypair`. Default `false` (Q-05 fail-closed).
   */
  allowLegacyLocalC1Signing?: boolean;
  /** Activity oracle Ed25519 secret key (legacy opt-in only; null under Q-05). */
  activityOracleSecretKey: Uint8Array | null;
  /** Expected activity oracle public key (public data only). */
  activityOraclePublicKey: PublicKey;
  /** Local TVL floor in lamports (defaults to spec). */
  minTvlLamports: bigint;
  /** Local inactivity threshold in seconds (defaults to spec). */
  inactivitySeconds: bigint;
  /** Local price collapse threshold in bps (defaults to spec). */
  priceCollapseBps: number;
  /** Local LP burn dust threshold (defaults to spec). */
  lpBurnDustThreshold: bigint;
  /** Max candidates to submit per scan cycle. */
  maxCandidatesPerCycle: number;
  /** Polling interval in milliseconds. */
  pollIntervalMs: number;
  /** Max pools to enumerate per scan (Raydium V4 has thousands). */
  maxPoolsPerScan: number;
  /** Signature scan limit for deriveLastSwapV4. */
  signatureScanLimit: number;
  /**
   * D-01 M1 WSOL quote-side sourcing enforcement (default true).
   * Enforced at the discovery gate, the candidate-queue choke point and
   * submission. Set false ONLY for non-M1 operation.
   */
  m1SourcingEnforced?: boolean;
}

/**
 * Load configuration from environment variables.
 *
 * Optional env:
 *   - RPC_URL (defaults to devnet)
 *   - CANONICAL_C1_EVIDENCE_DIR (directory of canonical `grave-indexer` C1 bundles)
 *   - ACTIVITY_ORACLE_PUBLIC_KEY (base58 expected canonical C1 oracle public key)
 *   - ALLOW_LEGACY_LOCAL_C1_SIGNING (exact string "true" opts into legacy local
 *     signing; anything else keeps Q-05 canonical-only enforcement active)
 *   - ACTIVITY_ORACLE_KEY (legacy opt-in only; ignored unless
 *     ALLOW_LEGACY_LOCAL_C1_SIGNING="true")
 *   - SCANNER_PROGRAM_ID (defaults to devnet)
 *   - CLUSTER (defaults to "devnet")
 *   - MIN_TVL_LAMPORTS (defaults to spec)
 *   - MAX_CANDIDATES_PER_CYCLE (defaults to 5)
 *   - POLL_INTERVAL_MS (defaults to 300000 = 5 minutes)
 *   - MAX_POOLS_PER_SCAN (defaults to 1000)
 *   - SIGNATURE_SCAN_LIMIT (defaults to 1000)
 *   - M1_SOURCING_ENFORCED (defaults to "true"; set "false" only for
 *     non-M1 operation — disables the D-01 WSOL quote-side sourcing gate)
 */
const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "::1", "[::1]"]);

/**
 * Fail-closed M1 §7.8 guard: when `CLUSTER=local-mainnet-fork`, refuse any
 * non-loopback RPC URL so local-fork runs can never target live Mainnet/Devnet.
 */
export function assertLoopbackRpcUrl(rpcUrl: string): void {
  let parsed: URL;
  try {
    parsed = new URL(rpcUrl);
  } catch {
    throw new Error(
      "local-mainnet-fork requires a valid loopback RPC_URL (e.g. http://127.0.0.1:8899)",
    );
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new Error(`local-mainnet-fork RPC_URL must use http(s), got: ${parsed.protocol}`);
  }
  if (!LOOPBACK_HOSTS.has(parsed.hostname.toLowerCase())) {
    throw new Error(
      `local-mainnet-fork refuses non-loopback RPC_URL host "${parsed.hostname}" — use http://127.0.0.1:<port>`,
    );
  }
}

export function loadConfig(): IndexerConfig {
  const clusterEnv = process.env.CLUSTER ?? "devnet";
  const cluster: "devnet" | "mainnet-beta" | "local-mainnet-fork" =
    clusterEnv === "mainnet-beta"
      ? "mainnet-beta"
      : clusterEnv === "local-mainnet-fork"
        ? "local-mainnet-fork"
        : "devnet";
  const rawRpcUrl = process.env.RPC_URL?.trim();
  const rpcUrl =
    rawRpcUrl && rawRpcUrl.length > 0
      ? rawRpcUrl
      : cluster === "local-mainnet-fork"
        ? "http://127.0.0.1:8899"
        : "https://api.devnet.solana.com";
  if (cluster === "local-mainnet-fork") {
    assertLoopbackRpcUrl(rpcUrl);
  }

  const scannerProgramId = process.env.SCANNER_PROGRAM_ID
    ? new PublicKey(process.env.SCANNER_PROGRAM_ID)
    : DEVNET_SCANNER_PROGRAM_ID;
  const vaultProgramId = DEVNET_VAULT_PROGRAM_ID;

  const canonicalC1EvidenceDir =
    process.env.CANONICAL_C1_EVIDENCE_DIR && process.env.CANONICAL_C1_EVIDENCE_DIR.trim() !== ""
      ? process.env.CANONICAL_C1_EVIDENCE_DIR.trim()
      : null;

  // Q-05 / D-09: anything other than exact "true" disables local C1 signing.
  const allowLegacyLocalC1Signing =
    process.env.ALLOW_LEGACY_LOCAL_C1_SIGNING === "true"
      ? true
      : DEFAULT_ALLOW_LEGACY_LOCAL_C1_SIGNING;

  let activityOracleSecretKey: Uint8Array | null = null;
  let activityOraclePublicKey: PublicKey = PublicKey.default;

  const oraclePubkeyEnv = process.env.ACTIVITY_ORACLE_PUBLIC_KEY?.trim();
  if (oraclePubkeyEnv) {
    const parsedOracle = new PublicKey(oraclePubkeyEnv);
    if (parsedOracle.equals(PublicKey.default)) {
      throw new Error("ACTIVITY_ORACLE_PUBLIC_KEY must not be the default all-zero pubkey");
    }
    activityOraclePublicKey = parsedOracle;
  }

  const oracleKeyEnv = process.env.ACTIVITY_ORACLE_KEY;
  if (oracleKeyEnv) {
    if (!allowLegacyLocalC1Signing) {
      console.warn(
        "ACTIVITY_ORACLE_KEY ignored under Q-05 canonical C1 enforcement — " +
          "provide CANONICAL_C1_EVIDENCE_DIR (grave-indexer) or set ALLOW_LEGACY_LOCAL_C1_SIGNING=true",
      );
    } else {
      try {
        const decoded = bs58.decode(oracleKeyEnv);
        if (decoded.length === 32) {
          activityOracleSecretKey = new Uint8Array(decoded);
          const kp = nacl.sign.keyPair.fromSecretKey(activityOracleSecretKey);
          activityOraclePublicKey = new PublicKey(kp.publicKey);
        } else {
          console.warn(
            `ACTIVITY_ORACLE_KEY is ${decoded.length} bytes (expected 32); running in discovery-only mode`,
          );
        }
      } catch {
        console.warn("ACTIVITY_ORACLE_KEY is not valid base58; running in discovery-only mode");
      }
    }
  }

  return {
    rpcUrl,
    cluster,
    scannerProgramId,
    vaultProgramId,
    canonicalC1EvidenceDir,
    allowLegacyLocalC1Signing,
    activityOracleSecretKey,
    activityOraclePublicKey,
    minTvlLamports: process.env.MIN_TVL_LAMPORTS
      ? BigInt(process.env.MIN_TVL_LAMPORTS)
      : DEFAULT_MIN_TVL_LAMPORTS,
    inactivitySeconds: process.env.INACTIVITY_SECONDS
      ? BigInt(process.env.INACTIVITY_SECONDS)
      : DEFAULT_INACTIVITY_SECONDS,
    priceCollapseBps: process.env.PRICE_COLLAPSE_BPS
      ? parseInt(process.env.PRICE_COLLAPSE_BPS, 10)
      : DEFAULT_PRICE_COLLAPSE_BPS,
    lpBurnDustThreshold: process.env.LP_BURN_DUST_THRESHOLD
      ? BigInt(process.env.LP_BURN_DUST_THRESHOLD)
      : DEFAULT_LP_BURN_DUST_THRESHOLD,
    maxCandidatesPerCycle: process.env.MAX_CANDIDATES_PER_CYCLE
      ? parseInt(process.env.MAX_CANDIDATES_PER_CYCLE, 10)
      : 5,
    pollIntervalMs: process.env.POLL_INTERVAL_MS
      ? parseInt(process.env.POLL_INTERVAL_MS, 10)
      : 300_000,
    maxPoolsPerScan: process.env.MAX_POOLS_PER_SCAN
      ? parseInt(process.env.MAX_POOLS_PER_SCAN, 10)
      : 1000,
    signatureScanLimit: process.env.SIGNATURE_SCAN_LIMIT
      ? parseInt(process.env.SIGNATURE_SCAN_LIMIT, 10)
      : 1000,
    // D-01 M1 sourcing: anything other than the exact string "false"
    // (including unset, empty, or an unrecognized value) enforces — fail
    // closed on configuration ambiguity.
    m1SourcingEnforced:
      process.env.M1_SOURCING_ENFORCED === "false" ? false : DEFAULT_M1_SOURCING_ENFORCED,
  };
}
