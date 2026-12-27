#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// verify_testnet_scope_a.mjs — Category B-RO read-only Solana Testnet Scope A
// deployment verifier + Scope C external-program availability probe
// (Roadmap v2.1 P4.5.1 / P4.5.3; GY-TN-READINESS-001).
//
// Strictly read-only (zero transactions). Requires explicit Owner TN-D-1
// authorization (GY_TESTNET_TND1_AUTHORIZED=YES) and fails closed on any
// non-Testnet genesis hash or NS-3 Devnet key reuse.

import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../sdk/package.json", import.meta.url));
const { Connection, PublicKey } = require("@solana/web3.js");
import { decodeScannerProtocolConfig, decodeVaultProtocolConfig } from "../../sdk/dist/index.js";
import {
  TESTNET_EXTERNAL_PROGRAM_PROBES,
  TESTNET_GENESIS_HASH,
  ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  assertDistinctTestnetIdentities,
  assertTestnetAuthorization,
  assertTestnetGenesisHash,
  assertTestnetRpcUrl,
  programDataPda,
  protocolConfigPda,
  protocolTreasuryPda,
} from "./cluster_guard.mjs";

/**
 * Pure offline evaluator for Scope A account readbacks (unit-tested in Category A).
 *
 * - `minRentExemptLamports` defaults to legacy `ZERO_BYTE_RENT_EXEMPT_LAMPORTS`
 *   (`890_880n`) for offline callers; live RPC runs pass
 *   `getMinimumBalanceForRentExemption(0)` (`329_600n` on Solana Testnet after the
 *   `2,575` lamports/byte rent-floor activation).
 * - `allowInitialAuthorityOracles` defaults to `false` (strict post-rotation check).
 *   When `true`, accepts the deterministic post-`initialize` state where all three
 *   oracle slots equal `governanceAuthority` prior to the 72h DR-015 timelocked
 *   rotation to the dedicated TN-D-4 oracle keys.
 */
export function evaluateScopeAReadback({
  genesisHash,
  identities,
  scannerExecutable,
  vaultExecutable,
  scannerConfig,
  vaultConfig,
  scannerConfigOwnerValid = true,
  vaultConfigOwnerValid = true,
  treasuryLamports,
  minRentExemptLamports = ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  allowInitialAuthorityOracles = false,
}) {
  assertTestnetGenesisHash(genesisHash);
  const ids = assertDistinctTestnetIdentities(identities);
  const failures = [];
  const govBase58 = ids.governanceAuthority.toBase58();
  let oraclesRotated = false;

  if (!scannerExecutable) failures.push("grave_scanner account is missing or non-executable");
  if (!vaultExecutable) failures.push("grave_vault account is missing or non-executable");
  if (!scannerConfigOwnerValid) {
    failures.push("grave_scanner ProtocolConfig account owner does not match scannerProgramId");
  }
  if (!vaultConfigOwnerValid) {
    failures.push("grave_vault ProtocolConfig account owner does not match vaultProgramId");
  }

  const checkOracle = (actualPk, expectedPk, label) => {
    const actual = actualPk.toBase58();
    const expected = expectedPk.toBase58();
    if (actual === expected) return true;
    if (allowInitialAuthorityOracles && actual === govBase58) return false;
    failures.push(`${label} mismatch`);
    return false;
  };

  let activityRotated = false;
  let launchPriceRotated = false;
  let snapshotRotated = false;

  if (!scannerConfig) {
    failures.push("grave_scanner ProtocolConfig PDA is uninitialized");
  } else {
    if (scannerConfig.authority.toBase58() !== govBase58) {
      failures.push("grave_scanner authority mismatch");
    }
    activityRotated = checkOracle(
      scannerConfig.activityOracle,
      ids.activityOracle,
      "grave_scanner activityOracle",
    );
    launchPriceRotated = checkOracle(
      scannerConfig.launchPriceOracle,
      ids.launchPriceOracle,
      "grave_scanner launchPriceOracle",
    );
  }

  if (!vaultConfig) {
    failures.push("grave_vault ProtocolConfig PDA is uninitialized");
  } else {
    if (vaultConfig.authority.toBase58() !== govBase58) {
      failures.push("grave_vault authority mismatch");
    }
    snapshotRotated = checkOracle(
      vaultConfig.snapshotOracle,
      ids.snapshotOracle,
      "grave_vault snapshotOracle",
    );
  }

  oraclesRotated = activityRotated && launchPriceRotated && snapshotRotated;

  const rentFloorBig = BigInt(minRentExemptLamports ?? 0);
  const treasuryBig = BigInt(treasuryLamports ?? 0);
  if (rentFloorBig <= 0n) {
    failures.push(`invalid 0-byte rent-exempt floor (${rentFloorBig})`);
  } else if (treasuryBig < rentFloorBig) {
    failures.push(
      `protocol_treasury below 0-byte rent-exempt floor (${treasuryBig} < ${rentFloorBig})`,
    );
  }

  return {
    passed: failures.length === 0,
    failures,
    oraclesRotated,
    minRentExemptLamports: rentFloorBig.toString(),
    cluster: "solana-testnet",
    genesisHash: TESTNET_GENESIS_HASH,
  };
}

/**
 * Pure offline evaluator for Scope C external-program availability probes.
 */
