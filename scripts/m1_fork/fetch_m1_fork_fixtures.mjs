#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §1.1 & §2.1 — Operator-only Mainnet-Beta fixture fetcher for
// the M1 local Mainnet-fork validator (`scripts/m1_fork/start_local_fork.sh`).
//
// OPERATOR BOUNDARY:
//   Only the sole operator (`sethoshi18`) runs this script against a live
//   Mainnet-Beta RPC endpoint. All fetched files are written under
//   `scripts/m1_fork/fixtures/` (gitignored) with pinned SHA-256 digests in
//   `manifest.json`.
//
// What it fetches & cross-validates fail-closed:
//   - Program ELFs (.so):
//       1. Raydium AMM V4 (`675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`)
//       2. OpenBook / Serum market program (read from pool AmmInfo@560)
//       3. Jupiter v6 (`JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4`)
//   - Pool & dependency accounts (solana-test-validator `--account` JSON):
//       pool (752-byte AmmInfo, D-01 verified: pc_mint == WSOL, coin_mint != WSOL),
//       coin_vault, pc_vault, coin_mint, pc_mint, lp_mint, open_orders,
//       target_orders, serum market, bids, asks, event_queue,
//       market_coin_vault, market_pc_vault.
//
// Usage:
//   RPC_URL=<mainnet-rpc> node scripts/m1_fork/fetch_m1_fork_fixtures.mjs [--pool <pubkey>] [--out <dir>] [--force]

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import {
  D5_FISHIN_WSOL_POOL,
  LOCAL_MAINNET_FORK_CLUSTER,
  MAINNET_BETA_GENESIS_HASH,
  MAINNET_JUPITER_V6_PROGRAM_ID,
  MAINNET_RAYDIUM_V4_PROGRAM_ID,
  WSOL_MINT,
  redactRpcUrlForLogs,
} from "./cluster_guard.mjs";
import {
  M1_FIXTURE_MANIFEST_SCHEMA_VERSION,
  RAYDIUM_AMM_INFO_SIZE,
  RAYDIUM_AMM_OFFSETS,
  base58Encode,
  sha256Hex,
  validateFixtureManifest,
} from "./fixture_manifest.mjs";

const __dirname = dirname(fileURLToPath(import.meta.url));
const DEFAULT_OUT_DIR = join(__dirname, "fixtures");
const TOKEN_PROGRAM = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

const SERUM_OFFSETS = Object.freeze({
  COIN_MINT: 53,
  PC_MINT: 85,
  COIN_VAULT: 117,
  PC_VAULT: 165,
  EVENT_Q: 253,
  BIDS: 285,
  ASKS: 317,
});

function parseCliArgs(argv) {
  let poolAddress = D5_FISHIN_WSOL_POOL;
  let outDir = DEFAULT_OUT_DIR;
  let force = false;
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--pool" && argv[i + 1]) {
      poolAddress = argv[++i];
    } else if (argv[i] === "--out" && argv[i + 1]) {
      outDir = resolve(argv[++i]);
    } else if (argv[i] === "--force") {
      force = true;
    } else if (argv[i] === "--help" || argv[i] === "-h") {
      console.log(
        "Usage: RPC_URL=<mainnet-rpc> node scripts/m1_fork/fetch_m1_fork_fixtures.mjs [--pool <pubkey>] [--out <dir>] [--force]",
      );
      process.exit(0);
    }
  }
  return { poolAddress, outDir, force };
}

function pk(buf, off) {
  return base58Encode(buf.subarray(off, off + 32));
}

