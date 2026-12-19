// SPDX-License-Identifier: Apache-2.0
//
// Offline unit tests for Track 3B M1 local Mainnet-fork compatibility:
//   - cluster_guard.mjs (loopback RPC, live Mainnet/Devnet genesis rejection,
//     retired program ID rejection, evidence stamping)
//   - fixture_manifest.mjs (D-01 pc_mint == WSOL enforcement, ELF magic,
//     SHA-256 tamper detection, path traversal, clock-integrity validator args)
//   - start_local_fork.sh --dry-run continuity logging

import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import {
  DEVNET_GENESIS_HASH,
  LOCAL_MAINNET_FORK_CLUSTER,
  LocalForkGuardError,
  MAINNET_BETA_GENESIS_HASH,
  MAINNET_JUPITER_V6_PROGRAM_ID,
  MAINNET_RAYDIUM_V4_PROGRAM_ID,
  WSOL_MINT,
  assertLiveForkEndpoint,
  assertLocalForkGenesisHash,
  assertLoopbackRpcUrl,
  assertNotRetiredProgramId,
  redactRpcUrlForLogs,
  stampLocalForkEvidence,
} from "./cluster_guard.mjs";
import {
  FixtureManifestError,
  M1_FIXTURE_MANIFEST_SCHEMA_VERSION,
  RAYDIUM_AMM_INFO_SIZE,
  RAYDIUM_AMM_OFFSETS,
  base58Encode,
  buildValidatorArgs,
  sha256Hex,
  validateFixtureManifest,
} from "./fixture_manifest.mjs";
import { normalizeRentEpoch, serializeAccountFixture } from "./fetch_m1_fork_fixtures.mjs";

const __dirname = dirname(fileURLToPath(import.meta.url));

function makeSyntheticPubkeyBytes(seedByte) {
  const b = Buffer.alloc(32, seedByte);
  b[0] = seedByte;
  b[31] = (seedByte + 7) & 0xff;
  return b;
}

// Decode base58 for test fixture construction (WSOL_MINT -> 32 bytes)
const B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
function b58decode32(str) {
  const bytes = [0];
  for (const ch of str) {
    const val = B58.indexOf(ch);
    if (val < 0) throw new Error(`bad b58 char ${ch}`);
    let carry = val;
    for (let j = 0; j < bytes.length; j++) {
      carry += bytes[j] * 58;
      bytes[j] = carry & 0xff;
      carry >>= 8;
    }
    while (carry > 0) {
      bytes.push(carry & 0xff);
      carry >>= 8;
    }
  }
  for (let i = 0; i < str.length && str[i] === "1"; i++) bytes.push(0);
  const out = Buffer.from(bytes.reverse());
  if (out.length < 32) {
    return Buffer.concat([Buffer.alloc(32 - out.length), out]);
  }
  return out.subarray(out.length - 32);
}

