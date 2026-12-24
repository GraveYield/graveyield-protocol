// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §4 Stage 14 — 11-Scenario Failure & Pause Negative Matrix.
//
// Enforces the exact 11 required M1 negative scenarios on the local Mainnet
// fork with fail-closed expected-vs-actual error matching, before/after state
// zero-movement verification, and zero real user funds.

import {
  LOCAL_MAINNET_FORK_CLUSTER,
  assertLocalForkGenesisHash,
  stampLocalForkEvidence,
} from "./cluster_guard.mjs";

export const STAGE14_SCHEMA_VERSION = "gy-m1-stage14-negative-matrix-v1";
const SHA256_RE = /^[0-9a-f]{64}$/;
const UNSIGNED_INT_RE = /^[0-9]+$/;

export class NegativeMatrixError extends Error {
  constructor(code, message, details = undefined) {
    super(`m1-negative-matrix(${code}): ${message}`);
    this.name = "NegativeMatrixError";
    this.code = code;
    if (details !== undefined) {
      this.details = details;
    }
  }
}

/**
 * Frozen 11-scenario Stage 14 negative matrix (GY-M1-SPEC-001 §4 Stage 14).
 */
export const STAGE14_SCENARIOS = Object.freeze([
  Object.freeze({
    id: "S14-01",
    slug: "paused-salvage-rejection",
    title: "Paused salvage rejection",
    expectedErrorFamily: "ProtocolPaused",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-02",
    slug: "invalid-missing-expired-certification",
    title: "Invalid, missing, or expired certification",
    expectedErrorFamily: "InvalidCertification",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-03",
    slug: "stale-or-invalid-oracle-evidence",
    title: "Stale or invalid oracle evidence",
    expectedErrorFamily: "InvalidOracleEvidence",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-04",
    slug: "wrong-pool-mint-orientation",
    title: "Wrong pool or mint orientation (D-01 / 7019)",
    expectedErrorFamily: "WrongMintOrientation",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-05",
    slug: "insufficient-lp-or-supply-drift",
    title: "Insufficient LP or supply drift (7018)",
    expectedErrorFamily: "LpSupplyDriftOrInsufficient",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-06",
    slug: "invalid-jupiter-route-or-dependencies",
    title: "Invalid Jupiter route or account dependencies",
    expectedErrorFamily: "InvalidJupiterRoute",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-07",
    slug: "settlement-cpi-failure-atomic-rollback",
    title: "Settlement CPI failure and atomic rollback",
    expectedErrorFamily: "SettlementCpiRollback",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-08",
    slug: "locker-screening-disqualification",
    title: "Locker-screening disqualification (GY-OPS-RB-05)",
    expectedErrorFamily: "LockerScreeningDisqualified",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-09",
    slug: "snapshot-root-mismatch",
    title: "Snapshot or Merkle root mismatch",
    expectedErrorFamily: "SnapshotRootMismatch",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-10",
    slug: "duplicate-claim",
    title: "Duplicate LP-holder claim rejection",
    expectedErrorFamily: "DuplicateClaim",
    requiresZeroMovement: true,
  }),
  Object.freeze({
    id: "S14-11",
    slug: "terminal-retry-restart-discipline",
    title: "Terminal retry and restart discipline",
    expectedErrorFamily: "TerminalRetryBlocked",
    requiresZeroMovement: true,
  }),
]);

const SCENARIO_BY_ID = new Map(STAGE14_SCENARIOS.map((s) => [s.id, s]));

/**
 * Evaluate and fail-close validate a single Stage 14 negative scenario record.
 */
