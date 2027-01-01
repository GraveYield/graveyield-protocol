// SPDX-License-Identifier: Apache-2.0
//
// verify_testnet_provenance.mjs — fail-closed SIMD-0500 (sBPF v3) Testnet
// Scope A build & deployment provenance gate (P4.5.8 Track c / DR-018).
//
// Enforces:
//   1. Manifest integrity (schema graveyield.testnet.provenance/1, v3 arch pin,
//      e_machine 247 / e_flags 3, platform-tools v1.54 pin, DR-018 program IDs).
//   2. ELF architecture: every ELF MUST be SIMD-0500 sBPF v3 (e_machine 247,
//      e_flags 3). Any v0/v1/v2 ELF is refused even if digest and ID match.
//   3. Structural DR-018 Testnet identity: expected Testnet program ID must be
//      embedded in an allocated ELF section, and ZERO NS-1/NS-2/NS-3 Devnet ID
//      bytes may appear anywhere in the binary.
//   4. Optional platform-tools tarball SHA-256 verification (--platform-tools-tarball).
//   5. ELF SHA-256 digest parity against scripts/testnet/provenance.manifest.json
//      (strict by default; --allow-pending-upgrade <grave_scanner|grave_vault>
//      permits a single explicitly named program whose source has diverged
//      post-deploy awaiting P4.5.10 Testnet upgrade, while still enforcing v3
//      arch, structural DR-018 identity, and strict digest parity on all other
//      programs).
//
// Exit codes: 0 all checks pass; 1 any check failed; 2 usage/manifest error.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { NS3 } from "../devnet/ns3_identities.mjs";
import { NS3_LEGACY_IDS, verifyElfIdentity } from "../devnet/ns3_verify_elf.mjs";
export const TESTNET_GENESIS_HASH = "4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY";

export const TESTNET_PROVENANCE_SCHEMA = "graveyield.testnet.provenance/1";

/**
 * Mandatory SIMD-0500 on-chain target architecture for Solana Testnet & Mainnet:
 * sBPF v3 (e_machine 247 / e_flags 3). Hardcoded so a manifest edit cannot
 * weaken the arch gate.
 */
export const REQUIRED_TESTNET_SBPF = Object.freeze({ arch: "v3", e_machine: 247, e_flags: 3 });

/**
 * Forbidden program IDs in any Testnet ELF: all legacy NS-1/NS-2 IDs plus the
 * active NS-3 Devnet program IDs (strict cluster isolation per DR-018 / TN-D-4).
 */
export const TESTNET_FORBIDDEN_IDS = Object.freeze([
  ...NS3_LEGACY_IDS,
  ["NS-3 Devnet grave_scanner", NS3.scannerProgramId],
  ["NS-3 Devnet grave_vault", NS3.vaultProgramId],
]);

const HEX64 = /^[0-9a-f]{64}$/;
const VALID_PROGRAMS = new Set(["grave_scanner", "grave_vault"]);

export const DEFAULT_TESTNET_MANIFEST_PATH = path.join(
  path.dirname(fileURLToPath(import.meta.url)),
  "provenance.manifest.json",
);

