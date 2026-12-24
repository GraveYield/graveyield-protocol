// SPDX-License-Identifier: Apache-2.0
//
// Offline test suite for GY-M1-SPEC-001 15-stage local Mainnet-fork lifecycle
// orchestrator, Stage 14 11-scenario negative matrix, and Stage 15 independent
// evidence bundle verifier.

import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  ACTIVE_SCANNER_PROGRAM_ID,
  ACTIVE_VAULT_PROGRAM_ID,
  LOCAL_MAINNET_FORK_CLUSTER,
  LocalForkGuardError,
  WSOL_MINT,
} from "./cluster_guard.mjs";
import {
  STAGE14_SCENARIOS,
  NegativeMatrixError,
  buildNegativeMatrixReport,
  verifyNegativeMatrixReport,
} from "./m1_negative_matrix.mjs";
import {
  M1LifecycleError,
  M1LifecycleOrchestrator,
  M1_STAGES,
  validateStageEvidence,
} from "./m1_lifecycle_orchestrator.mjs";
import {
  EvidenceBundleError,
  M1_BUNDLE_MANIFEST_SCHEMA_VERSION,
  verifyM1EvidenceBundle,
} from "./m1_evidence_verifier.mjs";

const GENESIS_HASH = "LocalForkGenesisHash11111111111111111111111";
const FORK_SLOT = 315_000_000;
const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);
const HASH_C = "c".repeat(64);
const HASH_D = "d".repeat(64);
const ROOT_HEX = "1".repeat(64);
const ARTIFACT_SHA = "2".repeat(64);
const SCREENING_SHA = "3".repeat(64);
const SALVOR_WALLET = "Sa1vorWa11et1111111111111111111111111111111";
const LP_HOLDER_WALLET = "LpHo1derWa11et11111111111111111111111111111";
const MEME_MINT = "FiShInMint111111111111111111111111111111111";

function sha256Hex(buf) {
  return createHash("sha256").update(buf).digest("hex");
}

function makeAll11NegativeResults() {
  return STAGE14_SCENARIOS.map((s) => ({
    id: s.id,
    slug: s.slug,
    outcome: "REJECTED",
    expectedError: s.expectedErrorFamily,
    actualError: s.expectedErrorFamily,
    txSignature: `Sig${s.id.replace("-", "")}${"1".repeat(50)}`,
    feePaidLamports: "5000",
    beforeStateHash: HASH_A,
    afterStateHash: HASH_A,
    realUserFundsUsed: false,
    recordedAtIso: "2026-12-18T12:00:00.000Z",
  }));
}