function createFixtureDir({
  pcMintStr = WSOL_MINT,
  coinMintBytes = makeSyntheticPubkeyBytes(11),
} = {}) {
  const dir = mkdtempSync(join(tmpdir(), "gy-m1-fork-test-"));
  mkdirSync(join(dir, "programs"), { recursive: true });
  mkdirSync(join(dir, "accounts"), { recursive: true });

  const openbookBytes = makeSyntheticPubkeyBytes(22);
  const openbookProgramId = base58Encode(openbookBytes);
  const lpMintBytes = makeSyntheticPubkeyBytes(33);
  const lpMint = base58Encode(lpMintBytes);
  const coinMint = base58Encode(coinMintBytes);
  const poolAddress = base58Encode(makeSyntheticPubkeyBytes(44));

  // Build synthetic ELF files starting with \x7fELF
  const elfHeader = Buffer.from([0x7f, 0x45, 0x4c, 0x46, 0x02, 0x01, 0x01, 0x00]);
  const progs = [
    {
      label: "raydium_v4",
      programId: MAINNET_RAYDIUM_V4_PROGRAM_ID,
      body: Buffer.concat([elfHeader, Buffer.from("raydium")]),
    },
    {
      label: "openbook_market_program",
      programId: openbookProgramId,
      body: Buffer.concat([elfHeader, Buffer.from("openbook")]),
    },
    {
      label: "jupiter_v6",
      programId: MAINNET_JUPITER_V6_PROGRAM_ID,
      body: Buffer.concat([elfHeader, Buffer.from("jupiter")]),
    },
  ];

  const manifestPrograms = progs.map((p) => {
    const rel = join("programs", `${p.label}.so`);
    writeFileSync(join(dir, rel), p.body);
    return {
      label: p.label,
      programId: p.programId,
      file: rel,
      sha256: sha256Hex(p.body),
    };
  });

  // Build 752-byte Raydium AmmInfo
  const ammInfo = Buffer.alloc(RAYDIUM_AMM_INFO_SIZE, 0);
  coinMintBytes.copy(ammInfo, RAYDIUM_AMM_OFFSETS.COIN_MINT);
  b58decode32(pcMintStr).copy(ammInfo, RAYDIUM_AMM_OFFSETS.PC_MINT);
  lpMintBytes.copy(ammInfo, RAYDIUM_AMM_OFFSETS.LP_MINT);
  openbookBytes.copy(ammInfo, RAYDIUM_AMM_OFFSETS.MARKET_PROGRAM);

  const poolAccountJson = JSON.stringify(
    {
      pubkey: poolAddress,
      account: {
        lamports: 6124800,
        data: [ammInfo.toString("base64"), "base64"],
        owner: MAINNET_RAYDIUM_V4_PROGRAM_ID,
        executable: false,
        rentEpoch: 0,
      },
    },
    null,
    2,
  );
  const poolRel = join("accounts", "pool.json");
  writeFileSync(join(dir, poolRel), poolAccountJson, "utf8");

  const manifest = {
    schemaVersion: M1_FIXTURE_MANIFEST_SCHEMA_VERSION,
    environment: LOCAL_MAINNET_FORK_CLUSTER,
    sourceCluster: "mainnet-beta",
    forkSlot: 310_000_000,
    fetchedAtIso: "2026-12-18T00:00:00.000Z",
    pool: {
      poolAddress,
      coinMint,
      pcMint: pcMintStr,
      lpMint,
      marketProgram: openbookProgramId,
    },
    programs: manifestPrograms,
    accounts: [
      {
        label: "pool",
        pubkey: poolAddress,
        file: poolRel,
        sha256: sha256Hex(Buffer.from(poolAccountJson, "utf8")),
      },
    ],
  };

  writeFileSync(join(dir, "manifest.json"), JSON.stringify(manifest, null, 2), "utf8");
  return { dir, manifest };
}

test("cluster_guard: accepts loopback RPC URLs and refuses remote Mainnet/Devnet URLs", () => {
  assert.equal(assertLoopbackRpcUrl("http://127.0.0.1:8899"), "http://127.0.0.1:8899/");
  assert.equal(assertLoopbackRpcUrl("http://localhost:8899"), "http://localhost:8899/");
  assert.equal(assertLoopbackRpcUrl("http://[::1]:8899"), "http://[::1]:8899/");

  for (const bad of [
    "https://api.mainnet-beta.solana.com",
    "https://api.devnet.solana.com",
    "https://mainnet.helius-rpc.com/?api-key=secret",
    "ws://127.0.0.1:8900",
    "not-a-url",
  ]) {
    assert.throws(() => assertLoopbackRpcUrl(bad), LocalForkGuardError);
  }

  assert.throws(
    () => assertLoopbackRpcUrl("not a url ?api-key=super-secret-token"),
    (err) =>
      err instanceof LocalForkGuardError &&
      err.code === "invalid-rpc-url" &&
      !err.message.includes("super-secret-token"),
  );
});

test("cluster_guard: refuses live Mainnet-Beta and Devnet genesis hashes and retired program IDs", () => {
  assert.throws(
    () => assertLocalForkGenesisHash(MAINNET_BETA_GENESIS_HASH),
    (err) => {
      return err instanceof LocalForkGuardError && err.code === "live-mainnet-refused";
    },
  );
  assert.throws(
    () => assertLocalForkGenesisHash(DEVNET_GENESIS_HASH),
    (err) => {
      return err instanceof LocalForkGuardError && err.code === "live-devnet-refused";
    },
  );
  assert.equal(
    assertLocalForkGenesisHash("LocalForkGenesisHash11111111111111111111111"),
    "LocalForkGenesisHash11111111111111111111111",
  );

  assert.throws(
    () => assertNotRetiredProgramId("Bd5smhQgMrvcRw9j659MNTKySpBJsKZLBKtinCAGs7rg"),
    (err) => err instanceof LocalForkGuardError && err.code === "retired-program-id",
  );
  assert.throws(
    () => assertNotRetiredProgramId("HUyoG5vUmYZJDjdBCxRLLAfm98vEXh63WL3pLARox3v6"),
    (err) => err instanceof LocalForkGuardError && err.code === "retired-program-id",
  );
});