export function loadTestnetProvenanceManifest(manifestPath = DEFAULT_TESTNET_MANIFEST_PATH) {
  let raw;
  try {
    raw = readFileSync(manifestPath, "utf8");
  } catch (err) {
    throw new Error(`testnet provenance manifest unreadable at ${manifestPath}: ${err.message}`);
  }
  let m;
  try {
    m = JSON.parse(raw);
  } catch (err) {
    throw new Error(
      `testnet provenance manifest is not valid JSON (${manifestPath}): ${err.message}`,
    );
  }
  if (typeof m !== "object" || m === null || Array.isArray(m)) {
    throw new Error("testnet provenance manifest must be a JSON object");
  }
  if (m.schema !== TESTNET_PROVENANCE_SCHEMA) {
    throw new Error(
      `testnet provenance manifest schema ${JSON.stringify(m.schema)} != expected "${TESTNET_PROVENANCE_SCHEMA}"`,
    );
  }
  if (m.genesisHash !== TESTNET_GENESIS_HASH) {
    throw new Error(
      `testnet provenance manifest genesisHash ${JSON.stringify(m.genesisHash)} != expected "${TESTNET_GENESIS_HASH}"`,
    );
  }
  const programs = m.programs ?? {};
  for (const name of VALID_PROGRAMS) {
    const p = programs[name];
    if (typeof p !== "object" || p === null) {
      throw new Error(`testnet provenance manifest missing programs.${name}`);
    }
    if (typeof p.programId !== "string" || p.programId.length === 0) {
      throw new Error(`programs.${name}.programId must be a non-empty base58 string`);
    }
    if (typeof p.sha256 !== "string" || !HEX64.test(p.sha256)) {
      throw new Error(
        `programs.${name}.sha256 must be a lowercase 64-hex digest (got ${JSON.stringify(p.sha256)})`,
      );
    }
    if (typeof p.artifact !== "string" || p.artifact.length === 0) {
      throw new Error(`programs.${name}.artifact must be a path string`);
    }
    if (path.isAbsolute(p.artifact) || p.artifact.split(path.sep).includes("..")) {
      throw new Error(
        `programs.${name}.artifact must stay inside the build tree (got ${p.artifact})`,
      );
    }
  }
  const t = m.toolchain ?? {};
  if (t.sbpf_arch !== REQUIRED_TESTNET_SBPF.arch) {
    throw new Error(
      `toolchain.sbpf_arch ${JSON.stringify(t.sbpf_arch)} != required "${REQUIRED_TESTNET_SBPF.arch}" — ` +
        "SIMD-0500 requires sBPF v3",
    );
  }
  if (
    typeof t.elf !== "object" ||
    t.elf === null ||
    t.elf.e_machine !== REQUIRED_TESTNET_SBPF.e_machine ||
    t.elf.e_flags !== REQUIRED_TESTNET_SBPF.e_flags
  ) {
    throw new Error(
      `toolchain.elf must pin e_machine ${REQUIRED_TESTNET_SBPF.e_machine} / e_flags ${REQUIRED_TESTNET_SBPF.e_flags} (sBPF v3)`,
    );
  }
  if (typeof t.solana_cli !== "string" || !/^\d+\.\d+\.\d+$/.test(t.solana_cli)) {
    throw new Error(
      `toolchain.solana_cli must be a semver string (got ${JSON.stringify(t.solana_cli)})`,
    );
  }
  if (typeof t.deploy_cli !== "string" || !/^\d+\.\d+\.\d+$/.test(t.deploy_cli)) {
    throw new Error(
      `toolchain.deploy_cli must be a semver string (got ${JSON.stringify(t.deploy_cli)})`,
    );
  }
  const pt = t.platform_tools ?? {};
  if (typeof pt !== "object" || pt === null) {
    throw new Error("testnet provenance manifest missing toolchain.platform_tools");
  }
  if (typeof pt.version !== "string" || pt.version.length === 0) {
    throw new Error("toolchain.platform_tools.version must be a string");
  }
  if (typeof pt.sha256 !== "string" || !HEX64.test(pt.sha256)) {
    throw new Error("toolchain.platform_tools.sha256 must be a lowercase 64-hex digest");
  }
  if (typeof pt.url !== "string" || !pt.url.startsWith("https://")) {
    throw new Error("toolchain.platform_tools.url must be an https URL");
  }
  return m;
}

export function sha256File(filePath) {
  return createHash("sha256").update(readFileSync(filePath)).digest("hex");
}

