#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §4 — 15-Stage Local Mainnet-Fork Lifecycle Orchestrator.
//
// Enforces the exact 15-stage M1 lifecycle order, per-stage fail-closed
// protocol/governance gates, and cross-stage invariants:
//   - Stage 1..15 strict prerequisite ordering (incl. Stage 6 before Stage 7)
//   - Active NS-3 program IDs only (retired legacy program IDs rejected)
//   - C1 >= 7,776,000s actual elapsed inactivity via canonical grave-indexer
//   - C2 ORACLE-001 (168-byte Ed25519 first-swap baseline, >= 9,900 bps, zero Pyth)
//   - C3 >= 500,000,000 raw WSOL on pc_mint (D-01), C4 > 1,000, C5 == 0, C6 >= 2 epochs
//   - GY-OPS-RB-05 v2 locker screening with GY-D5-AGENT-REVIEW-001 independent-agent
//     attestation (reviewer invocation !== producer invocation)
//   - Rust grave-snapshotter sole production producer + immutable Stage 8 -> Stage 10 SHA-256
//   - Exact 40/40/20 settlement reconciliation + stranded D-04 Salvor P2 leaf invariant
//   - Stage 14 11/11 negative matrix + Stage 15 local-mainnet-fork evidence retention.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import {
  ACTIVE_SCANNER_PROGRAM_ID,
  ACTIVE_VAULT_PROGRAM_ID,
  LOCAL_MAINNET_FORK_CLUSTER,
  WSOL_MINT,
  assertLocalForkGenesisHash,
  assertLoopbackRpcUrl,
  assertNotRetiredProgramId,
  redactRpcUrlForLogs,
  stampLocalForkEvidence,
} from "./cluster_guard.mjs";
import { verifyNegativeMatrixReport } from "./m1_negative_matrix.mjs";

export const M1_ORCHESTRATOR_SCHEMA_VERSION = "gy-m1-lifecycle-state-v1";

/** Preserved GY-M1-SPEC-001 §2.1 eligibility thresholds (non-weakening). */
export const M1_THRESHOLDS = Object.freeze({
  C1_MIN_INACTIVITY_SECONDS: 7_776_000,
  C2_MIN_COLLAPSE_BPS: 9_900,
  C3_MIN_WSOL_RAW: 500_000_000n,
  C4_MIN_LP_SUPPLY_EXCLUSIVE: 1_000n,
  C5_REQUIRED_LOCKED_LP: 0n,
  C6_MIN_EPOCH_GAP: 2,
  SALVOR_SHARE_BPS: 4_000n,
  LP_HOLDER_SHARE_BPS: 4_000n,
  PROTOCOL_SHARE_CEILING_BPS: 2_000n,
  BPS_DENOMINATOR: 10_000n,
});

const SHA256_RE = /^[0-9a-f]{64}$/;
const UNSIGNED_INT_RE = /^[0-9]+$/;

export class M1LifecycleError extends Error {
  constructor(code, stage, message, details = undefined) {
    super(`m1-lifecycle(stage=${stage}, ${code}): ${message}`);
    this.name = "M1LifecycleError";
    this.code = code;
    this.stage = stage;
    if (details !== undefined) {
      this.details = details;
    }
  }
}

/**
 * Canonical 15-stage M1 lifecycle definition (GY-M1-SPEC-001 §4).
 */
export const M1_STAGES = Object.freeze([
  Object.freeze({
    stage: 1,
    id: "stage-01",
    name: "Fork deployment and configuration",
    prereqs: [],
  }),
  Object.freeze({ stage: 2, id: "stage-02", name: "Oracle setup", prereqs: [1] }),
  Object.freeze({
    stage: 3,
    id: "stage-03",
    name: "Genuine launch-price attestation",
    prereqs: [2],
  }),
  Object.freeze({ stage: 4, id: "stage-04", name: "Phase 1 evaluation", prereqs: [3] }),
  Object.freeze({ stage: 5, id: "stage-05", name: "Two actual epoch transitions", prereqs: [4] }),
  Object.freeze({
    stage: 6,
    id: "stage-06",
    name: "Six-criteria certification and locker screening",
    prereqs: [5],
  }),
  Object.freeze({
    stage: 7,
    id: "stage-07",
    name: "Phase 2 evaluation and certification submission",
    prereqs: [6],
  }),
  Object.freeze({
    stage: 8,
    id: "stage-08",
    name: "Snapshot validation and authorized salvage",
    prereqs: [7],
  }),
  Object.freeze({
    stage: 9,
    id: "stage-09",
    name: "40/40/20 settlement reconciliation",
    prereqs: [8],
  }),
  Object.freeze({
    stage: 10,
    id: "stage-10",
    name: "Snapshot/Merkle artifact verification and final evidence package",
    prereqs: [9],
  }),
  Object.freeze({
    stage: 11,
    id: "stage-11",
    name: "At least one legitimate LP-holder claim",
    prereqs: [10],
  }),
  Object.freeze({ stage: 12, id: "stage-12", name: "Duplicate claim rejection", prereqs: [11] }),
  Object.freeze({ stage: 13, id: "stage-13", name: "Dust accounting", prereqs: [12] }),
  Object.freeze({ stage: 14, id: "stage-14", name: "Failure and pause scenarios", prereqs: [13] }),
  Object.freeze({
    stage: 15,
    id: "stage-15",
    name: "Evidence retention and final acceptance",
    prereqs: [14],
  }),
]);