test("cluster_guard: assertLiveForkEndpoint verifies loopback + non-live genesis hash", async () => {
  const mockFetch = async () => ({
    ok: true,
    json: async () => ({
      jsonrpc: "2.0",
      id: 1,
      result: "ForkGenesis11111111111111111111111111111111",
    }),
  });
  const res = await assertLiveForkEndpoint("http://127.0.0.1:8899", mockFetch);
  assert.equal(res.genesisHash, "ForkGenesis11111111111111111111111111111111");

  const mainnetFetch = async () => ({
    ok: true,
    json: async () => ({ jsonrpc: "2.0", id: 1, result: MAINNET_BETA_GENESIS_HASH }),
  });
  await assert.rejects(
    () => assertLiveForkEndpoint("http://127.0.0.1:8899", mainnetFetch),
    (err) => err instanceof LocalForkGuardError && err.code === "live-mainnet-refused",
  );
});

test("cluster_guard: stampLocalForkEvidence stamps unambiguous local-mainnet-fork provenance", () => {
  const stamped = stampLocalForkEvidence(
    { stage: 1 },
    { genesisHash: "ForkGenesis11111111111111111111111111111111", forkSlot: 12345 },
  );
  assert.equal(stamped.environment, LOCAL_MAINNET_FORK_CLUSTER);
  assert.equal(stamped.liveMainnetMutation, false);
  assert.equal(stamped.forkProvenance.forkSlot, 12345);
  assert.equal(
    redactRpcUrlForLogs("https://mainnet.helius-rpc.com/?api-key=super-secret"),
    "https://mainnet.helius-rpc.com",
  );
});