function makeFull15Stages(bundleDigestPlaceholder = HASH_D) {
  const negReport = buildNegativeMatrixReport({
    results: makeAll11NegativeResults(),
    genesisHash: GENESIS_HASH,
    forkSlot: FORK_SLOT,
    now: new Date("2026-12-18T12:14:00.000Z"),
  });

  return {
    1: {
      rpcUrl: "http://127.0.0.1:8899",
      genesisHash: GENESIS_HASH,
      scannerProgramId: ACTIVE_SCANNER_PROGRAM_ID,
      vaultProgramId: ACTIVE_VAULT_PROGRAM_ID,
      scannerElfSha256: HASH_A,
      vaultElfSha256: HASH_B,
      fixtureManifestSha256: HASH_C,
      deploySignature: "DeploySig11111111111111111111111111111111111",
      protocolConfig: {
        c1MinInactivitySeconds: 7_776_000,
        c2MinCollapseBps: 9_900,
        c3MinWsolRaw: "500000000",
        c4MinLpSupplyExclusive: "1000",
        c6MinEpochGap: 2,
      },
    },
    2: {
      c1OraclePubkey: "C1Orac1ePubkey11111111111111111111111111111",
      c2OraclePubkey: "C2Orac1ePubkey11111111111111111111111111111",
      deployAuthorityPubkey: "Dep1oyAuthPubkey111111111111111111111111111",
      slotHashesVerified: true,
      custodyRecorded: true,
      registrationSignature: "OracleRegSig11111111111111111111111111111111",
    },
    3: {
      oracleMechanism: "ORACLE-001",
      pythDependency: false,
      syntheticBaseline: false,
      firstSwapSignature: "FirstSwapSig11111111111111111111111111111111",
      firstSwapSlot: 200_000_000,
      firstSwapUnixTs: 1_700_000_000,
      priceCollapseBps: 9_950,
      ed25519Verified: true,
      recordLaunchPriceSignature: "RecordLpSig111111111111111111111111111111111",
    },
    4: {
      c1Source: "grave-indexer",
      lastSwapUnixTs: 1_710_000_000,
      evaluatedUnixTs: 1_720_000_000,
      firstEligibleEpoch: 700,
      eligibilityAnchorPda: "AnchorPda1111111111111111111111111111111111",
      phase1Signature: "Phase1Sig11111111111111111111111111111111111",
    },
    5: {
      observedEpoch: 702,
      clockAccelerated: false,
      epochObservations: [
        { epoch: 700, timestampIso: "2026-12-18T10:00:00.000Z" },
        { epoch: 701, timestampIso: "2026-12-18T10:30:00.000Z" },
        { epoch: 702, timestampIso: "2026-12-18T11:00:00.000Z" },
      ],
      continuityLogPath: "continuity.jsonl",
    },
    6: {
      coinMint: MEME_MINT,
      pcMint: WSOL_MINT,
      screeningSchemaVersion: "gy.locker-screening.v2",
      screeningVerdict: "PASS",
      bestEffortLimitationRecorded: true,
      nonUncxLockDetected: false,
      unknownCustodianDetected: false,
      screeningArtifactSha256: SCREENING_SHA,
      independentAgentAttestation: {
        producerInvocationId: "op-session-001",
        reviewerInvocationId: "independent-agent-review-002",
        readOnlyAccess: true,
        verdict: "PASS",
      },
    },
    7: {
      screeningArtifactSha256: SCREENING_SHA,
      screeningWithinEvidenceWindow: true,
      criteriaBitmap: 0b111111,
      freshC1WithinSlotHashesWindow: true,
      eligibilityCertPda: "CertPda111111111111111111111111111111111111",
      phase2Signature: "Phase2Sig11111111111111111111111111111111111",
    },
    8: {
      producer: "grave-snapshotter",
      independentRevalidationPassed: true,
      sinkLedgerReconciled: true,
      derivedArtifactRoot: ROOT_HEX,
      submittedRoot: ROOT_HEX,
      artifactSha256: ARTIFACT_SHA,
      salvorWatchlist: [SALVOR_WALLET],
      lpTotalSupplyAtSnapshot: "1000000000",
      salvageSignature: "SalvageSig1111111111111111111111111111111111",
    },
    9: {
      totalSettledLamports: "1000000000",
      salvorLamports: "400000000",
      lpHolderLamports: "400000000",
      protocolLamports: "200000000",
      lpBucketUnsweepableVerified: true,
      salvorClaimedLpLeaf: false,
      salvorLeafStrandedRecorded: true,
      salvageReceiptPda: "ReceiptPda111111111111111111111111111111111",
    },
    10: {
      artifactSha256: ARTIFACT_SHA,
      reDerivedMerkleRoot: ROOT_HEX,
      onChainPoolRegistryRoot: ROOT_HEX,
      consoleArtifactSha256: ARTIFACT_SHA,
      regenerated: false,
    },
    11: {
      claimantPubkey: LP_HOLDER_WALLET,
      claimLamports: "100000000",
      expectedFloorLamports: "100000000",
      merkleProofVerified: true,
      claimsAvailableUnderPauseVerified: true,
      claimSignature: "ClaimSig111111111111111111111111111111111111",
    },
    12: {
      claimantPubkey: LP_HOLDER_WALLET,
      duplicateRejected: true,
      additionalPayoutLamports: "0",
      beforeStateHash: HASH_A,
      afterStateHash: HASH_A,
      expectedError: "AccountAlreadyInUse",
      actualError: "AccountAlreadyInUse",
    },
    13: {
      dustMemecoinLamports: "12345",
      lpBucketBeforeLamports: "300000000",
      lpBucketAfterLamports: "300000000",
      sweepExecuted: true,
      sweepSignature: "SweepSig111111111111111111111111111111111111",
      protocolTreasuryAta: "TreasuryAta11111111111111111111111111111111",
      vaultAtaClosed: true,
      receiptRecordedSweep: true,
    },
    14: {
      negativeMatrixReport: negReport,
    },
    15: {
      environment: LOCAL_MAINNET_FORK_CLUSTER,
      liveMainnetMutation: false,
      ownerAcceptanceRequired: true,
      sourceCommitSha: "6c359c5",
      toolchainSummary: "solana 2.x / anchor 0.31 / rust 1.85 / node 24.24.0",
      bundleManifestSha256: bundleDigestPlaceholder,
    },
  };
}

