// SPDX-License-Identifier: Apache-2.0
//
// testnet_prep.test.mjs — Category A offline unit tests for Solana Testnet
// Scope A cluster guards, TN-D-4 key separation, authorization gates,
// provenance manifest parity, and readback/probe evaluators (zero RPC calls).

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../sdk/package.json", import.meta.url));
const { Keypair, PublicKey } = require("@solana/web3.js");
import { NS3 } from "../devnet/ns3_identities.mjs";
import {
  DEVNET_GENESIS_HASH,
  MAINNET_GENESIS_HASH,
  TESTNET_GENESIS_HASH,
  TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  assertDistinctTestnetIdentities,
  assertNonDevnetPayer,
  assertTestnetAuthorization,
  assertTestnetGenesisHash,
  assertTestnetRpcUrl,
} from "./cluster_guard.mjs";
import {
  evaluateExternalProgramProbes,
  evaluateScopeAReadback,
} from "./verify_testnet_scope_a.mjs";
import { buildScopeAInitTransactions } from "./initialize_testnet_scope_a.mjs";
import { TESTNET_IDENTITIES, TESTNET_RPC_URL } from "./testnet_identities.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

async function freshIdentities() {
  const keys = await Promise.all(Array.from({ length: 6 }, () => Keypair.generate()));
  return {
    scannerProgramId: keys[0].publicKey.toBase58(),
    vaultProgramId: keys[1].publicKey.toBase58(),
    governanceAuthority: keys[2].publicKey.toBase58(),
    activityOracle: keys[3].publicKey.toBase58(),
    launchPriceOracle: keys[4].publicKey.toBase58(),
    snapshotOracle: keys[5].publicKey.toBase58(),
  };
}

test("assertTestnetGenesisHash accepts only Solana Testnet and rejects Mainnet/Devnet/unknown", () => {
  assert.equal(assertTestnetGenesisHash(TESTNET_GENESIS_HASH), TESTNET_GENESIS_HASH);
  assert.throws(
    () => assertTestnetGenesisHash(MAINNET_GENESIS_HASH),
    (err) => err.code === "WRONG_CLUSTER_MAINNET",
  );
  assert.throws(
    () => assertTestnetGenesisHash(DEVNET_GENESIS_HASH),
    (err) => err.code === "WRONG_CLUSTER_DEVNET",
  );
  assert.throws(
    () => assertTestnetGenesisHash("11111111111111111111111111111111"),
    (err) => err.code === "WRONG_CLUSTER_UNKNOWN",
  );
});

test("assertTestnetRpcUrl rejects Mainnet, Devnet, and insecure remote HTTP", () => {
  assert.equal(
    assertTestnetRpcUrl("https://api.testnet.solana.com"),
    "https://api.testnet.solana.com/",
  );
  assert.throws(
    () => assertTestnetRpcUrl("https://api.mainnet-beta.solana.com"),
    (err) => err.code === "FORBIDDEN_CLUSTER_URL",
  );
  assert.throws(
    () => assertTestnetRpcUrl("https://api.devnet.solana.com"),
    (err) => err.code === "FORBIDDEN_CLUSTER_URL",
  );
  assert.throws(
    () => assertTestnetRpcUrl("http://api.testnet.solana.com"),
    (err) => err.code === "INSECURE_RPC_URL",
  );
});

test("assertTestnetAuthorization enforces TN-D-1 for B-RO and TN-D-1 + TN-BSC-GATES for B-SC", () => {
  assert.throws(
    () => assertTestnetAuthorization({ mode: "B-RO", env: {} }),
    (err) => err.code === "MISSING_TND1_AUTH",
  );
  assert.equal(
    assertTestnetAuthorization({ mode: "B-RO", env: { GY_TESTNET_TND1_AUTHORIZED: "YES" } }),
    true,
  );
  assert.throws(
    () =>
      assertTestnetAuthorization({
        mode: "B-SC",
        env: { GY_TESTNET_TND1_AUTHORIZED: "YES" },
      }),
    (err) => err.code === "MISSING_BSC_AUTH",
  );
  assert.equal(
    assertTestnetAuthorization({
      mode: "B-SC",
      env: { GY_TESTNET_TND1_AUTHORIZED: "YES", GY_TESTNET_BSC_AUTHORIZED: "YES" },
    }),
    true,
  );
});

