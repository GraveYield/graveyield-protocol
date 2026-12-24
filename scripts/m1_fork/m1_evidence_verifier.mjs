#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// GY-M1-SPEC-001 §4 Stage 15 & GY-D5-AGENT-REVIEW-001 — Independent M1
// Evidence Bundle Verifier (read-only).
//
// Independently verifies a retained Stage 15 M1 local Mainnet-fork evidence
// bundle without mutating any state:
//   1. Root-safe containment + SHA-256 verification of every manifest entry
//   2. Secret/credential hygiene scan (rejects leaked private keys, PATs,
//      64-byte keypair arrays, or query-string API keys)
//   3. Full replay of all 15 stages through M1LifecycleOrchestrator (verifying
//      every per-stage gate, Stage 6 -> Stage 7 ordering, Stage 8 -> Stage 10
//      immutable artifact SHA-256 lock, Stage 9 40/40/20 conservation & P2
//      stranded Salvor leaf invariant, and Stage 14 11/11 negative matrix)
//   4. Continuity JSONL log verification (monotonic timestamps, zero clock
//      acceleration flags)
//   5. Deterministic verification report & bundle root SHA-256.

import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import {
  LOCAL_MAINNET_FORK_CLUSTER,
  assertLocalForkGenesisHash,
  stampLocalForkEvidence,
} from "./cluster_guard.mjs";
import { M1LifecycleOrchestrator, M1_STAGES } from "./m1_lifecycle_orchestrator.mjs";

export const M1_BUNDLE_MANIFEST_SCHEMA_VERSION = "gy-m1-evidence-bundle-manifest-v1";
export const M1_BUNDLE_VERIFIER_SCHEMA_VERSION = "gy-m1-evidence-verification-v1";

const SHA256_RE = /^[0-9a-f]{64}$/;