function buildCompleteBundleDir() {
  const dir = mkdtempSync(join(tmpdir(), "gy-m1-bundle-"));
  const stages = makeFull15Stages();
  const files = [];
  const stageFiles = {};

  const continuityContent =
    [
      JSON.stringify({
        event: "start",
        epoch: 700,
        timestampIso: "2026-12-18T10:00:00.000Z",
        clockAccelerated: false,
      }),
      JSON.stringify({
        event: "epoch_tick",
        epoch: 701,
        timestampIso: "2026-12-18T10:30:00.000Z",
        clockAccelerated: false,
      }),
      JSON.stringify({
        event: "epoch_tick",
        epoch: 702,
        timestampIso: "2026-12-18T11:00:00.000Z",
        clockAccelerated: false,
      }),
    ].join("\n") + "\n";
  writeFileSync(join(dir, "continuity.jsonl"), continuityContent, "utf8");
  files.push({
    path: "continuity.jsonl",
    sha256: sha256Hex(Buffer.from(continuityContent, "utf8")),
  });

  for (let s = 1; s <= 14; s++) {
    const rel = `stage_${String(s).padStart(2, "0")}.json`;
    const body = JSON.stringify(stages[s], null, 2) + "\n";
    writeFileSync(join(dir, rel), body, "utf8");
    files.push({ path: rel, sha256: sha256Hex(Buffer.from(body, "utf8")) });
    stageFiles[String(s)] = rel;
  }

  // Compute canonical digest over continuity + stages 1..14 for Stage 15
  const preStage15Digest = sha256Hex(
    [...files]
      .sort((a, b) => a.path.localeCompare(b.path))
      .map((f) => `${f.path}:${f.sha256}`)
      .join("\n"),
  );
  stages[15].bundleManifestSha256 = preStage15Digest;
  const s15Rel = "stage_15.json";
  const s15Body = JSON.stringify(stages[15], null, 2) + "\n";
  writeFileSync(join(dir, s15Rel), s15Body, "utf8");
  files.push({ path: s15Rel, sha256: sha256Hex(Buffer.from(s15Body, "utf8")) });
  stageFiles["15"] = s15Rel;

  const manifest = {
    schemaVersion: M1_BUNDLE_MANIFEST_SCHEMA_VERSION,
    runId: "m1-local-fork-run-001",
    startedAtIso: "2026-12-18T10:00:00.000Z",
    environment: LOCAL_MAINNET_FORK_CLUSTER,
    liveMainnetMutation: false,
    forkProvenance: {
      cluster: LOCAL_MAINNET_FORK_CLUSTER,
      genesisHash: GENESIS_HASH,
      forkSlot: FORK_SLOT,
      stampedAtIso: "2026-12-18T12:15:00.000Z",
    },
    continuityLogPath: "continuity.jsonl",
    stageFiles,
    files,
  };
  writeFileSync(
    join(dir, "bundle_manifest.json"),
    JSON.stringify(manifest, null, 2) + "\n",
    "utf8",
  );
  return { dir, manifest };
}