export function evaluateNegativeScenarioRecord(record) {
  if (!record || typeof record !== "object") {
    throw new NegativeMatrixError("invalid-record", "scenario record must be an object");
  }
  const spec = SCENARIO_BY_ID.get(record.id);
  if (!spec) {
    throw new NegativeMatrixError(
      "unknown-scenario",
      `unknown Stage 14 scenario id: ${String(record.id)}`,
    );
  }
  if (record.slug !== undefined && record.slug !== spec.slug) {
    throw new NegativeMatrixError(
      "slug-mismatch",
      `${spec.id} slug "${record.slug}" does not match canonical "${spec.slug}"`,
    );
  }
  if (record.realUserFundsUsed !== false) {
    throw new NegativeMatrixError(
      "real-funds-prohibited",
      `${spec.id} must explicitly set realUserFundsUsed: false`,
    );
  }
  if (typeof record.expectedError !== "string" || record.expectedError.trim().length === 0) {
    throw new NegativeMatrixError("missing-expected-error", `${spec.id} missing expectedError`);
  }
  if (typeof record.actualError !== "string" || record.actualError.trim().length === 0) {
    throw new NegativeMatrixError(
      "unexpected-success",
      `${spec.id} missing actualError (negative scenario must fail closed)`,
    );
  }
  if (record.actualError.trim() !== record.expectedError.trim()) {
    throw new NegativeMatrixError(
      "error-mismatch",
      `${spec.id} actualError "${record.actualError}" !== expectedError "${record.expectedError}"`,
      { id: spec.id, expectedError: record.expectedError, actualError: record.actualError },
    );
  }
  if (record.outcome !== "REJECTED") {
    throw new NegativeMatrixError(
      "invalid-outcome",
      `${spec.id} outcome must be "REJECTED", got ${JSON.stringify(record.outcome)}`,
    );
  }
  if (typeof record.beforeStateHash !== "string" || !SHA256_RE.test(record.beforeStateHash)) {
    throw new NegativeMatrixError(
      "invalid-state-hash",
      `${spec.id} beforeStateHash must be 64-char lowercase hex SHA-256`,
    );
  }
  if (typeof record.afterStateHash !== "string" || !SHA256_RE.test(record.afterStateHash)) {
    throw new NegativeMatrixError(
      "invalid-state-hash",
      `${spec.id} afterStateHash must be 64-char lowercase hex SHA-256`,
    );
  }
  if (spec.requiresZeroMovement && record.beforeStateHash !== record.afterStateHash) {
    throw new NegativeMatrixError(
      "zero-movement-violated",
      `${spec.id} beforeStateHash !== afterStateHash (state mutated on rejected path)`,
      {
        id: spec.id,
        beforeStateHash: record.beforeStateHash,
        afterStateHash: record.afterStateHash,
      },
    );
  }
  if (record.feePaidLamports !== undefined) {
    const feeStr = String(record.feePaidLamports);
    if (!UNSIGNED_INT_RE.test(feeStr)) {
      throw new NegativeMatrixError(
        "invalid-fee",
        `${spec.id} feePaidLamports must be a non-negative integer`,
      );
    }
  }
  if (
    record.txSignature !== undefined &&
    record.txSignature !== null &&
    (typeof record.txSignature !== "string" || record.txSignature.trim().length < 32)
  ) {
    throw new NegativeMatrixError(
      "invalid-signature",
      `${spec.id} txSignature must be null or a valid base58 signature string`,
    );
  }

  if (
    record.observedCustomCode !== undefined &&
    record.observedCustomCode !== null &&
    (!Number.isSafeInteger(record.observedCustomCode) || record.observedCustomCode < 0)
  ) {
    throw new NegativeMatrixError(
      "invalid-custom-code",
      `${spec.id} observedCustomCode must be null or a non-negative safe integer`,
    );
  }
  if (
    record.observedErrorMessage !== undefined &&
    record.observedErrorMessage !== null &&
    (typeof record.observedErrorMessage !== "string" ||
      record.observedErrorMessage.trim().length === 0)
  ) {
    throw new NegativeMatrixError(
      "invalid-observed-error-message",
      `${spec.id} observedErrorMessage must be null or a non-empty string`,
    );
  }

  return {
    id: spec.id,
    slug: spec.slug,
    title: spec.title,
    expectedErrorFamily: spec.expectedErrorFamily,
    outcome: "REJECTED",
    expectedError: record.expectedError.trim(),
    actualError: record.actualError.trim(),
    ...(record.observedCustomCode !== undefined
      ? { observedCustomCode: record.observedCustomCode }
      : {}),
    ...(record.observedErrorMessage !== undefined
      ? {
          observedErrorMessage:
            record.observedErrorMessage === null ? null : record.observedErrorMessage.trim(),
        }
      : {}),
    txSignature: record.txSignature ?? null,
    feePaidLamports: record.feePaidLamports !== undefined ? String(record.feePaidLamports) : "0",
    beforeStateHash: record.beforeStateHash,
    afterStateHash: record.afterStateHash,
    zeroMovementVerified: true,
    realUserFundsUsed: false,
    recordedAtIso:
      typeof record.recordedAtIso === "string" && record.recordedAtIso.length > 0
        ? record.recordedAtIso
        : new Date().toISOString(),
  };
}