test("fixture_manifest: validates D-01 compliant manifest and builds clock-safe validator args", () => {
  const { dir, manifest } = createFixtureDir();
  try {
    const validated = validateFixtureManifest(manifest, dir);
    assert.equal(validated.environment, LOCAL_MAINNET_FORK_CLUSTER);
    assert.equal(validated.programs.length, 3);
    assert.equal(validated.accounts.length, 1);

    const args = buildValidatorArgs(validated, {
      ledgerDir: join(dir, "ledger"),
      rpcPort: 8899,
      reset: true,
    });
    assert.ok(args.includes("--bind-address"));
    assert.ok(args.includes("127.0.0.1"));
    assert.ok(args.includes("--upgradeable-program"));
    assert.ok(!args.includes("--bpf-program"));
    assert.ok(args.includes("none"));
    assert.ok(args.includes(MAINNET_RAYDIUM_V4_PROGRAM_ID));
    assert.ok(args.includes(MAINNET_JUPITER_V6_PROGRAM_ID));
    // M1 §1.2: boot-only --warp-slot anchored strictly to forkSlot; zero clock-acceleration flags
    const warpIdx = args.indexOf("--warp-slot");
    assert.ok(warpIdx !== -1, "reset boot must anchor --warp-slot to manifest.forkSlot");
    assert.equal(args[warpIdx + 1], String(validated.forkSlot));
    for (const forbidden of ["--slots-per-epoch", "--ticks-per-slot"]) {
      assert.ok(!args.includes(forbidden), `forbidden clock-acceleration flag found: ${forbidden}`);
    }
    const resumeArgs = buildValidatorArgs(validated, {
      ledgerDir: join(dir, "ledger"),
      rpcPort: 8899,
      reset: false,
    });
    for (const forbidden of ["--warp-slot", "--slots-per-epoch", "--ticks-per-slot"]) {
      assert.ok(!resumeArgs.includes(forbidden), `forbidden resume flag found: ${forbidden}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("fixture_manifest: fails closed on D-01 violation, SHA-256 tamper, and non-ELF program", () => {
  // 1. D-01 violation (pcMint != WSOL)
  const badD01 = createFixtureDir({ pcMintStr: base58Encode(makeSyntheticPubkeyBytes(99)) });
  try {
    assert.throws(
      () => validateFixtureManifest(badD01.manifest, badD01.dir),
      (err) => err instanceof FixtureManifestError && err.code === "d01-sourcing-violation",
    );
  } finally {
    rmSync(badD01.dir, { recursive: true, force: true });
  }

  // 2. SHA-256 tamper on account file
  const tampered = createFixtureDir();
  try {
    writeFileSync(join(tampered.dir, "accounts", "pool.json"), '{"tampered":true}', "utf8");
    assert.throws(
      () => validateFixtureManifest(tampered.manifest, tampered.dir),
      (err) => err instanceof FixtureManifestError && err.code === "sha256-mismatch",
    );
  } finally {
    rmSync(tampered.dir, { recursive: true, force: true });
  }

  // 3. Non-ELF binary for jupiter_v6
  const badElf = createFixtureDir();
  try {
    const fakeBytes = Buffer.from("NOT_AN_ELF_BINARY");
    writeFileSync(join(badElf.dir, "programs", "jupiter_v6.so"), fakeBytes);
    badElf.manifest.programs[2].sha256 = sha256Hex(fakeBytes);
    assert.throws(
      () => validateFixtureManifest(badElf.manifest, badElf.dir),
      (err) => err instanceof FixtureManifestError && err.code === "invalid-elf",
    );
  } finally {
    rmSync(badElf.dir, { recursive: true, force: true });
  }
});

test("start_local_fork.sh --dry-run validates manifest and appends continuity JSONL", () => {
  const { dir } = createFixtureDir();
  const stateDir = join(dir, "state");
  try {
    const out = execFileSync(
      "bash",
      [
        join(__dirname, "start_local_fork.sh"),
        "--manifest",
        join(dir, "manifest.json"),
        "--state-dir",
        stateDir,
        "--rpc-port",
        "18899",
        "--dry-run",
      ],
      { encoding: "utf8" },
    );
    assert.match(out, /"ok": true/);
    assert.match(out, /--bind-address 127\.0\.0\.1/);
    assert.doesNotMatch(out, /--warp-slot/);

    const logLines = readFileSync(join(stateDir, "validator-continuity.jsonl"), "utf8")
      .trim()
      .split("\n");
    assert.equal(logLines.length, 1);
    const entry = JSON.parse(logLines[0]);
    assert.equal(entry.environment, LOCAL_MAINNET_FORK_CLUSTER);
    assert.equal(entry.liveMainnetMutation, false);
    assert.equal(entry.event, "dry_run_validated");
    assert.equal(entry.rpcPort, 18899);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("fetch_m1_fork_fixtures normalizes u64::MAX rentEpoch float to safe u64 integer", () => {
  // JS JSON.parse rounds Mainnet rent-exempt u64::MAX (18446744073709551615)
  // to float 1.8446744073709552e+19, which solana-test-validator rejects.
  assert.equal(normalizeRentEpoch(JSON.parse("18446744073709551615")), 0);
  assert.equal(normalizeRentEpoch(0), 0);
  assert.equal(normalizeRentEpoch(612), 612);
  assert.equal(normalizeRentEpoch(null), 0);
  assert.equal(normalizeRentEpoch(undefined), 0);
  assert.equal(normalizeRentEpoch(-1), 0);
  assert.equal(normalizeRentEpoch(1.5), 0);

  const serialized = serializeAccountFixture({
    pubkey: "B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP",
    lamports: 6124800,
    dataBase64: "AAAA",
    owner: MAINNET_RAYDIUM_V4_PROGRAM_ID,
    executable: false,
    rentEpoch: JSON.parse("18446744073709551615"),
  });
  assert.match(serialized, /"rentEpoch": 0\b/);
  assert.doesNotMatch(serialized, /"rentEpoch":\s*\d+(?:\.\d+)?[eE][+-]?\d+/);
  const parsed = JSON.parse(serialized);
  assert.equal(parsed.account.rentEpoch, 0);
  assert.equal(parsed.account.lamports, 6124800);

  assert.throws(
    () =>
      serializeAccountFixture({
        pubkey: "B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP",
        lamports: -1,
        dataBase64: "AAAA",
        owner: MAINNET_RAYDIUM_V4_PROGRAM_ID,
        executable: false,
        rentEpoch: 0,
      }),
    /Invalid lamports/,
  );
});