test("Stage 14 negative matrix: accepts all 11 scenarios and rejects missing or mutated state", () => {
  const report = buildNegativeMatrixReport({
    results: makeAll11NegativeResults(),
    genesisHash: GENESIS_HASH,
    forkSlot: FORK_SLOT,
  });
  assert.equal(report.totalScenarios, 11);
  assert.equal(report.passedScenarios, 11);
  assert.equal(report.environment, LOCAL_MAINNET_FORK_CLUSTER);
  assert.equal(verifyNegativeMatrixReport(report).allPassed, true);

  // Missing 1 scenario (10/11) fails closed
  assert.throws(
    () =>
      buildNegativeMatrixReport({
        results: makeAll11NegativeResults().slice(0, 10),
        genesisHash: GENESIS_HASH,
        forkSlot: FORK_SLOT,
      }),
    (err) => err instanceof NegativeMatrixError && err.code === "incomplete-matrix",
  );

  // Zero-movement violation fails closed
  const badState = makeAll11NegativeResults();
  badState[0].afterStateHash = HASH_B;
  assert.throws(
    () =>
      buildNegativeMatrixReport({
        results: badState,
        genesisHash: GENESIS_HASH,
        forkSlot: FORK_SLOT,
      }),
    (err) => err instanceof NegativeMatrixError && err.code === "zero-movement-violated",
  );
});

