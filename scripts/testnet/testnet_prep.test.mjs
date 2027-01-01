// SPDX-License-Identifier: Apache-2.0
//
// testnet_prep.test.mjs — Category A offline unit tests for Solana Testnet
// Scope A cluster guards, TN-D-4 key separation, authorization gates,
// provenance manifest parity, and readback/probe evaluators (zero RPC calls).

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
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
import {
  buildAuthorityTransferDrillPlan,
  buildGovernanceDrillPhaseExecutePlan,
  buildGovernanceDrillPhaseQueuePlan,
  decodePendingConfigUpdateHeader,
} from "./testnet_governance_drill.mjs";
import {
  TESTNET_GENESIS_HASH as VERIFY_TESTNET_GENESIS_HASH,
  checkTestnetProvenance,
  loadTestnetProvenanceManifest,
} from "./verify_testnet_provenance.mjs";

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
  assert.equal(tnManifest.toolchain.solana_cli, "4.5.1");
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

test("P4.5.6 governance drill builders validate authority and build queue/execute/authority plans", async () => {
  const valid = await freshIdentities();
  const wrongAuthority = (await Keypair.generate()).publicKey;
  const candidate = (await Keypair.generate()).publicKey;

  assert.throws(
    () =>
      buildGovernanceDrillPhaseQueuePlan({
        identities: valid,
        authorityPubkey: wrongAuthority,
      }),
    (err) => err.code === "AUTHORITY_MISMATCH",
  );

  const queuePlan = buildGovernanceDrillPhaseQueuePlan({
    identities: valid,
    authorityPubkey: valid.governanceAuthority,
  });
  assert.equal(queuePlan.scannerQueueRotationIx.programId.toBase58(), valid.scannerProgramId);
  assert.equal(queuePlan.vaultQueueRotationIx.programId.toBase58(), valid.vaultProgramId);
  assert.equal(queuePlan.treasuryWithdrawDrillIx.programId.toBase58(), valid.vaultProgramId);

  const execPlan = buildGovernanceDrillPhaseExecutePlan({
    identities: valid,
    authorityPubkey: valid.governanceAuthority,
  });
  assert.equal(execPlan.scannerExecuteIx.programId.toBase58(), valid.scannerProgramId);
  assert.equal(execPlan.vaultExecuteIx.programId.toBase58(), valid.vaultProgramId);

  assert.throws(
    () =>
      buildAuthorityTransferDrillPlan({
        identities: valid,
        authorityPubkey: valid.governanceAuthority,
        candidatePubkey: valid.governanceAuthority,
      }),
    (err) => err.code === "CANDIDATE_EQUALS_AUTHORITY",
  );

  const authPlan = buildAuthorityTransferDrillPlan({
    identities: valid,
    authorityPubkey: valid.governanceAuthority,
    candidatePubkey: candidate,
  });
  assert.equal(authPlan.scannerProposeIx.programId.toBase58(), valid.scannerProgramId);
  assert.equal(authPlan.vaultProposeIx.programId.toBase58(), valid.vaultProgramId);
  assert.equal(authPlan.scannerRestoreAcceptIx.programId.toBase58(), valid.scannerProgramId);
  assert.equal(authPlan.vaultRestoreAcceptIx.programId.toBase58(), valid.vaultProgramId);
});

test("decodePendingConfigUpdateHeader decodes 56-byte DR-015 header and rejects short buffers", () => {
  const proposerPk = new PublicKey(TESTNET_IDENTITIES.governanceAuthority);
  const buf = new Uint8Array(64);
  buf.set(proposerPk.toBytes(), 8);
  const view = new DataView(buf.buffer);
  view.setBigInt64(40, 1_766_900_000n, true);
  view.setBigInt64(48, 1_767_159_200n, true);

  const decoded = decodePendingConfigUpdateHeader(buf);
  assert.equal(decoded.proposer, TESTNET_IDENTITIES.governanceAuthority);
  assert.equal(decoded.queuedAt, 1_766_900_000);
  assert.equal(decoded.eta, 1_767_159_200);
  assert.equal(decoded.eta - decoded.queuedAt, 259_200);

  assert.throws(
    () => decodePendingConfigUpdateHeader(new Uint8Array(40)),
    (err) => err.code === "INVALID_PENDING_CONFIG_DATA",
  );
});