export function checkTestnetElfProvenance(
  buf,
  { label, manifestPath, digest, expectedId, pendingUpgradeAllowed = false },
) {
  const checks = [];
  const push = (id, ok, detail) => checks.push({ id, ok, detail });

  const actual = createHash("sha256").update(buf).digest("hex");
  const digestMatched = actual === digest;
  if (digestMatched) {
    push(`digest-${label}`, true, `sha256 ${actual} matches the ${manifestPath} pin`);
  } else if (pendingUpgradeAllowed) {
    push(
      `digest-${label}`,
      true,
      `pending-upgrade allowed for ${label}: built v3 sha256 ${actual} differs from live on-chain pin ${digest} (awaiting P4.5.10 upgrade)`,
    );
  } else {
    push(
      `digest-${label}`,
      false,
      `sha256 MISMATCH: got ${actual}, manifest pins ${digest} — testnet provenance closed`,
    );
  }

  const eMachine = buf.length >= 20 ? buf.readUInt16LE(18) : -1;
  const eFlags = buf.length >= 52 ? buf.readUInt32LE(48) : -1;
  const archOk =
    eMachine === REQUIRED_TESTNET_SBPF.e_machine && eFlags === REQUIRED_TESTNET_SBPF.e_flags;
  push(
    `arch-${label}`,
    archOk,
    archOk
      ? `SIMD-0500 sBPF v3 confirmed (e_machine ${eMachine}, e_flags ${eFlags})`
      : `architecture MISMATCH: e_machine ${eMachine} / e_flags ${eFlags} — expected SIMD-0500 sBPF v3 (${REQUIRED_TESTNET_SBPF.e_machine}/${REQUIRED_TESTNET_SBPF.e_flags})`,
  );

  const identity = verifyElfIdentity(buf, expectedId, TESTNET_FORBIDDEN_IDS);
  push(
    `identity-${label}`,
    identity.verdict === "structural",
    identity.verdict === "structural"
      ? `structural DR-018 Testnet identity OK (${identity.detail})`
      : `structural Testnet identity FAILED (${identity.verdict}: ${identity.detail})`,
  );

  return checks;
}

export function checkTestnetProvenance({
  manifestPath = DEFAULT_TESTNET_MANIFEST_PATH,
  scannerSo,
  vaultSo,
  scannerId,
  vaultId,
  platformToolsTarball,
  allowPendingUpgrade = [],
} = {}) {
  const pendingSet = new Set(allowPendingUpgrade);
  for (const name of pendingSet) {
    if (!VALID_PROGRAMS.has(name)) {
      throw new Error(
        `invalid --allow-pending-upgrade program ${JSON.stringify(name)} (expected grave_scanner or grave_vault)`,
      );
    }
  }
  const wantElfs = Boolean(scannerSo || vaultSo || scannerId || vaultId);
  if (wantElfs && (!scannerSo || !vaultSo || !scannerId || !vaultId)) {
    throw new Error(
      "checkTestnetProvenance requires scannerSo, vaultSo, scannerId AND vaultId together " +
        "(or none of them for a tarball-only check)",
    );
  }
  if (!wantElfs && !platformToolsTarball) {
    throw new Error("checkTestnetProvenance requires the ELF artifacts or a platformToolsTarball");
  }

  const manifest = loadTestnetProvenanceManifest(manifestPath);
  const relManifest = `scripts/testnet/${path.basename(manifestPath)}`;
  const checks = [];

  if (wantElfs) {
    const artifacts = [
      {
        program: "grave_scanner",
        label: "scanner",
        so: scannerSo,
        id: scannerId,
        pin: manifest.programs.grave_scanner,
      },
      {
        program: "grave_vault",
        label: "vault",
        so: vaultSo,
        id: vaultId,
        pin: manifest.programs.grave_vault,
      },
    ];
    for (const a of artifacts) {
      if (a.id !== a.pin.programId) {
        checks.push({
          id: `program-id-${a.label}`,
          ok: false,
          detail: `expected ${a.program} programId ${a.pin.programId} per ${relManifest}, caller passed ${a.id}`,
        });
        continue;
      }
      let buf;
      try {
        buf = readFileSync(a.so);
      } catch (err) {
        checks.push({
          id: `artifact-${a.label}`,
          ok: false,
          detail: `cannot read ${a.so} (${err.code ?? err.message}) — fail-closed: no artifact, no pass`,
        });
        continue;
      }
      checks.push(
        ...checkTestnetElfProvenance(buf, {
          label: a.label,
          manifestPath: relManifest,
          digest: a.pin.sha256,
          expectedId: a.id,
          pendingUpgradeAllowed: pendingSet.has(a.program),
        }),
      );
    }
  }

  if (platformToolsTarball) {
    const pin = manifest.toolchain.platform_tools;
    let actual;
    try {
      actual = sha256File(platformToolsTarball);
    } catch (err) {
      actual = `unreadable: ${err.message}`;
    }
    checks.push({
      id: "platform-tools",
      ok: actual === pin.sha256,
      detail:
        actual === pin.sha256
          ? `platform-tools v${pin.version} tarball sha256 matches the manifest pin`
          : `platform-tools tarball sha256 MISMATCH: got ${actual}, manifest pins ${pin.sha256} (v${pin.version})`,
    });
  }

  return { ok: checks.every((c) => c.ok), checks };
}

