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
}) {
  assertTestnetGenesisHash(genesisHash);
  const ids = assertDistinctTestnetIdentities(identities);
  const failures = [];

  if (!scannerExecutable) failures.push("grave_scanner account is missing or non-executable");
  if (!vaultExecutable) failures.push("grave_vault account is missing or non-executable");
  if (!scannerConfigOwnerValid) {
    failures.push("grave_scanner ProtocolConfig account owner does not match scannerProgramId");
  }
  if (!vaultConfigOwnerValid) {
    failures.push("grave_vault ProtocolConfig account owner does not match vaultProgramId");
  }

  if (!scannerConfig) {
    failures.push("grave_scanner ProtocolConfig PDA is uninitialized");
  } else {
    if (scannerConfig.authority.toBase58() !== ids.governanceAuthority.toBase58()) {
      failures.push("grave_scanner authority mismatch");
    }
    if (scannerConfig.activityOracle.toBase58() !== ids.activityOracle.toBase58()) {
      failures.push("grave_scanner activityOracle mismatch");
    }
    if (scannerConfig.launchPriceOracle.toBase58() !== ids.launchPriceOracle.toBase58()) {
      failures.push("grave_scanner launchPriceOracle mismatch");
    }
  }

  if (!vaultConfig) {
    failures.push("grave_vault ProtocolConfig PDA is uninitialized");
  } else {
    if (vaultConfig.authority.toBase58() !== ids.governanceAuthority.toBase58()) {
      failures.push("grave_vault authority mismatch");
    }
    if (vaultConfig.snapshotOracle.toBase58() !== ids.snapshotOracle.toBase58()) {
      failures.push("grave_vault snapshotOracle mismatch");
    }
  }

  const treasuryBig = BigInt(treasuryLamports ?? 0);
  if (treasuryBig < ZERO_BYTE_RENT_EXEMPT_LAMPORTS) {
    failures.push(
      `protocol_treasury below 0-byte rent-exempt floor (${treasuryBig} < ${ZERO_BYTE_RENT_EXEMPT_LAMPORTS})`,
    );
  }

  return {
    passed: failures.length === 0,
    failures,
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

  const [
    scannerAcct,
    vaultAcct,
    scannerCfgAcct,
    vaultCfgAcct,
    treasuryAcct,
    scannerDataAcct,
    vaultDataAcct,
  ] = await conn.getMultipleAccountsInfo(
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
  );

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