const STAGE_BY_NUM = new Map(M1_STAGES.map((s) => [s.stage, s]));

function requireNonEmptyString(val, field, stage) {
  if (typeof val !== "string" || val.trim().length === 0) {
    throw new M1LifecycleError("missing-field", stage, `${field} must be a non-empty string`);
  }
  return val.trim();
}

function requireSha256(val, field, stage) {
  if (typeof val !== "string" || !SHA256_RE.test(val)) {
    throw new M1LifecycleError(
      "invalid-sha256",
      stage,
      `${field} must be a 64-character lowercase hex SHA-256`,
    );
  }
  return val;
}

function requireUnsignedBigInt(val, field, stage) {
  const s = typeof val === "bigint" ? val.toString() : String(val);
  if (!UNSIGNED_INT_RE.test(s)) {
    throw new M1LifecycleError("invalid-u64", stage, `${field} must be a non-negative integer`);
  }
  return BigInt(s);
}

function requireSafeInt(val, field, stage) {
  if (!Number.isSafeInteger(val)) {
    throw new M1LifecycleError("invalid-int", stage, `${field} must be a safe integer`);
  }
  return val;
}

/**
 * Validate a single stage's evidence payload against GY-M1-SPEC-001 §4 gates
 * and cross-stage invariants using previously recorded `completedStages`.
 */