/**
 * Build and validate a complete 11/11 Stage 14 negative-matrix report stamped
 * with `local-mainnet-fork` provenance.
 */
export function buildNegativeMatrixReport({ results, genesisHash, forkSlot, now = new Date() }) {
  if (!Array.isArray(results)) {
    throw new NegativeMatrixError("invalid-results", "results must be an array");
  }
  const seen = new Set();
  const evaluated = [];
  for (const r of results) {
    const clean = evaluateNegativeScenarioRecord(r);
    if (seen.has(clean.id)) {
      throw new NegativeMatrixError("duplicate-scenario", `duplicate scenario id: ${clean.id}`);
    }
    seen.add(clean.id);
    evaluated.push(clean);
  }
  const missing = STAGE14_SCENARIOS.filter((s) => !seen.has(s.id)).map((s) => s.id);
  if (missing.length > 0) {
    throw new NegativeMatrixError(
      "incomplete-matrix",
      `Stage 14 negative matrix missing ${missing.length} scenario(s): ${missing.join(", ")}`,
      { missing },
    );
  }

  evaluated.sort((a, b) => a.id.localeCompare(b.id));

  return stampLocalForkEvidence(
    {
      schemaVersion: STAGE14_SCHEMA_VERSION,
      totalScenarios: STAGE14_SCENARIOS.length,
      passedScenarios: evaluated.length,
      allPassed: true,
      scenarios: evaluated,
    },
    { genesisHash, forkSlot, now },
  );
}

/**
 * Independently verify an existing Stage 14 negative-matrix report.
 */
export function verifyNegativeMatrixReport(report) {
  if (!report || typeof report !== "object") {
    throw new NegativeMatrixError("invalid-report", "Stage 14 report must be an object");
  }
  if (report.schemaVersion !== STAGE14_SCHEMA_VERSION) {
    throw new NegativeMatrixError(
      "invalid-schema",
      `expected schemaVersion ${STAGE14_SCHEMA_VERSION}, got ${String(report.schemaVersion)}`,
    );
  }
  if (report.environment !== LOCAL_MAINNET_FORK_CLUSTER || report.liveMainnetMutation !== false) {
    throw new NegativeMatrixError(
      "invalid-environment",
      "Stage 14 report must be stamped local-mainnet-fork with liveMainnetMutation=false",
    );
  }
  if (!report.forkProvenance || typeof report.forkProvenance !== "object") {
    throw new NegativeMatrixError("missing-provenance", "Stage 14 report missing forkProvenance");
  }
  assertLocalForkGenesisHash(report.forkProvenance.genesisHash);
  if (
    !Number.isSafeInteger(report.forkProvenance.forkSlot) ||
    report.forkProvenance.forkSlot <= 0
  ) {
    throw new NegativeMatrixError("invalid-fork-slot", "Stage 14 forkSlot must be positive int");
  }
  if (report.allPassed !== true || report.totalScenarios !== STAGE14_SCENARIOS.length) {
    throw new NegativeMatrixError(
      "incomplete-matrix",
      "Stage 14 report must pass all 11 canonical scenarios",
    );
  }
  // Re-validate every scenario entry from scratch.
  return buildNegativeMatrixReport({
    results: report.scenarios,
    genesisHash: report.forkProvenance.genesisHash,
    forkSlot: report.forkProvenance.forkSlot,
    now: new Date(report.forkProvenance.stampedAtIso ?? Date.now()),
  });
}