test("assertDistinctTestnetIdentities rejects NS-3 Devnet key reuse and duplicate oracle domains", async () => {
  const valid = await freshIdentities();
  const parsed = assertDistinctTestnetIdentities(valid);
  assert.equal(parsed.scannerProgramId.toBase58(), valid.scannerProgramId);

  assert.throws(
    () => assertDistinctTestnetIdentities({ ...valid, scannerProgramId: NS3.scannerProgramId }),
    (err) => err.code === "DEVNET_KEY_REUSE",
  );
  assert.throws(
    () =>
      assertDistinctTestnetIdentities({ ...valid, governanceAuthority: NS3.governanceAuthority }),
    (err) => err.code === "DEVNET_KEY_REUSE",
  );
  assert.throws(
    () => assertDistinctTestnetIdentities({ ...valid, snapshotOracle: valid.activityOracle }),
    (err) => err.code === "DUPLICATE_ROLE_KEY",
  );
});

test("Testnet provenance.manifest.json records verified sBPF v3 ELF digests and platform-tools 1.54", () => {
  const tnManifest = JSON.parse(
    fs.readFileSync(path.join(__dirname, "provenance.manifest.json"), "utf8"),
  );
  const devManifest = JSON.parse(
    fs.readFileSync(path.join(__dirname, "../devnet/provenance.manifest.json"), "utf8"),
  );
  assert.equal(tnManifest.genesisHash, TESTNET_GENESIS_HASH);
  assert.equal(tnManifest.status, "DEPLOYED_AND_VERIFIED");
  assert.equal(tnManifest.rpcUrl, TESTNET_RPC_URL);
  assert.equal(tnManifest.programs.grave_scanner.programId, TESTNET_IDENTITIES.scannerProgramId);
  assert.equal(tnManifest.programs.grave_vault.programId, TESTNET_IDENTITIES.vaultProgramId);
  assert.match(tnManifest.programs.grave_scanner.sha256, /^[0-9a-f]{64}$/);
  assert.match(tnManifest.programs.grave_vault.sha256, /^[0-9a-f]{64}$/);
  assert.equal(tnManifest.toolchain.sbpf_arch, "v3");
  assert.deepEqual(tnManifest.toolchain.elf, { e_machine: 247, e_flags: 3 });
  assert.equal(tnManifest.toolchain.deploy_cli, "4.5.1");
  assert.deepEqual(tnManifest.toolchain.platform_tools, devManifest.toolchain.platform_tools);
});

test("evaluateScopeAReadback and buildScopeAInitTransactions validate live-shaped Scope A state offline", async () => {
  const ids = await freshIdentities();
  const payer = await Keypair.generate();
  const built = buildScopeAInitTransactions({ identities: ids, payerPubkey: payer.publicKey });
  assert.equal(built.scannerTx.instructions.length, 1);
  assert.equal(built.vaultTx.instructions.length, 1);

  const ok = evaluateScopeAReadback({
    genesisHash: TESTNET_GENESIS_HASH,
    identities: ids,
    scannerExecutable: true,
    vaultExecutable: true,
    scannerConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      activityOracle: new PublicKey(ids.activityOracle),
      launchPriceOracle: new PublicKey(ids.launchPriceOracle),
    },
    vaultConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      snapshotOracle: new PublicKey(ids.snapshotOracle),
    },
    treasuryLamports: ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  });
  assert.equal(ok.passed, true);
  assert.equal(ok.oraclesRotated, true);

  const testnetRentOk = evaluateScopeAReadback({
    genesisHash: TESTNET_GENESIS_HASH,
    identities: ids,
    scannerExecutable: true,
    vaultExecutable: true,
    scannerConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      activityOracle: new PublicKey(ids.governanceAuthority),
      launchPriceOracle: new PublicKey(ids.governanceAuthority),
    },
    vaultConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      snapshotOracle: new PublicKey(ids.governanceAuthority),
    },
    treasuryLamports: TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
    minRentExemptLamports: TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
    allowInitialAuthorityOracles: true,
  });
  assert.equal(testnetRentOk.passed, true);
  assert.equal(testnetRentOk.oraclesRotated, false);

  const strictUnrotated = evaluateScopeAReadback({
    genesisHash: TESTNET_GENESIS_HASH,
    identities: ids,
    scannerExecutable: true,
    vaultExecutable: true,
    scannerConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      activityOracle: new PublicKey(ids.governanceAuthority),
      launchPriceOracle: new PublicKey(ids.governanceAuthority),
    },
    vaultConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      snapshotOracle: new PublicKey(ids.governanceAuthority),
    },
    treasuryLamports: TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
    minRentExemptLamports: TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
    allowInitialAuthorityOracles: false,
  });
  assert.equal(strictUnrotated.passed, false);
  assert.equal(strictUnrotated.failures.length, 3);

  const lowTreasury = evaluateScopeAReadback({
    genesisHash: TESTNET_GENESIS_HASH,
    identities: ids,
    scannerExecutable: true,
    vaultExecutable: true,
    scannerConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      activityOracle: new PublicKey(ids.activityOracle),
      launchPriceOracle: new PublicKey(ids.launchPriceOracle),
    },
    vaultConfig: {
      authority: new PublicKey(ids.governanceAuthority),
      snapshotOracle: new PublicKey(ids.snapshotOracle),
    },
    treasuryLamports: 0,
    minRentExemptLamports: TESTNET_ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  });
  assert.equal(lowTreasury.passed, false);
  assert.match(lowTreasury.failures[0], /rent-exempt floor/);
});

