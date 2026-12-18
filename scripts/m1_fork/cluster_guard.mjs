// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §1.1 & §7.8 — Local Mainnet-fork cluster identity & fail-closed
// safety guards.
//
// Ensures no M1 local-fork script, fixture loader, or lifecycle runner can ever
// accidentally target live Mainnet-Beta or live Devnet, or reference retired
// legacy program IDs. Every emitted M1 artifact is stamped explicitly with
// `environment: "local-mainnet-fork"` and `liveMainnetMutation: false`.

export const LOCAL_MAINNET_FORK_CLUSTER = "local-mainnet-fork";

/** Canonical Solana Mainnet-Beta genesis hash (MUST NEVER be mutated by M1). */
export const MAINNET_BETA_GENESIS_HASH = "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d";

/** Canonical Solana Devnet genesis hash (MUST NOT be mistaken for local fork). */
export const DEVNET_GENESIS_HASH = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";

/** Real Mainnet Raydium AMM V4 program ID (loaded into local fork at this exact address). */
export const MAINNET_RAYDIUM_V4_PROGRAM_ID = "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8";

/** Real Mainnet Jupiter v6 aggregator program ID (loaded into local fork at this exact address). */
export const MAINNET_JUPITER_V6_PROGRAM_ID = "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4";

/** Canonical Wrapped SOL mint (D-01 M1 quote side). */
export const WSOL_MINT = "So11111111111111111111111111111111111111112";

/** D5-verified Raydium AMM V4 FISHIN/WSOL pool (D-01 compliant: pc_mint == WSOL). */
export const D5_FISHIN_WSOL_POOL = "B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP";

/** Active NS-3 GraveScanner & GraveVault program IDs (DR-002). */
export const ACTIVE_SCANNER_PROGRAM_ID = "EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL";
export const ACTIVE_VAULT_PROGRAM_ID = "7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya";

/** Retired legacy program IDs that MUST NEVER be used in M1 runs. */
export const RETIRED_PROGRAM_IDS = Object.freeze(
  new Set([
    "Bd5smhQgMrvcRw9j659MNTKySpBJsKZLBKtinCAGs7rg",
    "HUyoG5vUmYZJDjdBCxRLLAfm98vEXh63WL3pLARox3v6",
  ]),
);

const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "::1", "[::1]"]);

export class LocalForkGuardError extends Error {
  constructor(code, message) {
    super(`local-fork-guard(${code}): ${message}`);
    this.name = "LocalForkGuardError";
    this.code = code;
  }
}

/**
 * Verify that `rpcUrl` targets a local loopback endpoint only.
 * Fails closed on any non-loopback hostname (including public/private Mainnet
 * or Devnet RPCs) or non-HTTP(S) scheme.
 */
export function assertLoopbackRpcUrl(rpcUrl) {
  if (typeof rpcUrl !== "string" || rpcUrl.trim().length === 0) {
    throw new LocalForkGuardError("invalid-rpc-url", "RPC URL must be a non-empty string");
  }
  let parsed;
  try {
    parsed = new URL(rpcUrl);
  } catch {
    throw new LocalForkGuardError("invalid-rpc-url", `RPC URL is not a valid URL: ${rpcUrl}`);
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new LocalForkGuardError(
      "invalid-rpc-scheme",
      `RPC URL must use http: or https:, got ${parsed.protocol}`,
    );
  }
  const host = parsed.hostname.toLowerCase();
  if (!LOOPBACK_HOSTS.has(host)) {
    throw new LocalForkGuardError(
      "non-loopback-rpc",
      `local-mainnet-fork refuses non-loopback RPC host "${host}" — use http://127.0.0.1:<port>`,
    );
  }
  return parsed.toString();
}

/**
 * Verify that a validator's genesis hash is NOT live Mainnet-Beta or live Devnet.
 */