export function validateStageEvidence(stageNum, evidence, completedStages = {}) {
  const spec = STAGE_BY_NUM.get(stageNum);
  if (!spec) {
    throw new M1LifecycleError("unknown-stage", stageNum, `invalid M1 stage number: ${stageNum}`);
  }
  if (!evidence || typeof evidence !== "object") {
    throw new M1LifecycleError("invalid-evidence", stageNum, "stage evidence must be an object");
  }

  for (const prereq of spec.prereqs) {
    if (!completedStages[prereq]) {
      throw new M1LifecycleError(
        "prerequisite-incomplete",
        stageNum,
        `stage ${stageNum} requires stage ${prereq} to be completed first`,
      );
    }
  }

  switch (stageNum) {
    case 1: {
      assertLoopbackRpcUrl(evidence.rpcUrl);
      assertLocalForkGenesisHash(evidence.genesisHash);
      const scannerId = assertNotRetiredProgramId(evidence.scannerProgramId, "scannerProgramId");
      const vaultId = assertNotRetiredProgramId(evidence.vaultProgramId, "vaultProgramId");
      if (scannerId !== ACTIVE_SCANNER_PROGRAM_ID) {
        throw new M1LifecycleError(
          "unexpected-program-id",
          1,
          `scannerProgramId ${scannerId} !== active NS-3 ${ACTIVE_SCANNER_PROGRAM_ID}`,
        );
      }
      if (vaultId !== ACTIVE_VAULT_PROGRAM_ID) {
        throw new M1LifecycleError(
          "unexpected-program-id",
          1,
          `vaultProgramId ${vaultId} !== active NS-3 ${ACTIVE_VAULT_PROGRAM_ID}`,
        );
      }
      requireSha256(evidence.scannerElfSha256, "scannerElfSha256", 1);
      requireSha256(evidence.vaultElfSha256, "vaultElfSha256", 1);
      requireSha256(evidence.fixtureManifestSha256, "fixtureManifestSha256", 1);
      requireNonEmptyString(evidence.deploySignature, "deploySignature", 1);
      const cfg = evidence.protocolConfig;
      if (!cfg || typeof cfg !== "object") {
        throw new M1LifecycleError("missing-config", 1, "protocolConfig readback is required");
      }
      if (
        requireSafeInt(cfg.c1MinInactivitySeconds, "protocolConfig.c1MinInactivitySeconds", 1) <
        M1_THRESHOLDS.C1_MIN_INACTIVITY_SECONDS
      ) {
        throw new M1LifecycleError("weakened-threshold", 1, "C1 threshold below 7,776,000s");
      }
      if (
        requireSafeInt(cfg.c2MinCollapseBps, "protocolConfig.c2MinCollapseBps", 1) <
        M1_THRESHOLDS.C2_MIN_COLLAPSE_BPS
      ) {
        throw new M1LifecycleError("weakened-threshold", 1, "C2 threshold below 9,900 bps");
      }
      if (
        requireUnsignedBigInt(cfg.c3MinWsolRaw, "protocolConfig.c3MinWsolRaw", 1) <
        M1_THRESHOLDS.C3_MIN_WSOL_RAW
      ) {
        throw new M1LifecycleError("weakened-threshold", 1, "C3 threshold below 500,000,000 raw");
      }
      if (
        requireUnsignedBigInt(
          cfg.c4MinLpSupplyExclusive,
          "protocolConfig.c4MinLpSupplyExclusive",
          1,
        ) < M1_THRESHOLDS.C4_MIN_LP_SUPPLY_EXCLUSIVE
      ) {
        throw new M1LifecycleError("weakened-threshold", 1, "C4 threshold below 1,000");
      }
      if (
        requireSafeInt(cfg.c6MinEpochGap, "protocolConfig.c6MinEpochGap", 1) <
        M1_THRESHOLDS.C6_MIN_EPOCH_GAP
      ) {
        throw new M1LifecycleError("weakened-threshold", 1, "C6 epoch gap below 2");
      }
      if (
        cfg.salvorShareBps !== undefined ||
        cfg.lpHolderShareBps !== undefined ||
        cfg.protocolShareBps !== undefined
      ) {
        const salvorBps = BigInt(
          requireSafeInt(cfg.salvorShareBps, "protocolConfig.salvorShareBps", 1),
        );
        const lpBps = BigInt(
          requireSafeInt(cfg.lpHolderShareBps, "protocolConfig.lpHolderShareBps", 1),
        );
        const protoBps = BigInt(
          requireSafeInt(cfg.protocolShareBps, "protocolConfig.protocolShareBps", 1),
        );
        if (
          salvorBps !== M1_THRESHOLDS.SALVOR_SHARE_BPS ||
          lpBps !== M1_THRESHOLDS.LP_HOLDER_SHARE_BPS ||
          protoBps !== M1_THRESHOLDS.PROTOCOL_SHARE_CEILING_BPS
        ) {
          throw new M1LifecycleError(
            "share-split-mismatch",
            1,
            `protocolConfig shares must be 4000/4000/2000 bps (got ${salvorBps}/${lpBps}/${protoBps})`,
          );
        }
      }
      return {
        ...evidence,
        rpcUrl: redactRpcUrlForLogs(evidence.rpcUrl),
      };
    }

    case 2: {
      const c1Oracle = requireNonEmptyString(evidence.c1OraclePubkey, "c1OraclePubkey", 2);
      const c2Oracle = requireNonEmptyString(evidence.c2OraclePubkey, "c2OraclePubkey", 2);
      const deployAuth = requireNonEmptyString(
        evidence.deployAuthorityPubkey,
        "deployAuthorityPubkey",
        2,
      );
      if (c1Oracle === c2Oracle) {
        throw new M1LifecycleError(
          "oracle-key-collision",
          2,
          "C1 activity oracle and C2 launch-price oracle must be separate identities",
        );
      }
      if (c1Oracle === deployAuth || c2Oracle === deployAuth) {
        throw new M1LifecycleError(
          "oracle-deploy-key-collision",
          2,
          "oracle identities must be separate from deployment authority (§1.3)",
        );
      }
      if (evidence.slotHashesVerified !== true) {
        throw new M1LifecycleError(
          "slothashes-unverified",
          2,
          "SlotHashes sysvar verification gate must pass before progressing",
        );
      }
      if (evidence.custodyRecorded !== true) {
        throw new M1LifecycleError("custody-unrecorded", 2, "oracle custody record is required");
      }
      requireNonEmptyString(evidence.registrationSignature, "registrationSignature", 2);
      return evidence;
    }

    case 3: {
      if (evidence.oracleMechanism !== "ORACLE-001") {
        throw new M1LifecycleError(
          "invalid-c2-mechanism",
          3,
          `M1 requires ORACLE-001 (DR-004), got ${String(evidence.oracleMechanism)}`,
        );
      }
      if (evidence.pythDependency !== false) {
        throw new M1LifecycleError("pyth-prohibited", 3, "zero Pyth dependency is allowed in M1");
      }
      if (evidence.syntheticBaseline !== false) {
        throw new M1LifecycleError(
          "synthetic-baseline-prohibited",
          3,
          "fabricated or backdated launch price is strictly prohibited",
        );
      }
      requireNonEmptyString(evidence.firstSwapSignature, "firstSwapSignature", 3);
      requireSafeInt(evidence.firstSwapSlot, "firstSwapSlot", 3);
      requireSafeInt(evidence.firstSwapUnixTs, "firstSwapUnixTs", 3);
      const collapseBps = requireSafeInt(evidence.priceCollapseBps, "priceCollapseBps", 3);
      if (collapseBps < M1_THRESHOLDS.C2_MIN_COLLAPSE_BPS) {
        throw new M1LifecycleError(
          "c2-not-met",
          3,
          `priceCollapseBps ${collapseBps} < required ${M1_THRESHOLDS.C2_MIN_COLLAPSE_BPS}`,
        );
      }
      if (evidence.ed25519Verified !== true) {
        throw new M1LifecycleError("c2-sig-unverified", 3, "C2 Ed25519 signature must be verified");
      }
      requireNonEmptyString(evidence.recordLaunchPriceSignature, "recordLaunchPriceSignature", 3);
      return evidence;
    }

    case 4: {
      if (evidence.c1Source !== "grave-indexer") {
        throw new M1LifecycleError(
          "non-canonical-c1-source",
          4,
          `Q-05 requires canonical grave-indexer C1 source, got ${String(evidence.c1Source)}`,
        );
      }
      const lastSwapTs = requireSafeInt(evidence.lastSwapUnixTs, "lastSwapUnixTs", 4);
      const evalTs = requireSafeInt(evidence.evaluatedUnixTs, "evaluatedUnixTs", 4);
      const elapsed = evalTs - lastSwapTs;
      if (elapsed < M1_THRESHOLDS.C1_MIN_INACTIVITY_SECONDS) {
        throw new M1LifecycleError(
          "c1-not-met",
          4,
          `actual elapsed inactivity ${elapsed}s < ${M1_THRESHOLDS.C1_MIN_INACTIVITY_SECONDS}s`,
        );
      }
      requireSafeInt(evidence.firstEligibleEpoch, "firstEligibleEpoch", 4);
      requireNonEmptyString(evidence.eligibilityAnchorPda, "eligibilityAnchorPda", 4);
      requireNonEmptyString(evidence.phase1Signature, "phase1Signature", 4);
      return evidence;
    }

    case 5: {
      const stage4 = completedStages[4];
      const observedEpoch = requireSafeInt(evidence.observedEpoch, "observedEpoch", 5);
      const gap = observedEpoch - stage4.firstEligibleEpoch;
      if (gap < M1_THRESHOLDS.C6_MIN_EPOCH_GAP) {
        throw new M1LifecycleError(
          "c6-not-met",
          5,
          `epoch gap ${gap} (${stage4.firstEligibleEpoch} -> ${observedEpoch}) < required 2`,
        );
      }
      if (evidence.clockAccelerated !== false) {
        throw new M1LifecycleError(
          "clock-acceleration-prohibited",
          5,
          "clock acceleration or epoch skipping is prohibited (§1.2)",
        );
      }
      if (!Array.isArray(evidence.epochObservations) || evidence.epochObservations.length < 3) {
        throw new M1LifecycleError(
          "insufficient-epoch-observations",
          5,
          "must record at least 3 independent epoch observations spanning >= 2 transitions",
        );
      }
      let prevObsEpoch = -Infinity;
      for (const obs of evidence.epochObservations) {
        const ep = requireSafeInt(obs?.epoch, "epochObservations[].epoch", 5);
        if (ep < prevObsEpoch) {
          throw new M1LifecycleError(
            "non-monotonic-epochs",
            5,
            `epochObservations regressed from ${prevObsEpoch} to ${ep}`,
          );
        }
        prevObsEpoch = ep;
      }
      const firstObsEpoch = evidence.epochObservations[0].epoch;
      const lastObsEpoch = evidence.epochObservations[evidence.epochObservations.length - 1].epoch;
      if (lastObsEpoch - firstObsEpoch < M1_THRESHOLDS.C6_MIN_EPOCH_GAP) {
        throw new M1LifecycleError(
          "insufficient-epoch-span",
          5,
          `epochObservations span ${lastObsEpoch - firstObsEpoch} (< 2 actual transitions)`,
        );
      }
      requireNonEmptyString(evidence.continuityLogPath, "continuityLogPath", 5);
      return evidence;
    }

    case 6: {
      if (evidence.pcMint !== WSOL_MINT || !evidence.coinMint || evidence.coinMint === WSOL_MINT) {
        throw new M1LifecycleError(
          "d01-sourcing-violated",
          6,
          "D-01 requires pcMint === WSOL and coinMint !== WSOL",
        );
      }
      if (evidence.screeningSchemaVersion !== "gy.locker-screening.v2") {
        throw new M1LifecycleError(
          "invalid-screening-schema",
          6,
          `Stage 6 requires gy.locker-screening.v2, got ${String(evidence.screeningSchemaVersion)}`,
        );
      }
      if (evidence.screeningVerdict !== "PASS") {
        throw new M1LifecycleError(
          "locker-screening-failed",
          6,
          `locker screening verdict must be PASS, got ${String(evidence.screeningVerdict)}`,
        );
      }
      if (evidence.bestEffortLimitationRecorded !== true) {
        throw new M1LifecycleError(
          "missing-best-effort-disclosure",
          6,
          "mandatory best-effort limitation must be recorded",
        );
      }
      if (evidence.nonUncxLockDetected !== false || evidence.unknownCustodianDetected !== false) {
        throw new M1LifecycleError(
          "locker-disqualification",
          6,
          "detected non-UNCX lock or unknown custodian disqualifies pool",
        );
      }
      const att = evidence.independentAgentAttestation;
      if (!att || typeof att !== "object") {
        throw new M1LifecycleError(
          "missing-agent-attestation",
          6,
          "GY-D5-AGENT-REVIEW-001 independent-agent attestation is required",
        );
      }
      const prodId = requireNonEmptyString(att.producerInvocationId, "producerInvocationId", 6);
      const revId = requireNonEmptyString(att.reviewerInvocationId, "reviewerInvocationId", 6);
      if (prodId === revId) {
        throw new M1LifecycleError(
          "self-review-prohibited",
          6,
          "producer invocation must not review its own work (GY-D5-AGENT-REVIEW-001)",
        );
      }
      if (att.readOnlyAccess !== true || att.verdict !== "PASS") {
        throw new M1LifecycleError(
          "invalid-agent-attestation",
          6,
          "independent-agent attestation must have readOnlyAccess=true and verdict=PASS",
        );
      }
      requireSha256(evidence.screeningArtifactSha256, "screeningArtifactSha256", 6);
      return evidence;
    }

    case 7: {
      const stage6 = completedStages[6];
      if (evidence.screeningArtifactSha256 !== stage6.screeningArtifactSha256) {
        throw new M1LifecycleError(
          "screening-hash-mismatch",
          7,
          "Stage 7 must reference the exact Stage 6 locker-screening artifact SHA-256",
        );
      }
      if (evidence.screeningWithinEvidenceWindow !== true) {
        throw new M1LifecycleError(
          "screening-window-expired",
          7,
          "Stage 6 screening artifact must remain within valid evidence window",
        );
      }
      if (evidence.criteriaBitmap !== 0b111111) {
        throw new M1LifecycleError(
          "criteria-bitmap-incomplete",
          7,
          `C1-C6 criteriaBitmap must equal 63 (0b111111), got ${String(evidence.criteriaBitmap)}`,
        );
      }
      if (evidence.freshC1WithinSlotHashesWindow !== true) {
        throw new M1LifecycleError(
          "stale-c1-window",
          7,
          "fresh C1 attestation within SlotHashes window is required",
        );
      }
      requireNonEmptyString(evidence.eligibilityCertPda, "eligibilityCertPda", 7);
      requireNonEmptyString(evidence.phase2Signature, "phase2Signature", 7);
      return evidence;
    }

    case 8: {
      if (evidence.producer !== "grave-snapshotter") {
        throw new M1LifecycleError(
          "non-rust-snapshot-producer",
          8,
          `Stage 8 requires Rust grave-snapshotter as sole producer, got ${String(evidence.producer)}`,
        );
      }
      if (evidence.independentRevalidationPassed !== true) {
        throw new M1LifecycleError(
          "revalidation-incomplete",
          8,
          "independent endpoint revalidation must pass before salvage",
        );
      }
      if (evidence.sinkLedgerReconciled !== true) {
        throw new M1LifecycleError(
          "sink-ledger-unreconciled",
          8,
          "owner-approved sink ledger must be reconciled before salvage",
        );
      }
      const derivedRoot = requireSha256(evidence.derivedArtifactRoot, "derivedArtifactRoot", 8);
      const submittedRoot = requireSha256(evidence.submittedRoot, "submittedRoot", 8);
      if (derivedRoot !== submittedRoot) {
        throw new M1LifecycleError(
          "root-mismatch",
          8,
          "submitted salvage Merkle root !== derived Rust artifact root",
        );
      }
      requireSha256(evidence.artifactSha256, "artifactSha256", 8);
      if (!Array.isArray(evidence.salvorWatchlist) || evidence.salvorWatchlist.length === 0) {
        throw new M1LifecycleError(
          "missing-salvor-watchlist",
          8,
          "Salvor P2 no-claim project-wallet watchlist must be recorded",
        );
      }
      requireUnsignedBigInt(evidence.lpTotalSupplyAtSnapshot, "lpTotalSupplyAtSnapshot", 8);
      requireNonEmptyString(evidence.salvageSignature, "salvageSignature", 8);
      return evidence;
    }

    case 9: {
      const total = requireUnsignedBigInt(evidence.totalSettledLamports, "totalSettledLamports", 9);
      const salvor = requireUnsignedBigInt(evidence.salvorLamports, "salvorLamports", 9);
      const lpHolder = requireUnsignedBigInt(evidence.lpHolderLamports, "lpHolderLamports", 9);
      const protocol = requireUnsignedBigInt(evidence.protocolLamports, "protocolLamports", 9);
      if (total <= 0n) {
        throw new M1LifecycleError("zero-settlement", 9, "totalSettledLamports must be positive");
      }
      if (salvor + lpHolder + protocol !== total) {
        throw new M1LifecycleError(
          "conservation-violated",
          9,
          `40/40/20 conservation failed: ${salvor} + ${lpHolder} + ${protocol} !== ${total}`,
        );
      }
      // Normative D7 split_proceeds (programs/grave-vault/src/instructions/salvage_pool.rs):
      // salvor and lp_holder are each floored to integer lamports and protocol receives the
      // exact conservation remainder (total - salvor - lpHolder).
      const expectedSalvor =
        (total * M1_THRESHOLDS.SALVOR_SHARE_BPS) / M1_THRESHOLDS.BPS_DENOMINATOR;
      const expectedLpHolder =
        (total * M1_THRESHOLDS.LP_HOLDER_SHARE_BPS) / M1_THRESHOLDS.BPS_DENOMINATOR;
      const expectedProtocol = total - expectedSalvor - expectedLpHolder;
      if (protocol > expectedProtocol) {
        throw new M1LifecycleError(
          "protocol-ceiling-exceeded",
          9,
          `protocol share ${protocol}/${total} exceeds normative D7 20% ceiling (${expectedProtocol})`,
        );
      }
      if (salvor !== expectedSalvor || lpHolder !== expectedLpHolder) {
        throw new M1LifecycleError(
          "share-split-mismatch",
          9,
          `40/40/20 D7 split mismatch for total ${total}: got ${salvor}/${lpHolder}/${protocol}, expected ${expectedSalvor}/${expectedLpHolder}/${expectedProtocol}`,
        );
      }
      if (evidence.lpBucketUnsweepableVerified !== true) {
        throw new M1LifecycleError(
          "lp-bucket-unverified",
          9,
          "LP-holder bucket must be verified unsweepable",
        );
      }
      if (evidence.salvorClaimedLpLeaf !== false) {
        throw new M1LifecycleError(
          "p2-salvor-renunciation-violated",
          9,
          "Salvor-controlled wallet must NOT claim its LP-holder leaf (stranded D-04 invariant)",
        );
      }
      if (evidence.salvorLeafStrandedRecorded !== true) {
        throw new M1LifecycleError(
          "stranded-leaf-unrecorded",
          9,
          "unclaimed Salvor leaf must be recorded as stranded, never redistributed",
        );
      }
      requireNonEmptyString(evidence.salvageReceiptPda, "salvageReceiptPda", 9);
      return evidence;
    }

    case 10: {
      const stage8 = completedStages[8];
      const artifactSha = requireSha256(evidence.artifactSha256, "artifactSha256", 10);
      if (artifactSha !== stage8.artifactSha256) {
        throw new M1LifecycleError(
          "immutable-artifact-drift",
          10,
          `Stage 10 artifactSha256 (${artifactSha}) !== Stage 8 immutable SHA-256 (${stage8.artifactSha256})`,
        );
      }
      const reDerived = requireSha256(evidence.reDerivedMerkleRoot, "reDerivedMerkleRoot", 10);
      const onChain = requireSha256(
        evidence.onChainPoolRegistryRoot,
        "onChainPoolRegistryRoot",
        10,
      );
      if (reDerived !== stage8.submittedRoot || onChain !== stage8.submittedRoot) {
        throw new M1LifecycleError(
          "root-verification-failed",
          10,
          "re-derived Merkle root and on-chain PoolRegistry root must both equal Stage 8 submittedRoot",
        );
      }
      const consoleSha = requireSha256(evidence.consoleArtifactSha256, "consoleArtifactSha256", 10);
      if (consoleSha !== stage8.artifactSha256) {
        throw new M1LifecycleError(
          "console-artifact-mismatch",
          10,
          "claims console must consume the identical Stage 8 Rust artifact",
        );
      }
      if (evidence.regenerated !== false) {
        throw new M1LifecycleError(
          "artifact-regeneration-prohibited",
          10,
          "Stage 10 is verification-only and must never regenerate the Stage 8 artifact",
        );
      }
      return evidence;
    }

    case 11: {
      const stage8 = completedStages[8];
      const claimant = requireNonEmptyString(evidence.claimantPubkey, "claimantPubkey", 11);
      if (stage8.salvorWatchlist.includes(claimant)) {
        throw new M1LifecycleError(
          "salvor-claim-prohibited",
          11,
          `Stage 11 claimant ${claimant} is on the Salvor P2 no-claim watchlist`,
        );
      }
      const claimLamports = requireUnsignedBigInt(evidence.claimLamports, "claimLamports", 11);
      const expectedFloor = requireUnsignedBigInt(
        evidence.expectedFloorLamports,
        "expectedFloorLamports",
        11,
      );
      if (claimLamports <= 0n || claimLamports !== expectedFloor) {
        throw new M1LifecycleError(
          "claim-math-mismatch",
          11,
          `claimLamports ${claimLamports} !== expectedFloorLamports ${expectedFloor}`,
        );
      }
      if (evidence.merkleProofVerified !== true) {
        throw new M1LifecycleError("proof-unverified", 11, "Merkle proof must be verified");
      }
      if (evidence.claimsAvailableUnderPauseVerified !== true) {
        throw new M1LifecycleError(
          "pause-claim-semantics-unverified",
          11,
          "claim availability under approved pause semantics must be confirmed",
        );
      }
      requireNonEmptyString(evidence.claimSignature, "claimSignature", 11);
      return evidence;
    }

    case 12: {
      const stage11 = completedStages[11];
      const claimant = requireNonEmptyString(evidence.claimantPubkey, "claimantPubkey", 12);
      if (claimant !== stage11.claimantPubkey) {
        throw new M1LifecycleError(
          "duplicate-claimant-mismatch",
          12,
          "Stage 12 duplicate claim test must target the same claimant as Stage 11",
        );
      }
      if (evidence.duplicateRejected !== true) {
        throw new M1LifecycleError(
          "duplicate-claim-succeeded",
          12,
          "duplicate claim must be rejected",
        );
      }
      if (
        requireUnsignedBigInt(evidence.additionalPayoutLamports, "additionalPayoutLamports", 12) !==
        0n
      ) {
        throw new M1LifecycleError("duplicate-payout", 12, "duplicate claim must pay 0 lamports");
      }
      const before = requireSha256(evidence.beforeStateHash, "beforeStateHash", 12);
      const after = requireSha256(evidence.afterStateHash, "afterStateHash", 12);
      if (before !== after) {
        throw new M1LifecycleError(
          "state-corrupted",
          12,
          "duplicate claim mutated before/after state",
        );
      }
      const expErr = requireNonEmptyString(evidence.expectedError, "expectedError", 12);
      const actErr = requireNonEmptyString(evidence.actualError, "actualError", 12);
      if (expErr !== actErr) {
        throw new M1LifecycleError(
          "error-mismatch",
          12,
          `Stage 12 actualError "${actErr}" !== expectedError "${expErr}"`,
        );
      }
      return evidence;
    }

    case 13: {
      requireUnsignedBigInt(evidence.dustMemecoinLamports, "dustMemecoinLamports", 13);
      const lpBefore = requireUnsignedBigInt(
        evidence.lpBucketBeforeLamports,
        "lpBucketBeforeLamports",
        13,
      );
      const lpAfter = requireUnsignedBigInt(
        evidence.lpBucketAfterLamports,
        "lpBucketAfterLamports",
        13,
      );
      if (lpBefore !== lpAfter) {
        throw new M1LifecycleError(
          "lp-bucket-touched",
          13,
          `dust accounting touched LP-holder bucket (${lpBefore} -> ${lpAfter})`,
        );
      }
      if (evidence.sweepExecuted === true) {
        requireNonEmptyString(evidence.sweepSignature, "sweepSignature", 13);
        requireNonEmptyString(evidence.protocolTreasuryAta, "protocolTreasuryAta", 13);
        if (evidence.vaultAtaClosed !== true || evidence.receiptRecordedSweep !== true) {
          throw new M1LifecycleError(
            "incomplete-dust-sweep",
            13,
            "executed sweep_dust must close vault ATA and record sweep on receipt",
          );
        }
      }
      return evidence;
    }

    case 14: {
      const verified = verifyNegativeMatrixReport(evidence.negativeMatrixReport);
      return {
        ...evidence,
        negativeMatrixReport: verified,
      };
    }

    case 15: {
      if (
        evidence.environment !== LOCAL_MAINNET_FORK_CLUSTER ||
        evidence.liveMainnetMutation !== false
      ) {
        throw new M1LifecycleError(
          "invalid-environment",
          15,
          "Stage 15 bundle must be labelled local-mainnet-fork with liveMainnetMutation=false",
        );
      }
      if (evidence.ownerAcceptanceRequired !== true) {
        throw new M1LifecycleError(
          "owner-acceptance-bypass",
          15,
          "M1 completion requires explicit owner acceptance record (§8)",
        );
      }
      requireNonEmptyString(evidence.sourceCommitSha, "sourceCommitSha", 15);
      requireNonEmptyString(evidence.toolchainSummary, "toolchainSummary", 15);
      requireSha256(evidence.bundleManifestSha256, "bundleManifestSha256", 15);
      return evidence;
    }

    default:
      throw new M1LifecycleError("unknown-stage", stageNum, `unhandled stage ${stageNum}`);
  }
}