function createRpcClient(rpcUrl) {
  let calls = 0;
  return async function rpc(method, params) {
    calls++;
    if (calls > 1) await new Promise((r) => setTimeout(r, 300));
    for (let attempt = 1; attempt <= 4; attempt++) {
      let res;
      try {
        res = await fetch(rpcUrl, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ jsonrpc: "2.0", id: calls, method, params }),
        });
      } catch (err) {
        if (attempt === 4) {
          throw new Error(
            `RPC ${method} failed against ${redactRpcUrlForLogs(rpcUrl)}: ${err instanceof Error ? err.name : "network error"}`,
          );
        }
        await new Promise((r) => setTimeout(r, 1500 * attempt));
        continue;
      }
      if (res.status === 429 || res.status >= 500) {
        if (attempt === 4) throw new Error(`RPC ${method} HTTP ${res.status} after retries`);
        await new Promise((r) => setTimeout(r, 2000 * attempt));
        continue;
      }
      if (!res.ok) {
        throw new Error(`RPC ${method} HTTP ${res.status}`);
      }
      const json = await res.json();
      if (json.error) throw new Error(`RPC ${method} error: ${JSON.stringify(json.error)}`);
      return json.result;
    }
  };
}

async function fetchAccount(rpc, pubkey) {
  const result = await rpc("getAccountInfo", [
    pubkey,
    { encoding: "base64", commitment: "finalized" },
  ]);
  if (!result || !result.value) return null;
  const v = result.value;
  return {
    pubkey,
    slot: result.context?.slot ?? 0,
    lamports: v.lamports,
    owner: v.owner,
    executable: Boolean(v.executable),
    rentEpoch: normalizeRentEpoch(v.rentEpoch),
    dataBase64: v.data[0],
    data: Buffer.from(v.data[0], "base64"),
  };
}

async function fetchProgramElf(rpc, programId, label) {
  const prog = await fetchAccount(rpc, programId);
  if (!prog) throw new Error(`${label} program ${programId} not found`);
  if (
    prog.data.length > 1024 &&
    prog.data[0] === 0x7f &&
    prog.data[1] === 0x45 &&
    prog.data[2] === 0x4c &&
    prog.data[3] === 0x46
  ) {
    return prog.data;
  }
  if (prog.data.length < 36) {
    throw new Error(`${label}: program account too small (${prog.data.length} bytes)`);
  }
  const programDataPubkey = pk(prog.data, 4);
  const programData = await fetchAccount(rpc, programDataPubkey);
  if (!programData) {
    throw new Error(`${label}: programdata account ${programDataPubkey} not found`);
  }
  let elfOffset = -1;
  for (let i = 0; i < Math.min(256, programData.data.length - 4); i++) {
    if (
      programData.data[i] === 0x7f &&
      programData.data[i + 1] === 0x45 &&
      programData.data[i + 2] === 0x4c &&
      programData.data[i + 3] === 0x46
    ) {
      elfOffset = i;
      break;
    }
  }
  if (elfOffset < 0) {
    throw new Error(`${label}: ELF magic not found in programdata ${programDataPubkey}`);
  }
  return programData.data.subarray(elfOffset);
}

/**
 * Normalize Solana `rentEpoch` to a JS safe non-negative integer (`u64` in Rust
 * serde_json). Mainnet rent-exempt accounts return `u64::MAX`
 * (`18446744073709551615`), which JS `JSON.parse` rounds to the float
 * `1.8446744073709552e+19` and `solana-test-validator --account` rejects.
 */
export function normalizeRentEpoch(rawRentEpoch) {
  if (Number.isSafeInteger(rawRentEpoch) && rawRentEpoch >= 0) {
    return rawRentEpoch;
  }
  return 0;
}

export function serializeAccountFixture(acct) {
  if (!Number.isSafeInteger(acct.lamports) || acct.lamports < 0) {
    throw new Error(`Invalid lamports for ${String(acct.pubkey)}: ${String(acct.lamports)}`);
  }
  const payload = {
    pubkey: acct.pubkey,
    account: {
      lamports: acct.lamports,
      data: [acct.dataBase64, "base64"],
      owner: acct.owner,
      executable: Boolean(acct.executable),
      rentEpoch: normalizeRentEpoch(acct.rentEpoch),
    },
  };
  return `${JSON.stringify(payload, null, 2)}\n`;
}

function writeAccountFixture(outDir, label, acct) {
  const relFile = join("accounts", `${label}.json`);
  const fullPath = join(outDir, relFile);
  const serialized = serializeAccountFixture(acct);
  writeFileSync(fullPath, serialized, "utf8");
  return {
    label,
    pubkey: acct.pubkey,
    file: relFile,
    sha256: sha256Hex(Buffer.from(serialized, "utf8")),
  };
}