function buildSyntheticElf({ idBase58, eMachine = 247, eFlags = 3, injectBytes = [] }) {
  const idBytes = Buffer.from(new PublicKey(idBase58).toBytes());
  const textData = Buffer.concat([
    Buffer.alloc(64, 0),
    idBytes,
    Buffer.alloc(32, 0),
    ...injectBytes,
  ]);
  const strtab = Buffer.from("\0.text\0.shstrtab\0", "utf8");
  const ehsz = 64;
  const shentsz = 64;
  const textOff = ehsz;
  const strtabOff = textOff + textData.length;
  const shoff = strtabOff + strtab.length;
  const buf = Buffer.alloc(shoff + 3 * shentsz);
  Buffer.from([0x7f, 0x45, 0x4c, 0x46]).copy(buf, 0);
  buf[4] = 2;
  buf[5] = 1;
  buf[6] = 1;
  buf.writeUInt16LE(2, 16);
  buf.writeUInt16LE(eMachine, 18);
  buf.writeUInt32LE(1, 20);
  buf.writeBigUInt64LE(0x1000n, 24);
  buf.writeUInt32LE(eFlags, 48);
  buf.writeBigUInt64LE(BigInt(shoff), 40);
  buf.writeUInt16LE(ehsz, 52);
  buf.writeUInt16LE(shentsz, 58);
  buf.writeUInt16LE(3, 60);
  buf.writeUInt16LE(2, 62);
  textData.copy(buf, textOff);
  strtab.copy(buf, strtabOff);
  // Section 1: .text (SHF_ALLOC | SHF_EXECINSTR)
  const s1 = shoff + shentsz;
  buf.writeUInt32LE(1, s1);
  buf.writeUInt32LE(1, s1 + 4);
  buf.writeBigUInt64LE(0x6n, s1 + 8);
  buf.writeBigUInt64LE(BigInt(textOff), s1 + 24);
  buf.writeBigUInt64LE(BigInt(textData.length), s1 + 32);
  // Section 2: .shstrtab
  const s2 = shoff + 2 * shentsz;
  buf.writeUInt32LE(7, s2);
  buf.writeUInt32LE(3, s2 + 4);
  buf.writeBigUInt64LE(BigInt(strtabOff), s2 + 24);
  buf.writeBigUInt64LE(BigInt(strtab.length), s2 + 32);
  return buf;
}