/**
 * Stateful, resumable 15-stage M1 lifecycle runner.
 */
export class M1LifecycleOrchestrator {
  constructor({ genesisHash, forkSlot, runId, startedAtIso = new Date().toISOString() }) {
    this.genesisHash = assertLocalForkGenesisHash(genesisHash);
    if (!Number.isSafeInteger(forkSlot) || forkSlot <= 0) {
      throw new M1LifecycleError(
        "invalid-fork-slot",
        0,
        `forkSlot must be positive int: ${forkSlot}`,
      );
    }
    this.forkSlot = forkSlot;
    this.runId = requireNonEmptyString(runId, "runId", 0);
    this.startedAtIso = startedAtIso;
    this.completedStages = {};
    this.stageTimestamps = {};
  }

  recordStage(stageNum, evidence, now = new Date()) {
    const hasDownstream = Object.keys(this.completedStages).some((k) => Number(k) > stageNum);
    if (this.completedStages[stageNum] && hasDownstream) {
      throw new M1LifecycleError(
        "stage-immutable",
        stageNum,
        `cannot overwrite stage ${stageNum} after downstream stages have been recorded`,
      );
    }
    const validated = validateStageEvidence(stageNum, evidence, this.completedStages);
    this.completedStages[stageNum] = validated;
    this.stageTimestamps[stageNum] = now.toISOString();
    return validated;
  }