function writeProgramFixture(outDir, label, programId, elfBytes) {
  const relFile = join("programs", `${label}.so`);
  const fullPath = join(outDir, relFile);
  writeFileSync(fullPath, elfBytes);
  return {
    label,
    programId,
    file: relFile,
    sha256: sha256Hex(elfBytes),
  };
}

async function main() {
  const { poolAddress, outDir, force } = parseCliArgs(process.argv.slice(2));
  const rpcUrl = process.env.RPC_URL || "https://api.mainnet-beta.solana.com";
  const manifestPath = join(outDir, "manifest.json");

  if (existsSync(manifestPath) && !force) {
    throw new Error(
      `Refusing to overwrite existing fixture manifest at ${manifestPath} (pass --force to refresh)`,
    );
  }

  console.log(`Fetching M1 local Mainnet-fork fixtures from ${redactRpcUrlForLogs(rpcUrl)}`);
  console.log(`Target pool: ${poolAddress}`);

  const rpc = createRpcClient(rpcUrl);

  // Confirm source RPC is genuine Mainnet-Beta
  const genesisHash = await rpc("getGenesisHash", []);
  if (genesisHash !== MAINNET_BETA_GENESIS_HASH) {
    throw new Error(
      `Source RPC genesis ${genesisHash} != Mainnet-Beta (${MAINNET_BETA_GENESIS_HASH})`,
    );
  }

  const forkSlot = await rpc("getSlot", [{ commitment: "finalized" }]);
  console.log(`Anchored Mainnet-Beta finalized slot: ${forkSlot}`);

  // 1. Fetch and validate pool AmmInfo (752 bytes, D-01 pc_mint == WSOL)
  const poolAcct = await fetchAccount(rpc, poolAddress);
  if (!poolAcct) throw new Error(`Pool account ${poolAddress} not found`);
  if (poolAcct.owner !== MAINNET_RAYDIUM_V4_PROGRAM_ID) {
    throw new Error(`Pool owner ${poolAcct.owner} != Raydium V4 ${MAINNET_RAYDIUM_V4_PROGRAM_ID}`);
  }
  if (poolAcct.data.length !== RAYDIUM_AMM_INFO_SIZE) {
    throw new Error(`Pool account size ${poolAcct.data.length} != ${RAYDIUM_AMM_INFO_SIZE}`);
  }

  const coinVault = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.COIN_VAULT);
  const pcVault = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.PC_VAULT);
  const coinMint = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.COIN_MINT);
  const pcMint = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.PC_MINT);
  const lpMint = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.LP_MINT);
  const openOrders = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.OPEN_ORDERS);
  const market = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.MARKET);
  const marketProgram = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.MARKET_PROGRAM);
  const targetOrders = pk(poolAcct.data, RAYDIUM_AMM_OFFSETS.TARGET_ORDERS);

  if (pcMint !== WSOL_MINT || coinMint === WSOL_MINT) {
    throw new Error(
      `D-01 violation: pool ${poolAddress} has coinMint=${coinMint} pcMint=${pcMint} (expected pcMint == WSOL, coinMint != WSOL)`,
    );
  }

  // 2. Fetch pool & Serum/OpenBook dependency accounts
  const depEntries = [
    ["coin_vault", coinVault],
    ["pc_vault", pcVault],
    ["coin_mint", coinMint],
    ["pc_mint", pcMint],
    ["lp_mint", lpMint],
    ["open_orders", openOrders],
    ["market", market],
    ["target_orders", targetOrders],
  ];
  const fetchedDeps = new Map();
  for (const [label, pubkey] of depEntries) {
    const acct = await fetchAccount(rpc, pubkey);
    if (!acct) throw new Error(`Dependency account ${label} (${pubkey}) not found`);
    fetchedDeps.set(label, acct);
  }

  const coinVaultAcct = fetchedDeps.get("coin_vault");
  const pcVaultAcct = fetchedDeps.get("pc_vault");
  if (coinVaultAcct.owner !== TOKEN_PROGRAM || pcVaultAcct.owner !== TOKEN_PROGRAM) {
    throw new Error("Pool vaults are not owned by SPL Token program");
  }
  if (pk(coinVaultAcct.data, 0) !== coinMint || pk(pcVaultAcct.data, 0) !== pcMint) {
    throw new Error("Pool vault mints disagree with AmmInfo");
  }

  const marketAcct = fetchedDeps.get("market");
  if (marketAcct.owner !== marketProgram) {
    throw new Error(`Market owner ${marketAcct.owner} != marketProgram ${marketProgram}`);
  }
  if (marketAcct.data.subarray(0, 5).toString("utf8") !== "serum") {
    throw new Error("Market account missing 'serum' header");
  }

  const marketCoinVault = pk(marketAcct.data, SERUM_OFFSETS.COIN_VAULT);
  const marketPcVault = pk(marketAcct.data, SERUM_OFFSETS.PC_VAULT);
  const eventQueue = pk(marketAcct.data, SERUM_OFFSETS.EVENT_Q);
  const bids = pk(marketAcct.data, SERUM_OFFSETS.BIDS);
  const asks = pk(marketAcct.data, SERUM_OFFSETS.ASKS);

  for (const [label, pubkey] of [
    ["market_coin_vault", marketCoinVault],
    ["market_pc_vault", marketPcVault],
    ["market_event_queue", eventQueue],
    ["market_bids", bids],
    ["market_asks", asks],
  ]) {
    const acct = await fetchAccount(rpc, pubkey);
    if (!acct) throw new Error(`Serum dependency ${label} (${pubkey}) not found`);
    fetchedDeps.set(label, acct);
  }

  // 3. Fetch required Mainnet program ELFs (Raydium V4, OpenBook, Jupiter v6)
  console.log("Fetching program ELFs (Raydium V4, OpenBook market program, Jupiter v6)...");
  const raydiumElf = await fetchProgramElf(rpc, MAINNET_RAYDIUM_V4_PROGRAM_ID, "raydium_v4");
  const openbookElf = await fetchProgramElf(rpc, marketProgram, "openbook_market_program");
  const jupiterElf = await fetchProgramElf(rpc, MAINNET_JUPITER_V6_PROGRAM_ID, "jupiter_v6");

  // 4. Write fixture files + manifest
  mkdirSync(join(outDir, "programs"), { recursive: true });
  mkdirSync(join(outDir, "accounts"), { recursive: true });

  const programs = [
    writeProgramFixture(outDir, "raydium_v4", MAINNET_RAYDIUM_V4_PROGRAM_ID, raydiumElf),
    writeProgramFixture(outDir, "openbook_market_program", marketProgram, openbookElf),
    writeProgramFixture(outDir, "jupiter_v6", MAINNET_JUPITER_V6_PROGRAM_ID, jupiterElf),
  ];

  const accounts = [writeAccountFixture(outDir, "pool", poolAcct)];
  for (const [label, acct] of fetchedDeps.entries()) {
    accounts.push(writeAccountFixture(outDir, label, acct));
  }

  const manifest = {
    schemaVersion: M1_FIXTURE_MANIFEST_SCHEMA_VERSION,
    environment: LOCAL_MAINNET_FORK_CLUSTER,
    sourceCluster: "mainnet-beta",
    sourceGenesisHash: MAINNET_BETA_GENESIS_HASH,
    forkSlot,
    fetchedAtIso: new Date().toISOString(),
    pool: {
      poolAddress,
      coinMint,
      pcMint,
      lpMint,
      coinVault,
      pcVault,
      openOrders,
      market,
      marketProgram,
      targetOrders,
    },
    programs,
    accounts,
  };

  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");

  // Self-verify written manifest fail-closed
  validateFixtureManifest(manifest, outDir);
  console.log(
    `Wrote & verified M1 fixture manifest at ${manifestPath} (${programs.length} programs, ${accounts.length} accounts, slot ${forkSlot})`,
  );
}

const isMain = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  main().catch((err) => {
    console.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  });
}