test("M1LifecycleOrchestrator: walks all 15 stages, persists state, and enforces fail-closed gates", () => {
  const dir = mkdtempSync(join(tmpdir(), "gy-m1-orch-"));
  const statePath = join(dir, "m1_run_state.json");
  const orch = new M1LifecycleOrchestrator({
    genesisHash: GENESIS_HASH,
    forkSlot: FORK_SLOT,
    runId: "m1-run-001",
  });
  const stages = makeFull15Stages();
  for (const s of M1_STAGES) {
    orch.recordStage(s.stage, stages[s.stage]);
  }
  const snap = orch.save(statePath);
  assert.equal(snap.allStagesPassed, true);
  assert.equal(snap.completedCount, 15);
  assert.equal(snap.nextPendingStage, null);

  const reloaded = M1LifecycleOrchestrator.load(statePath);
  assert.equal(reloaded.completedCount(), 15);

  // Stage 1 rejects retired legacy program ID
  assert.throws(
    () =>
      validateStageEvidence(1, {
        ...stages[1],
        scannerProgramId: "Bd5smhQgMrvcRw9j659MNTKySpBJsKZLBKtinCAGs7rg",
      }),
    (err) => err instanceof LocalForkGuardError && err.code === "retired-program-id",
  );

  // Stage 2 rejects identical C1/C2 oracle pubkeys
  assert.throws(
    () =>
      validateStageEvidence(
        2,
        { ...stages[2], c2OraclePubkey: stages[2].c1OraclePubkey },
        { 1: stages[1] },
      ),
    (err) => err instanceof M1LifecycleError && err.code === "oracle-key-collision",
  );

  // Stage 3 rejects Pyth dependency
  assert.throws(
    () =>
      validateStageEvidence(
        3,
        { ...stages[3], pythDependency: true },
        { 1: stages[1], 2: stages[2] },
      ),
    (err) => err instanceof M1LifecycleError && err.code === "pyth-prohibited",
  );

  // Stage 6 rejects self-review (producer === reviewer)
  assert.throws(
    () =>
      validateStageEvidence(
        6,
        {
          ...stages[6],
          independentAgentAttestation: {
            ...stages[6].independentAgentAttestation,
            reviewerInvocationId: stages[6].independentAgentAttestation.producerInvocationId,
          },
        },
        { 5: stages[5] },
      ),
    (err) => err instanceof M1LifecycleError && err.code === "self-review-prohibited",
  );

  // Stage 7 cannot run before Stage 6
  assert.throws(
    () => validateStageEvidence(7, stages[7], { 5: stages[5] }),
    (err) => err instanceof M1LifecycleError && err.code === "prerequisite-incomplete",
  );

  // Stage 1 rejects non-40/40/20 protocolConfig share BPS when provided
  assert.throws(
    () =>
      validateStageEvidence(1, {
        ...stages[1],
        protocolConfig: {
          ...stages[1].protocolConfig,
          salvorShareBps: 5_000,
          lpHolderShareBps: 3_000,
          protocolShareBps: 2_000,
        },
      }),
    (err) => err instanceof M1LifecycleError && err.code === "share-split-mismatch",
  );

  // Stage 9 accepts exact normative D7 floor-remainder splits (including +1/+2 floor remainders)
  for (const [total, salvor, lpHolder, protocol] of [
    ["74423", "29769", "29769", "14885"],
    ["9999", "3999", "3999", "2001"],
    ["1", "0", "0", "1"],
  ]) {
    validateStageEvidence(
      9,
      {
        ...stages[9],
        totalSettledLamports: total,
        salvorLamports: salvor,
        lpHolderLamports: lpHolder,
        protocolLamports: protocol,
      },
      { 8: stages[8] },
    );
  }

  // Stage 9 rejects even a 1-lamport protocol overpayment skim on multiples of 5 or odd totals
  for (const [total, salvor, lpHolder, protocol] of [
    ["1000000", "399999", "400000", "200001"],
    ["1000000", "399999", "399999", "200002"],
    ["74423", "29769", "29768", "14886"],
  ]) {
    assert.throws(
      () =>
        validateStageEvidence(
          9,
          {
            ...stages[9],
            totalSettledLamports: total,
            salvorLamports: salvor,
            lpHolderLamports: lpHolder,
            protocolLamports: protocol,
          },
          { 8: stages[8] },
        ),
      (err) => err instanceof M1LifecycleError && err.code === "protocol-ceiling-exceeded",
    );
  }

  // Stage 9 rejects skewed salvor/lpHolder splits even when protocol <= 20%
  for (const [total, salvor, lpHolder, protocol] of [
    ["1000000", "800000", "0", "200000"],
    ["1000000", "0", "800000", "200000"],
    ["1000000", "1000000", "0", "0"],
  ]) {
    assert.throws(
      () =>
        validateStageEvidence(
          9,
          {
            ...stages[9],
            totalSettledLamports: total,
            salvorLamports: salvor,
            lpHolderLamports: lpHolder,
            protocolLamports: protocol,
          },
          { 8: stages[8] },
        ),
      (err) => err instanceof M1LifecycleError && err.code === "share-split-mismatch",
    );
  }

  // Stage 9 rejects Salvor claiming its LP leaf (stranded D-04 invariant)
  assert.throws(
    () => validateStageEvidence(9, { ...stages[9], salvorClaimedLpLeaf: true }, { 8: stages[8] }),
    (err) => err instanceof M1LifecycleError && err.code === "p2-salvor-renunciation-violated",
  );

  // Cannot overwrite Stage 8 once Stage 9+ is recorded (immutability)
  assert.throws(
    () => orch.recordStage(8, stages[8]),
    (err) => err instanceof M1LifecycleError && err.code === "stage-immutable",
  );

  // Stage 10 rejects drifted Stage 8 artifact SHA-256
  assert.throws(
    () =>
      validateStageEvidence(
        10,
        { ...stages[10], artifactSha256: HASH_C },
        { 8: stages[8], 9: stages[9] },
      ),
    (err) => err instanceof M1LifecycleError && err.code === "immutable-artifact-drift",
  );

  // Stage 14 preserves optional observedCustomCode & observedErrorMessage and rejects invalid codes
  const annotated = makeAll11NegativeResults();
  annotated[0].observedCustomCode = 7003;
  annotated[0].observedErrorMessage = "ProtocolPaused";
  const annotatedReport = buildNegativeMatrixReport({
    results: annotated,
    genesisHash: GENESIS_HASH,
    forkSlot: FORK_SLOT,
  });
  assert.equal(annotatedReport.scenarios[0].observedCustomCode, 7003);
  assert.equal(annotatedReport.scenarios[0].observedErrorMessage, "ProtocolPaused");
  assert.equal(verifyNegativeMatrixReport(annotatedReport).scenarios[0].observedCustomCode, 7003);

  const badCode = makeAll11NegativeResults();
  badCode[0].observedCustomCode = -1;
  assert.throws(
    () =>
      buildNegativeMatrixReport({
        results: badCode,
        genesisHash: GENESIS_HASH,
        forkSlot: FORK_SLOT,
      }),
    (err) => err instanceof NegativeMatrixError && err.code === "invalid-custom-code",
  );
});