/** Patterns that must NEVER appear inside retained M1 evidence bundles (§1.3). */
const SECRET_PATTERNS = [
  { name: "pem-private-key", re: /-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----/ },
  { name: "github-pat", re: /\b(?:github_pat_|ghp_|gho_|ghu_|ghs_)[A-Za-z0-9_]{20,}\b/ },
  { name: "rpc-api-key-query", re: /[?&](?:api[-_]?key|token|secret)=[^&\s"']+/i },
  {
    name: "solana-64byte-keypair-array",
    re: /\[\s*(?:\d{1,3}\s*,\s*){63}\d{1,3}\s*\]/,
  },
];

export class EvidenceBundleError extends Error {
  constructor(code, message, details = undefined) {
    super(`m1-evidence-verifier(${code}): ${message}`);
    this.name = "EvidenceBundleError";
    this.code = code;
    if (details !== undefined) {
      this.details = details;
    }
  }
}

function sha256Hex(buf) {
  return createHash("sha256").update(buf).digest("hex");
}

function resolveContainedFile(baseDir, relPath, label) {
  if (typeof relPath !== "string" || relPath.trim().length === 0) {
    throw new EvidenceBundleError("invalid-path", `${label} must be a non-empty relative path`);
  }
  if (isAbsolute(relPath)) {
    throw new EvidenceBundleError(
      "path-traversal",
      `${label} must be relative to bundle directory: ${relPath}`,
    );
  }
  const base = resolve(baseDir);
  const full = resolve(base, relPath);
  const prefix = base.endsWith(sep) ? base : base + sep;
  if (full === base || !full.startsWith(prefix)) {
    throw new EvidenceBundleError(
      "path-traversal",
      `${label} escapes bundle directory: ${relPath}`,
    );
  }
  return full;
}

/**
 * Scan raw text content for prohibited private keys, PATs, or query-string credentials.
 */
export function scanForLeakedSecrets(text, label) {
  for (const pat of SECRET_PATTERNS) {
    if (pat.re.test(text)) {
      throw new EvidenceBundleError(
        "secret-leak-detected",
        `prohibited secret pattern (${pat.name}) detected in ${label}`,
        { pattern: pat.name, label },
      );
    }
  }
}

/**
 * Verify a validator continuity JSONL log (monotonic ISO timestamps, valid JSON,
 * zero clock-acceleration markers).
 */
export function verifyContinuityLog(rawText, label = "continuity.jsonl") {
  scanForLeakedSecrets(rawText, label);
  const lines = rawText
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0);
  if (lines.length === 0) {
    throw new EvidenceBundleError("empty-continuity-log", `${label} must contain at least 1 entry`);
  }
  let prevMs = -Infinity;
  const events = [];
  for (let i = 0; i < lines.length; i++) {
    let entry;
    try {
      entry = JSON.parse(lines[i]);
    } catch {
      throw new EvidenceBundleError(
        "invalid-continuity-jsonl",
        `${label} line ${i + 1} is not valid JSON`,
      );
    }
    if (!entry || typeof entry !== "object") {
      throw new EvidenceBundleError(
        "invalid-continuity-jsonl",
        `${label} line ${i + 1} must be a JSON object`,
      );
    }
    if (entry.clockAccelerated === true) {
      throw new EvidenceBundleError(
        "clock-acceleration-logged",
        `${label} line ${i + 1} records clockAccelerated=true`,
      );
    }
    const tsRaw = entry.timestampIso ?? entry.tsIso ?? entry.recordedAtIso;
    if (typeof tsRaw !== "string" || Number.isNaN(Date.parse(tsRaw))) {
      throw new EvidenceBundleError(
        "invalid-continuity-timestamp",
        `${label} line ${i + 1} missing valid ISO timestamp`,
      );
    }
    const ms = Date.parse(tsRaw);
    if (ms < prevMs) {
      throw new EvidenceBundleError(
        "non-monotonic-continuity-log",
        `${label} line ${i + 1} timestamp regressed (${tsRaw})`,
      );
    }
    prevMs = ms;
    events.push(entry);
  }
  return {
    entryCount: events.length,
    firstTimestampIso: events[0].timestampIso ?? events[0].tsIso ?? events[0].recordedAtIso,
  };
}

/**
 * Independently verify a complete Stage 15 M1 evidence bundle directory.
 */
export function verifyM1EvidenceBundle(bundleDir, { now = new Date() } = {}) {
  const absBundleDir = resolve(bundleDir);
  const manifestPath = resolveContainedFile(absBundleDir, "bundle_manifest.json", "manifest");
  if (!existsSync(manifestPath)) {
    throw new EvidenceBundleError("missing-manifest", "bundle_manifest.json not found");
  }
  const manifestBytes = readFileSync(manifestPath);
  const manifestText = manifestBytes.toString("utf8");
  scanForLeakedSecrets(manifestText, "bundle_manifest.json");
  const manifestSha256 = sha256Hex(manifestBytes);

  let manifest;
  try {
    manifest = JSON.parse(manifestText);
  } catch {
    throw new EvidenceBundleError("invalid-manifest", "bundle_manifest.json is not valid JSON");
  }

  if (manifest.schemaVersion !== M1_BUNDLE_MANIFEST_SCHEMA_VERSION) {
    throw new EvidenceBundleError(
      "invalid-manifest-schema",
      `expected schemaVersion ${M1_BUNDLE_MANIFEST_SCHEMA_VERSION}, got ${String(manifest.schemaVersion)}`,
    );
  }
  if (
    manifest.environment !== LOCAL_MAINNET_FORK_CLUSTER ||
    manifest.liveMainnetMutation !== false
  ) {
    throw new EvidenceBundleError(
      "invalid-environment",
      "bundle_manifest.json must be stamped local-mainnet-fork with liveMainnetMutation=false",
    );
  }
  const genesisHash = assertLocalForkGenesisHash(manifest.forkProvenance?.genesisHash);
  const forkSlot = manifest.forkProvenance?.forkSlot;
  if (!Number.isSafeInteger(forkSlot) || forkSlot <= 0) {
    throw new EvidenceBundleError(
      "invalid-fork-slot",
      "bundle manifest forkSlot must be positive int",
    );
  }
  if (!Array.isArray(manifest.files) || manifest.files.length === 0) {
    throw new EvidenceBundleError("empty-manifest-files", "bundle_manifest.json files[] is empty");
  }

  // 1. Verify every declared file exists inside bundleDir, matches SHA-256, and has zero secrets.
  const verifiedFiles = new Map();
  for (let i = 0; i < manifest.files.length; i++) {
    const entry = manifest.files[i];
    if (!entry || typeof entry !== "object") {
      throw new EvidenceBundleError("invalid-file-entry", `manifest.files[${i}] must be an object`);
    }
    if (verifiedFiles.has(entry.path)) {
      throw new EvidenceBundleError(
        "duplicate-manifest-file",
        `duplicate file path in bundle_manifest.json: ${entry.path}`,
      );
    }
    const full = resolveContainedFile(absBundleDir, entry.path, `manifest.files[${i}].path`);
    if (!existsSync(full)) {
      throw new EvidenceBundleError("missing-bundle-file", `missing file: ${entry.path}`);
    }
    if (typeof entry.sha256 !== "string" || !SHA256_RE.test(entry.sha256)) {
      throw new EvidenceBundleError(
        "invalid-file-sha256",
        `manifest.files[${i}].sha256 must be 64-char lowercase hex`,
      );
    }
    const rawBytes = readFileSync(full);
    const actualSha = sha256Hex(rawBytes);
    if (actualSha !== entry.sha256) {
      throw new EvidenceBundleError(
        "sha256-mismatch",
        `SHA-256 mismatch for ${entry.path}: expected ${entry.sha256}, got ${actualSha}`,
        { path: entry.path, expected: entry.sha256, actual: actualSha },
      );
    }
    if (
      entry.path.endsWith(".json") ||
      entry.path.endsWith(".jsonl") ||
      entry.path.endsWith(".md") ||
      entry.path.endsWith(".txt")
    ) {
      scanForLeakedSecrets(rawBytes.toString("utf8"), entry.path);
    }
    verifiedFiles.set(entry.path, { full, sha256: actualSha, bytes: rawBytes });
  }

  // 2. Verify continuity log.
  const continuityPath = manifest.continuityLogPath ?? "continuity.jsonl";
  const continuityFile = verifiedFiles.get(continuityPath);
  if (!continuityFile) {
    throw new EvidenceBundleError(
      "missing-continuity-log",
      `continuity log ${continuityPath} must be listed and hashed in bundle_manifest.json`,
    );
  }
  const continuitySummary = verifyContinuityLog(
    continuityFile.bytes.toString("utf8"),
    continuityPath,
  );

  // 3. Replay all 15 stages through M1LifecycleOrchestrator.
  const orch = new M1LifecycleOrchestrator({
    genesisHash,
    forkSlot,
    runId: manifest.runId,
    startedAtIso: manifest.startedAtIso ?? now.toISOString(),
  });

  const stageFiles = manifest.stageFiles;
  if (!stageFiles || typeof stageFiles !== "object") {
    throw new EvidenceBundleError(
      "missing-stage-files",
      "bundle_manifest.json missing stageFiles map",
    );
  }

  const seenStagePaths = new Set();
  for (const s of M1_STAGES) {
    const rel = stageFiles[String(s.stage)];
    if (typeof rel !== "string") {
      throw new EvidenceBundleError(
        "missing-stage-file",
        `bundle_manifest.json missing stageFiles["${s.stage}"]`,
      );
    }
    if (seenStagePaths.has(rel)) {
      throw new EvidenceBundleError(
        "duplicate-stage-file",
        `stageFiles reuses path ${rel} across multiple stages`,
      );
    }
    seenStagePaths.add(rel);
    const f = verifiedFiles.get(rel);
    if (!f) {
      throw new EvidenceBundleError(
        "unhashed-stage-file",
        `stage ${s.stage} file ${rel} is not listed in bundle_manifest.json files[]`,
      );
    }
    let ev;
    try {
      ev = JSON.parse(f.bytes.toString("utf8"));
    } catch {
      throw new EvidenceBundleError(
        "invalid-stage-json",
        `stage ${s.stage} file ${rel} is not valid JSON`,
      );
    }
    orch.recordStage(s.stage, ev, now);
  }

  // 3b. Verify cross-file artifact SHA-256 bindings when referenced artifacts are manifested.
  const crossChecks = [
    {
      stageNum: 1,
      relPath: "stages/fixture_manifest.json",
      expectedSha: orch.completedStages[1]?.fixtureManifestSha256,
      label: "stage_01.fixtureManifestSha256",
    },
    {
      stageNum: 6,
      relPath: "stages/locker_screening_v2.json",
      expectedSha: orch.completedStages[6]?.screeningArtifactSha256,
      label: "stage_06.screeningArtifactSha256",
    },
    {
      stageNum: 8,
      relPath: orch.completedStages[8]?.artifactPath ?? "stage_08_snapshot.json",
      expectedSha: orch.completedStages[8]?.artifactSha256,
      label: "stage_08.artifactSha256",
    },
  ];
  for (const check of crossChecks) {
    const fileMeta = verifiedFiles.get(check.relPath);
    if (fileMeta && check.expectedSha && fileMeta.sha256 !== check.expectedSha) {
      throw new EvidenceBundleError(
        "artifact-hash-mismatch",
        `${check.label} (${check.expectedSha}) !== ${check.relPath} SHA-256 (${fileMeta.sha256})`,
        { path: check.relPath, expected: check.expectedSha, actual: fileMeta.sha256 },
      );
    }
  }

  // 3c. Recursively scan every text file inside bundleDir (including unmanifested companion
  //     records such as 06-review/*, 07-owner-acceptance/*, or m1_run_state.json) for secrets.
  const scanDirRecursive = (dir) => {
    for (const name of readdirSync(dir)) {
      const full = resolve(dir, name);
      const st = statSync(full);
      if (st.isDirectory()) {
        scanDirRecursive(full);
      } else if (
        name.endsWith(".json") ||
        name.endsWith(".jsonl") ||
        name.endsWith(".md") ||
        name.endsWith(".txt")
      ) {
        const rel = relative(absBundleDir, full).replace(/\\/g, "/");
        if (!verifiedFiles.has(rel) && rel !== "bundle_manifest.json") {
          scanForLeakedSecrets(readFileSync(full, "utf8"), rel);
        }
      }
    }
  };
  scanDirRecursive(absBundleDir);

  // 4. Verify Stage 15's recorded bundleManifestSha256 matches the canonical
  //    sorted path:sha256 digest of all retained bundle files prior to Stage 15
  //    (avoids circular self-hashing of stage_15.json while still pinning
  //    stage_15.json itself via bundle_manifest.json).
  const stage15 = orch.completedStages[15];
  const stage15Rel = stageFiles["15"];
  const canonicalFileDigest = sha256Hex(
    [...verifiedFiles.entries()]
      .filter(([relPath]) => relPath !== stage15Rel)
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([relPath, meta]) => `${relPath}:${meta.sha256}`)
      .join("\n"),
  );
  if (stage15.bundleManifestSha256 !== canonicalFileDigest) {
    throw new EvidenceBundleError(
      "bundle-digest-mismatch",
      `Stage 15 bundleManifestSha256 (${stage15.bundleManifestSha256}) !== computed bundle files digest (${canonicalFileDigest})`,
    );
  }

  return stampLocalForkEvidence(
    {
      schemaVersion: M1_BUNDLE_VERIFIER_SCHEMA_VERSION,
      verdict: "PASS",
      runId: manifest.runId,
      manifestSha256,
      canonicalFilesDigestSha256: canonicalFileDigest,
      verifiedFileCount: verifiedFiles.size,
      verifiedStages: orch.completedCount(),
      continuitySummary,
      ownerAcceptanceRequired: true,
      note: "M1 evidence bundle verified for local-mainnet-fork only; does not establish Mainnet production readiness.",
    },
    { genesisHash, forkSlot, now },
  );
}

function main() {
  const args = process.argv.slice(2);
  if (args.length === 0 || args.includes("--help") || args.includes("-h")) {
    console.log("Usage: node scripts/m1_fork/m1_evidence_verifier.mjs --bundle-dir <path>");
    return;
  }
  const idx = args.indexOf("--bundle-dir");
  if (idx === -1 || !args[idx + 1] || args[idx + 1].startsWith("--")) {
    throw new EvidenceBundleError("invalid-cli", "--bundle-dir <path> is required");
  }
  const report = verifyM1EvidenceBundle(args[idx + 1]);
  console.log(JSON.stringify(report, null, 2));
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