function parseArgs(argv) {
  const out = { allowPendingUpgrade: [] };
  for (let i = 2; i < argv.length; i++) {
    const arg = argv[i];
    if (!arg.startsWith("--")) {
      throw new Error(`unexpected positional argument: ${arg}`);
    }
    const next = argv[++i];
    if (!next || next.startsWith("--")) {
      throw new Error(`missing value for ${arg}`);
    }
    if (arg === "--allow-pending-upgrade") {
      const items = next.split(",").filter(Boolean);
      if (items.length === 0) {
        throw new Error("empty value for --allow-pending-upgrade");
      }
      out.allowPendingUpgrade.push(...items);
    } else {
      out[arg.slice(2)] = next;
    }
  }
  return out;
}

function main() {
  let args;
  try {
    args = parseArgs(process.argv);
  } catch (err) {
    console.error(`REFUSED: ${err.message}`);
    process.exit(2);
  }
  const wantElfs = Boolean(
    args["scanner-so"] || args["vault-so"] || args["scanner-id"] || args["vault-id"],
  );
  if (wantElfs) {
    for (const req of ["scanner-so", "vault-so", "scanner-id", "vault-id"]) {
      if (!args[req]) {
        console.error(`missing --${req}`);
        process.exit(2);
      }
    }
  } else if (!args["platform-tools-tarball"]) {
    console.error(
      "nothing to check: pass --scanner-so/--vault-so/--scanner-id/--vault-id " +
        "and/or --platform-tools-tarball",
    );
    process.exit(2);
  }

  let result;
  try {
    result = checkTestnetProvenance({
      manifestPath: args.manifest ?? DEFAULT_TESTNET_MANIFEST_PATH,
      scannerSo: args["scanner-so"],
      vaultSo: args["vault-so"],
      scannerId: args["scanner-id"],
      vaultId: args["vault-id"],
      platformToolsTarball: args["platform-tools-tarball"],
      allowPendingUpgrade: args.allowPendingUpgrade,
    });
  } catch (err) {
    console.error(`REFUSED: ${err.message}`);
    process.exit(2);
  }

  for (const c of result.checks) {
    console.log(`${c.ok ? "PASS" : "FAIL"} [${c.id}] ${c.detail}`);
  }
  if (result.ok) {
    console.log("TESTNET PROVENANCE OK — SIMD-0500 sBPF v3 ELFs and DR-018 identities verified.");
    process.exit(0);
  }
  console.error("TESTNET PROVENANCE FAILED — SIMD-0500 v3 provenance gate stays CLOSED.");
  process.exit(1);
}

if (process.argv[1] && process.argv[1].endsWith("verify_testnet_provenance.mjs")) {
  main();
}