test("verify_testnet_provenance enforces SIMD-0500 v3, DR-018 isolation, and fail-closed digests", () => {
  assert.equal(VERIFY_TESTNET_GENESIS_HASH, TESTNET_GENESIS_HASH);
  const committed = loadTestnetProvenanceManifest();
  assert.equal(committed.toolchain.sbpf_arch, "v3");
  assert.equal(committed.toolchain.solana_cli, "4.5.1");

  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gy-tn-prov-"));
  const scannerElf = buildSyntheticElf({ idBase58: TESTNET_IDENTITIES.scannerProgramId });
  const vaultElf = buildSyntheticElf({ idBase58: TESTNET_IDENTITIES.vaultProgramId });
  const tarball = Buffer.from("synthetic-platform-tools-v1.54");
  const sha = (b) => createHash("sha256").update(b).digest("hex");

  const scannerPath = path.join(dir, "grave_scanner.so");
  const vaultPath = path.join(dir, "grave_vault.so");
  const tarballPath = path.join(dir, "platform-tools.tar.bz2");
  const manifestPath = path.join(dir, "provenance.manifest.json");
  fs.writeFileSync(scannerPath, scannerElf);
  fs.writeFileSync(vaultPath, vaultElf);
  fs.writeFileSync(tarballPath, tarball);
  fs.writeFileSync(
    manifestPath,
    JSON.stringify({
      ...committed,
      programs: {
        grave_scanner: { ...committed.programs.grave_scanner, sha256: sha(scannerElf) },
        grave_vault: { ...committed.programs.grave_vault, sha256: sha(vaultElf) },
      },
      toolchain: {
        ...committed.toolchain,
        platform_tools: { ...committed.toolchain.platform_tools, sha256: sha(tarball) },
      },
    }),
  );

  const ok = checkTestnetProvenance({
    manifestPath,
    scannerSo: scannerPath,
    vaultSo: vaultPath,
    scannerId: TESTNET_IDENTITIES.scannerProgramId,
    vaultId: TESTNET_IDENTITIES.vaultProgramId,
    platformToolsTarball: tarballPath,
  });
  assert.equal(ok.ok, true);

  // Reject SBPF v0 even if digest and ID match
  const v0Scanner = buildSyntheticElf({
    idBase58: TESTNET_IDENTITIES.scannerProgramId,
    eMachine: 263,
    eFlags: 0,
  });
  const v0Path = path.join(dir, "scanner_v0.so");
  fs.writeFileSync(v0Path, v0Scanner);
  const v0Res = checkTestnetProvenance({
    manifestPath,
    scannerSo: v0Path,
    vaultSo: vaultPath,
    scannerId: TESTNET_IDENTITIES.scannerProgramId,
    vaultId: TESTNET_IDENTITIES.vaultProgramId,
    allowPendingUpgrade: ["grave_scanner"],
  });
  assert.equal(v0Res.ok, false);
  assert.ok(v0Res.checks.some((c) => c.id === "arch-scanner" && !c.ok));

  // Reject NS-3 Devnet ID embedded in a Testnet v3 ELF
  const leakedDevnet = buildSyntheticElf({
    idBase58: TESTNET_IDENTITIES.scannerProgramId,
    injectBytes: [Buffer.from(new PublicKey(NS3.scannerProgramId).toBytes())],
  });
  const leakPath = path.join(dir, "scanner_leak.so");
  fs.writeFileSync(leakPath, leakedDevnet);
  const leakRes = checkTestnetProvenance({
    manifestPath,
    scannerSo: leakPath,
    vaultSo: vaultPath,
    scannerId: TESTNET_IDENTITIES.scannerProgramId,
    vaultId: TESTNET_IDENTITIES.vaultProgramId,
    allowPendingUpgrade: ["grave_scanner"],
  });
  assert.equal(leakRes.ok, false);
  assert.ok(leakRes.checks.some((c) => c.id === "identity-scanner" && !c.ok));

  // Digest drift fails closed by default; allowPendingUpgrade scopes only to named program
  const driftedScanner = buildSyntheticElf({
    idBase58: TESTNET_IDENTITIES.scannerProgramId,
    injectBytes: [Buffer.from("proto-07-08")],
  });
  const driftPath = path.join(dir, "scanner_drifted.so");
  fs.writeFileSync(driftPath, driftedScanner);
  const strictDrift = checkTestnetProvenance({
    manifestPath,
    scannerSo: driftPath,
    vaultSo: vaultPath,
    scannerId: TESTNET_IDENTITIES.scannerProgramId,
    vaultId: TESTNET_IDENTITIES.vaultProgramId,
  });
  assert.equal(strictDrift.ok, false);
  assert.ok(strictDrift.checks.some((c) => c.id === "digest-scanner" && !c.ok));

  const scopedDrift = checkTestnetProvenance({
    manifestPath,
    scannerSo: driftPath,
    vaultSo: vaultPath,
    scannerId: TESTNET_IDENTITIES.scannerProgramId,
    vaultId: TESTNET_IDENTITIES.vaultProgramId,
    allowPendingUpgrade: ["grave_scanner"],
  });
  assert.equal(scopedDrift.ok, true);
});