  completedCount() {
    return Object.keys(this.completedStages).length;
  }

  nextPendingStage() {
    for (const s of M1_STAGES) {
      if (!this.completedStages[s.stage]) return s;
    }
    return null;
  }

  toStateSnapshot(now = new Date()) {
    return stampLocalForkEvidence(
      {
        schemaVersion: M1_ORCHESTRATOR_SCHEMA_VERSION,
        runId: this.runId,
        startedAtIso: this.startedAtIso,
        completedCount: this.completedCount(),
        totalStages: M1_STAGES.length,
        allStagesPassed: this.completedCount() === M1_STAGES.length,
        nextPendingStage: this.nextPendingStage()?.stage ?? null,
        stageTimestamps: { ...this.stageTimestamps },
        completedStages: { ...this.completedStages },
      },
      { genesisHash: this.genesisHash, forkSlot: this.forkSlot, now },
    );
  }

  save(stateFilePath, now = new Date()) {
    const abs = resolve(stateFilePath);
    mkdirSync(dirname(abs), { recursive: true });
    const snapshot = this.toStateSnapshot(now);
    writeFileSync(abs, JSON.stringify(snapshot, null, 2) + "\n", "utf8");
    return snapshot;
  }

  static load(stateFilePath) {
    const raw = JSON.parse(readFileSync(stateFilePath, "utf8"));
    if (raw.schemaVersion !== M1_ORCHESTRATOR_SCHEMA_VERSION) {
      throw new M1LifecycleError(
        "invalid-state-schema",
        0,
        `unexpected state schemaVersion: ${String(raw.schemaVersion)}`,
      );
    }
    const orch = new M1LifecycleOrchestrator({
      genesisHash: raw.forkProvenance?.genesisHash,
      forkSlot: raw.forkProvenance?.forkSlot,
      runId: raw.runId,
      startedAtIso: raw.startedAtIso,
    });
    for (const s of M1_STAGES) {
      const ev = raw.completedStages?.[String(s.stage)] ?? raw.completedStages?.[s.stage];
      if (ev) {
        orch.recordStage(
          s.stage,
          ev,
          new Date(raw.stageTimestamps?.[String(s.stage)] ?? Date.now()),
        );
      }
    }
    return orch;
  }
}