test("evaluateExternalProgramProbes reports Scope C readiness accurately", () => {
  const none = evaluateExternalProgramProbes([null, null, null, null]);
  assert.equal(none.scopeCReady, false);
  assert.equal(none.probes.length, 4);

  const ready = evaluateExternalProgramProbes([
    { executable: true, owner: PublicKey.default },
    { executable: true, owner: PublicKey.default },
    null,
    null,
  ]);
  assert.equal(ready.scopeCReady, true);
});

test("assertNonDevnetPayer and buildScopeAInitTransactions reject NS-3 Devnet deployer reuse", async () => {
  const ids = await freshIdentities();
  assert.throws(
    () => assertNonDevnetPayer(NS3.deployer),
    (err) => err.code === "DEVNET_KEY_REUSE",
  );
  assert.throws(
    () =>
      buildScopeAInitTransactions({ identities: ids, payerPubkey: new PublicKey(NS3.deployer) }),
    (err) => err.code === "DEVNET_KEY_REUSE",
  );
});

test("evaluateScopeAReadback rejects ProtocolConfig accounts with spoofed owner", async () => {
  const ids = await freshIdentities();
  const spoofed = evaluateScopeAReadback({
    genesisHash: TESTNET_GENESIS_HASH,
    identities: ids,
    scannerExecutable: true,
    vaultExecutable: true,
    scannerConfig: null,
    vaultConfig: null,
    scannerConfigOwnerValid: false,
    vaultConfigOwnerValid: false,
    treasuryLamports: ZERO_BYTE_RENT_EXEMPT_LAMPORTS,
  });
  assert.equal(spoofed.passed, false);
  assert.ok(spoofed.failures.some((f) => f.includes("scannerProgramId")));
  assert.ok(spoofed.failures.some((f) => f.includes("vaultProgramId")));
});

test("DR-018 TN-D-4 identities, TN-D-5 RPC, and Cargo testnet_id.rs files are synchronized", () => {
  assert.equal(assertTestnetRpcUrl(TESTNET_RPC_URL), "https://api.testnet.solana.com/");
  assertDistinctTestnetIdentities(TESTNET_IDENTITIES);
  assertNonDevnetPayer(TESTNET_IDENTITIES.deployer);

  const repoRoot = path.resolve(__dirname, "../..");
  const scannerIdFile = fs.readFileSync(
    path.join(repoRoot, "programs/grave-scanner/src/testnet_id.rs"),
    "utf8",
  );
  const vaultIdFile = fs.readFileSync(
    path.join(repoRoot, "programs/grave-vault/src/testnet_id.rs"),
    "utf8",
  );
  assert.ok(
    scannerIdFile.includes(`declare_id!("${TESTNET_IDENTITIES.scannerProgramId}");`),
    "grave-scanner/src/testnet_id.rs must declare the DR-018 scannerProgramId",
  );
  assert.ok(
    vaultIdFile.includes(`declare_id!("${TESTNET_IDENTITIES.vaultProgramId}");`),
    "grave-vault/src/testnet_id.rs must declare the DR-018 vaultProgramId",
  );

  const scannerCargo = fs.readFileSync(
    path.join(repoRoot, "programs/grave-scanner/Cargo.toml"),
    "utf8",
  );
  const vaultCargo = fs.readFileSync(
    path.join(repoRoot, "programs/grave-vault/Cargo.toml"),
    "utf8",
  );
  assert.match(scannerCargo, /^testnet\s*=\s*\[\]/m);
  assert.match(vaultCargo, /^testnet\s*=\s*\["grave-scanner\/testnet"\]/m);

  const initScript = fs.readFileSync(
    path.join(__dirname, "initialize_testnet_scope_a.mjs"),
    "utf8",
  );
  assert.match(
    initScript,
    /await Keypair\.fromSecretKey\(/,
    "initialize_testnet_scope_a.mjs must await async Keypair.fromSecretKey in @solana/web3.js v3",
  );
});