export function evaluateExternalProgramProbes(probeInfos) {
  const results = TESTNET_EXTERNAL_PROGRAM_PROBES.map((spec, idx) => {
    const info = probeInfos[idx] ?? null;
    return {
      label: spec.label,
      programId: spec.programId,
      exists: Boolean(info),
      executable: Boolean(info?.executable),
      owner: info?.owner ? info.owner.toBase58() : null,
    };
  });
  const raydiumReady = results.find((r) => r.label === "raydium_v4")?.executable ?? false;
  const jupiterReady = results.find((r) => r.label === "jupiter_v6")?.executable ?? false;
  return {
    scopeCReady: raydiumReady && jupiterReady,
    probes: results,
  };
}

export async function runTestnetScopeAVerification({
  rpcUrl,
  identities,
  env = process.env,
  allowLoopback = false,
  allowInitialAuthorityOracles = false,
}) {
  assertTestnetAuthorization({ mode: "B-RO", env });
  const verifiedUrl = assertTestnetRpcUrl(rpcUrl, { allowLoopback });
  const ids = assertDistinctTestnetIdentities(identities);

  const conn = new Connection(verifiedUrl, "confirmed");
  const genesisHash = await conn.getGenesisHash();
  assertTestnetGenesisHash(genesisHash);

  const scannerCfgPda = protocolConfigPda(ids.scannerProgramId);
  const vaultCfgPda = protocolConfigPda(ids.vaultProgramId);
  const treasuryPda = protocolTreasuryPda(ids.vaultProgramId);
  const scannerDataPda = programDataPda(ids.scannerProgramId);
  const vaultDataPda = programDataPda(ids.vaultProgramId);

  const [accounts, minRentExemptLamports] = await Promise.all([
    conn.getMultipleAccountsInfo(
      [
        ids.scannerProgramId,
        ids.vaultProgramId,
        scannerCfgPda,
        vaultCfgPda,
        treasuryPda,
        scannerDataPda,
        vaultDataPda,
      ],
      "confirmed",
    ),
    conn.getMinimumBalanceForRentExemption(0),
  ]);

  const [
    scannerAcct,
    vaultAcct,
    scannerCfgAcct,
    vaultCfgAcct,
    treasuryAcct,
    scannerDataAcct,
    vaultDataAcct,
  ] = accounts;

  const scannerConfigOwnerValid = Boolean(
    scannerCfgAcct && scannerCfgAcct.owner.equals(ids.scannerProgramId),
  );
  const vaultConfigOwnerValid = Boolean(
    vaultCfgAcct && vaultCfgAcct.owner.equals(ids.vaultProgramId),
  );
  const scannerConfig = scannerConfigOwnerValid
    ? decodeScannerProtocolConfig(scannerCfgAcct.data)
    : null;
  const vaultConfig = vaultConfigOwnerValid ? decodeVaultProtocolConfig(vaultCfgAcct.data) : null;

  const scopeA = evaluateScopeAReadback({
    genesisHash,
    identities,
    scannerExecutable: Boolean(scannerAcct?.executable),
    vaultExecutable: Boolean(vaultAcct?.executable),
    scannerConfig,
    vaultConfig,
    scannerConfigOwnerValid,
    vaultConfigOwnerValid,
    treasuryLamports: treasuryAcct?.lamports ?? 0,
    minRentExemptLamports,
    allowInitialAuthorityOracles,
  });

  const probePubkeys = TESTNET_EXTERNAL_PROGRAM_PROBES.map((p) => new PublicKey(p.programId));
  const probeInfos = await conn.getMultipleAccountsInfo(probePubkeys, "confirmed");
  const scopeC = evaluateExternalProgramProbes(probeInfos);

  return {
    status: scopeA.passed ? "PASS" : "FAIL",
    category: "B-RO",
    environment: "solana-testnet",
    liveMainnetMutation: false,
    verifiedAtUtc: new Date().toISOString(),
    genesisHash,
    programDataPresent: {
      grave_scanner: Boolean(scannerDataAcct),
      grave_vault: Boolean(vaultDataAcct),
    },
    scopeA,
    scopeC,
  };
}

const isMain = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (isMain) {
  const args = new Set(process.argv.slice(2));
  const allowInitialAuthorityOracles = args.has("--allow-initial-authority-oracles");
  const identities = {
    scannerProgramId: process.env.GY_TESTNET_SCANNER_PROGRAM_ID,
    vaultProgramId: process.env.GY_TESTNET_VAULT_PROGRAM_ID,
    governanceAuthority: process.env.GY_TESTNET_GOVERNANCE_AUTHORITY,
    activityOracle: process.env.GY_TESTNET_ACTIVITY_ORACLE,
    launchPriceOracle: process.env.GY_TESTNET_LAUNCH_PRICE_ORACLE,
    snapshotOracle: process.env.GY_TESTNET_SNAPSHOT_ORACLE,
  };
  runTestnetScopeAVerification({
    rpcUrl: process.env.GY_TESTNET_RPC_URL,
    identities,
    allowInitialAuthorityOracles,
  })
    .then((report) => {
      console.log(JSON.stringify(report, null, 2));
      if (report.status !== "PASS") process.exit(1);
    })
    .catch((err) => {
      console.error("TESTNET SCOPE A VERIFICATION FAILED:", err);
      process.exit(1);
    });
}
