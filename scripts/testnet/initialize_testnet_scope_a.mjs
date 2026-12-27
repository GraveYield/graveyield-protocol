#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// initialize_testnet_scope_a.mjs — Category B-SC Solana Testnet Scope A
// initializer (Roadmap v2.1 P4.5.1 / P4.5.3; GY-TN-READINESS-001).
//
// Strictly gated on BOTH TN-D-1 (GY_TESTNET_TND1_AUTHORIZED=YES) AND
// TN-BSC-GATES (GY_TESTNET_BSC_AUTHORIZED=YES) plus explicit
// `--confirm-testnet-bsc` flag (or `--dry-run` for zero-RPC offline validation).

import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../sdk/package.json", import.meta.url));
const { Connection, Keypair, Transaction } = require("@solana/web3.js");
import { buildScannerInitializeIx, buildVaultInitializeIx } from "../../sdk/dist/index.js";
import {
  TestnetGuardError,
  assertDistinctTestnetIdentities,
  assertNonDevnetPayer,
  assertTestnetAuthorization,
  assertTestnetGenesisHash,
  assertTestnetRpcUrl,
} from "./cluster_guard.mjs";

export function buildScopeAInitTransactions({ identities, payerPubkey }) {
  const ids = assertDistinctTestnetIdentities(identities);
  const verifiedPayer = assertNonDevnetPayer(payerPubkey);
  const scannerInitIx = buildScannerInitializeIx({
    scannerProgramId: ids.scannerProgramId,
    authority: ids.governanceAuthority,
    payer: verifiedPayer,
  });
  const vaultInitIx = buildVaultInitializeIx({
    vaultProgramId: ids.vaultProgramId,
    authority: ids.governanceAuthority,
    payer: verifiedPayer,
  });
  return {
    scannerTx: new Transaction().add(scannerInitIx),
    vaultTx: new Transaction().add(vaultInitIx),
    identities: ids,
  };
}

export async function runTestnetScopeAInitialize({
  rpcUrl,
  identities,
  payerKeypairPath,
  dryRun = false,
  confirmedBsc = false,
  env = process.env,
  allowLoopback = false,
}) {
  assertTestnetAuthorization({ mode: "B-SC", env });
  const verifiedUrl = assertTestnetRpcUrl(rpcUrl, { allowLoopback });
  const ids = assertDistinctTestnetIdentities(identities);

  if (!dryRun && !confirmedBsc) {
    throw new TestnetGuardError(
      "MISSING_CONFIRM_FLAG",
      "Pass --confirm-testnet-bsc to submit state-changing Testnet initialize transactions (or --dry-run).",
    );
  }

  const secret = JSON.parse(fs.readFileSync(payerKeypairPath, "utf8"));
  const payer = await Keypair.fromSecretKey(Uint8Array.from(secret));
  const { scannerTx, vaultTx } = buildScopeAInitTransactions({
    identities,
    payerPubkey: payer.publicKey,
  });

  if (dryRun) {
    return {
      status: "DRY_RUN_READY",
      category: "B-SC",
      environment: "solana-testnet",
      liveMainnetMutation: false,
      rpcUrl: verifiedUrl,
      payer: payer.publicKey.toBase58(),
      scannerProgramId: ids.scannerProgramId.toBase58(),
      vaultProgramId: ids.vaultProgramId.toBase58(),
      instructionsBuilt: {
        scannerInit: scannerTx.instructions.length,
        vaultInit: vaultTx.instructions.length,
      },
    };
  }

  const conn = new Connection(verifiedUrl, "confirmed");
  const genesisHash = await conn.getGenesisHash();
  assertTestnetGenesisHash(genesisHash);

  const sendTx = async (tx) => {
    const { blockhash, lastValidBlockHeight } = await conn.getLatestBlockhash("confirmed");
    tx.recentBlockhash = blockhash;
    tx.feePayer = payer.publicKey;
    await tx.sign(payer);
    const sig = await conn.sendRawTransaction(await tx.serialize(), { skipPreflight: false });
    await conn.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
    return sig;
  };

  const scannerInitSig = await sendTx(scannerTx);
  const vaultInitSig = await sendTx(vaultTx);

  return {
    status: "INITIALIZED",
    category: "B-SC",
    environment: "solana-testnet",
    liveMainnetMutation: false,
    genesisHash,
    scannerInitSig,
    vaultInitSig,
  };
}

const isMain = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (isMain) {
  const args = new Set(process.argv.slice(2));
  const dryRun = args.has("--dry-run");
  const confirmedBsc = args.has("--confirm-testnet-bsc");
  const identities = {
    scannerProgramId: process.env.GY_TESTNET_SCANNER_PROGRAM_ID,
    vaultProgramId: process.env.GY_TESTNET_VAULT_PROGRAM_ID,
    governanceAuthority: process.env.GY_TESTNET_GOVERNANCE_AUTHORITY,
    activityOracle: process.env.GY_TESTNET_ACTIVITY_ORACLE,
    launchPriceOracle: process.env.GY_TESTNET_LAUNCH_PRICE_ORACLE,
    snapshotOracle: process.env.GY_TESTNET_SNAPSHOT_ORACLE,
  };
  runTestnetScopeAInitialize({
    rpcUrl: process.env.GY_TESTNET_RPC_URL,
    identities,
    payerKeypairPath: process.env.GY_TESTNET_PAYER_KEYPAIR,
    dryRun,
    confirmedBsc,
  })
    .then((res) => console.log(JSON.stringify(res, null, 2)))
    .catch((err) => {
      console.error("TESTNET SCOPE A INITIALIZE FAILED:", err);
      process.exit(1);
    });
}