export function assertLocalForkGenesisHash(genesisHash) {
  if (typeof genesisHash !== "string" || genesisHash.trim().length < 32) {
    throw new LocalForkGuardError(
      "invalid-genesis-hash",
      `genesisHash must be a non-empty base58 string, got ${JSON.stringify(genesisHash)}`,
    );
  }
  const trimmed = genesisHash.trim();
  if (trimmed === MAINNET_BETA_GENESIS_HASH) {
    throw new LocalForkGuardError(
      "live-mainnet-refused",
      `refusing to run local-mainnet-fork action against live Mainnet-Beta genesis ${MAINNET_BETA_GENESIS_HASH}`,
    );
  }
  if (trimmed === DEVNET_GENESIS_HASH) {
    throw new LocalForkGuardError(
      "live-devnet-refused",
      `refusing to run local-mainnet-fork action against live Devnet genesis ${DEVNET_GENESIS_HASH}`,
    );
  }
  return trimmed;
}

/**
 * Reject retired legacy GraveScanner/GraveVault program IDs fail-closed.
 */
export function assertNotRetiredProgramId(programId, label = "programId") {
  if (typeof programId !== "string" || programId.trim().length === 0) {
    throw new LocalForkGuardError("invalid-program-id", `${label} must be a non-empty string`);
  }
  if (RETIRED_PROGRAM_IDS.has(programId.trim())) {
    throw new LocalForkGuardError(
      "retired-program-id",
      `${label} uses retired legacy program ID ${programId.trim()}`,
    );
  }
  return programId.trim();
}

/**
 * Redact embedded API keys or credentials from an RPC URL before logging.
 */
export function redactRpcUrlForLogs(rpcUrl) {
  try {
    const parsed = new URL(rpcUrl);
    return `${parsed.protocol}//${parsed.host}`;
  } catch {
    return "<unparseable-rpc-url>";
  }
}

/**
 * Query a local-fork RPC endpoint's `getGenesisHash` and fail closed unless
 * the URL is loopback AND the genesis hash is neither live Mainnet nor Devnet.
 */
export async function assertLiveForkEndpoint(rpcUrl, fetchImpl = globalThis.fetch) {
  const normalizedUrl = assertLoopbackRpcUrl(rpcUrl);
  if (typeof fetchImpl !== "function") {
    throw new LocalForkGuardError("missing-fetch", "fetch implementation unavailable");
  }
  const res = await fetchImpl(normalizedUrl, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "getGenesisHash", params: [] }),
  });
  if (!res.ok) {
    throw new LocalForkGuardError(
      "rpc-http-error",
      `getGenesisHash failed with HTTP ${res.status}`,
    );
  }
  const json = await res.json();
  if (json.error || typeof json.result !== "string") {
    throw new LocalForkGuardError(
      "rpc-error",
      `getGenesisHash returned invalid response: ${JSON.stringify(json.error ?? json)}`,
    );
  }
  const genesisHash = assertLocalForkGenesisHash(json.result);
  return { rpcUrl: normalizedUrl, genesisHash };
}

/**
 * Stamp an M1 evidence or report payload with unambiguous local-Mainnet-fork
 * provenance (GY-M1-SPEC-001 §1.1).
 */
export function stampLocalForkEvidence(payload, { genesisHash, forkSlot, now = new Date() }) {
  const verifiedGenesis = assertLocalForkGenesisHash(genesisHash);
  if (!Number.isSafeInteger(forkSlot) || forkSlot <= 0) {
    throw new LocalForkGuardError(
      "invalid-fork-slot",
      `forkSlot must be a positive integer, got ${String(forkSlot)}`,
    );
  }
  return {
    ...payload,
    environment: LOCAL_MAINNET_FORK_CLUSTER,
    liveMainnetMutation: false,
    forkProvenance: {
      cluster: LOCAL_MAINNET_FORK_CLUSTER,
      genesisHash: verifiedGenesis,
      forkSlot,
      stampedAtIso: now.toISOString(),
    },
  };
}