function main() {
  const args = process.argv.slice(2);
  if (args.length === 0 || args.includes("--help") || args.includes("-h")) {
    console.log(
      [
        "Usage: node scripts/m1_fork/m1_lifecycle_orchestrator.mjs <command> [options]",
        "Commands:",
        "  init --state <path> --run-id <id> --genesis-hash <b58> --fork-slot <int>",
        "  record --state <path> --stage <1..15> --evidence <json-path>",
        "  status --state <path>",
      ].join("\n"),
    );
    return;
  }
  const cmd = args[0];
  const flags = {};
  for (let i = 1; i < args.length; i += 2) {
    const k = args[i];
    const v = args[i + 1];
    if (!k.startsWith("--") || v === undefined || v.startsWith("--")) {
      throw new M1LifecycleError("invalid-cli", 0, `flag ${k} requires a value`);
    }
    flags[k.slice(2)] = v;
  }

  if (cmd === "init") {
    const orch = new M1LifecycleOrchestrator({
      genesisHash: flags["genesis-hash"],
      forkSlot: Number(flags["fork-slot"]),
      runId: flags["run-id"],
    });
    const snap = orch.save(flags.state);
    console.log(JSON.stringify(snap, null, 2));
    return;
  }
  if (cmd === "record") {
    const orch = M1LifecycleOrchestrator.load(flags.state);
    const stageNum = Number(flags.stage);
    const evidence = JSON.parse(readFileSync(flags.evidence, "utf8"));
    orch.recordStage(stageNum, evidence);
    const snap = orch.save(flags.state);
    console.log(JSON.stringify(snap, null, 2));
    return;
  }
  if (cmd === "status") {
    const orch = M1LifecycleOrchestrator.load(flags.state);
    console.log(JSON.stringify(orch.toStateSnapshot(), null, 2));
    return;
  }
  throw new M1LifecycleError("invalid-cli", 0, `unknown command: ${cmd}`);
}

const thisFile = fileURLToPath(import.meta.url);
if (process.argv[1] && resolve(process.argv[1]) === resolve(thisFile)) {
  try {
    main();
  } catch (err) {
    console.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
}