test("Stage 15 Evidence Bundle Verifier: passes valid bundle and rejects tampering or leaked secrets", () => {
  const { dir } = buildCompleteBundleDir();
  const verdict = verifyM1EvidenceBundle(dir);
  assert.equal(verdict.verdict, "PASS");
  assert.equal(verdict.verifiedStages, 15);
  assert.equal(verdict.environment, LOCAL_MAINNET_FORK_CLUSTER);
  assert.equal(verdict.liveMainnetMutation, false);
  assert.equal(verdict.ownerAcceptanceRequired, true);

  // Tampering a single stage file fails SHA-256 verification
  const tampered = buildCompleteBundleDir();
  writeFileSync(join(tampered.dir, "stage_09.json"), JSON.stringify({ tampered: true }), "utf8");
  assert.throws(
    () => verifyM1EvidenceBundle(tampered.dir),
    (err) => err instanceof EvidenceBundleError && err.code === "sha256-mismatch",
  );

  // Leaked RPC API key inside continuity log fails secret scan
  const leaky = buildCompleteBundleDir();
  const badLog =
    JSON.stringify({
      event: "start",
      rpc: "https://mainnet.helius-rpc.com/?api-key=super-secret-value",
      timestampIso: "2026-12-18T10:00:00.000Z",
    }) + "\n";
  writeFileSync(join(leaky.dir, "continuity.jsonl"), badLog, "utf8");
  const leakyManifest = leaky.manifest;
  leakyManifest.files[0].sha256 = sha256Hex(Buffer.from(badLog, "utf8"));
  writeFileSync(
    join(leaky.dir, "bundle_manifest.json"),
    JSON.stringify(leakyManifest, null, 2) + "\n",
    "utf8",
  );
  assert.throws(
    () => verifyM1EvidenceBundle(leaky.dir),
    (err) => err instanceof EvidenceBundleError && err.code === "secret-leak-detected",
  );

  // Leaked secret in an unmanifested companion file (e.g. 06-review/*.md) also fails closed
  const unmanifestedLeak = buildCompleteBundleDir();
  mkdirSync(join(unmanifestedLeak.dir, "06-review"), { recursive: true });
  writeFileSync(
    join(unmanifestedLeak.dir, "06-review", "notes.md"),
    "rpc=https://mainnet.helius-rpc.com/?api-key=leaked-in-unmanifested\n",
    "utf8",
  );
  assert.throws(
    () => verifyM1EvidenceBundle(unmanifestedLeak.dir),
    (err) => err instanceof EvidenceBundleError && err.code === "secret-leak-detected",
  );

  // Cross-file artifact hash mismatch fails closed when stage_08_snapshot.json is manifested
  const crossMismatch = buildCompleteBundleDir();
  const snapBody = JSON.stringify({ merkle_root: ROOT_HEX }) + "\n";
  writeFileSync(join(crossMismatch.dir, "stage_08_snapshot.json"), snapBody, "utf8");
  crossMismatch.manifest.files.push({
    path: "stage_08_snapshot.json",
    sha256: sha256Hex(Buffer.from(snapBody, "utf8")),
  });
  writeFileSync(
    join(crossMismatch.dir, "bundle_manifest.json"),
    JSON.stringify(crossMismatch.manifest, null, 2) + "\n",
    "utf8",
  );
  assert.throws(
    () => verifyM1EvidenceBundle(crossMismatch.dir),
    (err) => err instanceof EvidenceBundleError && err.code === "artifact-hash-mismatch",
  );
});
