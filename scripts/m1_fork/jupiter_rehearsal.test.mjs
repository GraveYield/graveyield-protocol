// SPDX-License-Identifier: Apache-2.0
//
// Offline test suite for GY-M1-SPEC-001 §1.1 & §6.7 Jupiter v6 fork-only swap
// rehearsal harness (`jupiter_rehearsal.mjs`). Zero live network calls.

import test from "node:test";
import assert from "node:assert/strict";
import { generateKeyPairSync, verify as ed25519Verify } from "node:crypto";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  DEVNET_GENESIS_HASH,
  LOCAL_MAINNET_FORK_CLUSTER,
  LocalForkGuardError,
  MAINNET_BETA_GENESIS_HASH,
  MAINNET_JUPITER_V6_PROGRAM_ID,
  WSOL_MINT,
} from "./cluster_guard.mjs";
import {
  JUPITER_REHEARSAL_SCHEMA_VERSION,
  JupiterRehearsalError,
  base58Decode,
  base58Encode,
  buildLegacyTransaction,
  fetchJupiterV6Route,
  loadLocalForkKeypair,
  parseAndValidateRouteBundle,
  runJupiterRehearsal,
  verifyJupiterProgramAvailable,
  verifyRouteAccountDependencies,
} from "./jupiter_rehearsal.mjs";

const SPL_TOKEN_PROGRAM = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const BPF_LOADER_UPGRADEABLE = "BPFLoaderUpgradeab1e11111111111111111111111";
const MEME_MINT = base58Encode(Buffer.alloc(32, 0x11));
const USER_PUBKEY = base58Encode(Buffer.alloc(32, 0x22));
const INPUT_ATA = base58Encode(Buffer.alloc(32, 0x33));
const DEST_WSOL_ATA = base58Encode(Buffer.alloc(32, 0x44));
const POOL_ACCOUNT = base58Encode(Buffer.alloc(32, 0x55));
const TREASURY_PDA = base58Encode(Buffer.alloc(32, 0x66));
const RECENT_BLOCKHASH = base58Encode(Buffer.alloc(32, 0x77));
const LOCAL_GENESIS = base58Encode(Buffer.alloc(32, 0x88));

function makeSplTokenAccountBase64(amountBigInt) {
  const buf = Buffer.alloc(165, 0);
  buf.writeBigUInt64LE(BigInt(amountBigInt), 64);
  return buf.toString("base64");
}

function makeEphemeralKeypairFile() {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  const pkcs8 = privateKey.export({ format: "der", type: "pkcs8" });
  const spki = publicKey.export({ format: "der", type: "spki" });
  const seed = pkcs8.subarray(pkcs8.length - 32);
  const pub = spki.subarray(spki.length - 32);
  const full64 = Array.from(Buffer.concat([seed, pub]));
  const dir = mkdtempSync(join(tmpdir(), "gy-m1-jup-kp-"));
  const file = join(dir, "local_fork_payer.json");
  writeFileSync(file, JSON.stringify(full64), "utf8");
  return { file, publicKeyObj: publicKey, publicKeyBase58: base58Encode(pub) };
}

function makeHealthyRouteBundle({
  user = USER_PUBKEY,
  destAta = DEST_WSOL_ATA,
  inAmount = "1000000",
  outAmount = "500000000",
  slippageBps = 300,
  extraAccounts = [],
  alts = [],
} = {}) {
  return {
    quoteResponse: {
      inputMint: MEME_MINT,
      outputMint: WSOL_MINT,
      inAmount,
      outAmount,
      slippageBps,
    },
    swapInstruction: {
      programId: MAINNET_JUPITER_V6_PROGRAM_ID,
      data: Buffer.from([0xe5, 0x17, 0xcb, 0x97, 0x7a, 0xe3, 0xad, 0x2a, 1, 2, 3]).toString(
        "base64",
      ),
      accounts: [
        { pubkey: user, isSigner: true, isWritable: true },
        { pubkey: INPUT_ATA, isSigner: false, isWritable: true },
        { pubkey: destAta, isSigner: false, isWritable: true },
        { pubkey: POOL_ACCOUNT, isSigner: false, isWritable: true },
        { pubkey: SPL_TOKEN_PROGRAM, isSigner: false, isWritable: false },
        ...extraAccounts,
      ],
    },
    computeBudgetInstructions: [],
    setupInstructions: [],
    cleanupInstruction: null,
    addressLookupTableAddresses: alts,
  };
}

function makeMockForkRpc({
  genesisHash = LOCAL_GENESIS,
  slot = 315_000_000,
  jupiterLoaded = true,
  jupiterExecutable = true,
  jupiterOwner = BPF_LOADER_UPGRADEABLE,
  missingAccounts = new Set(),
  initialInputBalance = 5_000_000n,
  initialDestBalance = 1_000_000n,
  swapInputDelta = 1_000_000n,
  swapOutputDelta = 500_000_000n,
  simulationErr = null,
  payerPubkey = USER_PUBKEY,
} = {}) {
  let inputBal = initialInputBalance;
  let destBal = initialDestBalance;
  const accounts = new Map([
    [
      MAINNET_JUPITER_V6_PROGRAM_ID,
      jupiterLoaded
        ? {
            executable: jupiterExecutable,
            owner: jupiterOwner,
            lamports: 1_141_440,
            data: ["", "base64"],
          }
        : null,
    ],
    [
      SPL_TOKEN_PROGRAM,
      { executable: true, owner: BPF_LOADER_UPGRADEABLE, lamports: 1, data: ["", "base64"] },
    ],
    [
      payerPubkey,
      {
        executable: false,
        owner: "11111111111111111111111111111111",
        lamports: 10_000_000_000,
        data: ["", "base64"],
      },
    ],
    [
      POOL_ACCOUNT,
      {
        executable: false,
        owner: "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8",
        lamports: 6_124_800,
        data: ["AAAA", "base64"],
      },
    ],
  ]);

  const getAccount = (key) => {
    if (missingAccounts.has(key)) return null;
    if (key === INPUT_ATA) {
      return {
        executable: false,
        owner: SPL_TOKEN_PROGRAM,
        lamports: 2_039_280,
        data: [makeSplTokenAccountBase64(inputBal), "base64"],
      };
    }
    if (key === DEST_WSOL_ATA) {
      return {
        executable: false,
        owner: SPL_TOKEN_PROGRAM,
        lamports: 2_039_280,
        data: [makeSplTokenAccountBase64(destBal), "base64"],
      };
    }
    return accounts.get(key) ?? null;
  };

  return async (_url, init) => {
    const req = JSON.parse(init.body);
    const respond = (result) => ({
      ok: true,
      status: 200,
      json: async () => ({ jsonrpc: "2.0", id: req.id, result }),
    });

    switch (req.method) {
      case "getGenesisHash":
        return respond(genesisHash);
      case "getSlot":
        return respond(slot);
      case "getAccountInfo":
        return respond({ context: { slot }, value: getAccount(req.params[0]) });
      case "getMultipleAccounts":
        return respond({
          context: { slot },
          value: req.params[0].map((k) => getAccount(k)),
        });
      case "getLatestBlockhash":
        return respond({
          context: { slot },
          value: { blockhash: RECENT_BLOCKHASH, lastValidBlockHeight: 1000 },
        });
      case "simulateTransaction": {
        if (simulationErr) {
          return respond({
            context: { slot },
            value: { err: simulationErr, logs: ["Program failed"], unitsConsumed: 42_000 },
          });
        }
        const postDest = {
          executable: false,
          owner: SPL_TOKEN_PROGRAM,
          lamports: 2_039_280,
          data: [makeSplTokenAccountBase64(destBal + swapOutputDelta), "base64"],
        };
        return respond({
          context: { slot },
          value: {
            err: null,
            logs: ["Program JUP6... invoke [1]", "Program JUP6... success"],
            unitsConsumed: 185_432,
            accounts: [postDest],
          },
        });
      }
      case "sendTransaction": {
        inputBal -= swapInputDelta;
        destBal += swapOutputDelta;
        return respond("5MockForkSwapSignature11111111111111111111111111111111111111111111111111");
      }
      case "getSignatureStatuses":
        return respond({
          context: { slot },
          value: [{ slot, confirmations: 1, err: null, confirmationStatus: "confirmed" }],
        });
      default:
        throw new Error(`unexpected RPC method: ${req.method}`);
    }
  };
}

test("fetchJupiterV6Route: calls /quote and /swap-instructions with CPI-safe params", async () => {
  const seen = [];
  const bundle = makeHealthyRouteBundle();
  const mockFetch = async (url, init) => {
    seen.push({ url: String(url), method: init?.method ?? "GET", body: init?.body ?? null });
    if (String(url).includes("/quote?")) {
      return { ok: true, status: 200, json: async () => bundle.quoteResponse };
    }
    return { ok: true, status: 200, json: async () => bundle };
  };

  const out = await fetchJupiterV6Route({
    apiBaseUrl: "https://lite-api.jup.ag/swap/v1/",
    inputMint: MEME_MINT,
    outputMint: WSOL_MINT,
    amount: 1_000_000n,
    slippageBps: 300,
    userPublicKey: USER_PUBKEY,
    destinationTokenAccount: DEST_WSOL_ATA,
    fetchImpl: mockFetch,
  });

  assert.equal(seen.length, 2);
  assert.ok(seen[0].url.startsWith("https://lite-api.jup.ag/swap/v1/quote?"));
  assert.ok(seen[0].url.includes("onlyDirectRoutes=true"));
  assert.ok(seen[0].url.includes("asLegacyTransaction=true"));
  assert.equal(seen[1].url, "https://lite-api.jup.ag/swap/v1/swap-instructions");
  const swapPayload = JSON.parse(seen[1].body);
  assert.equal(swapPayload.wrapAndUnwrapSol, false);
  assert.equal(swapPayload.asLegacyTransaction, true);
  assert.match(out.routeSha256, /^[0-9a-f]{64}$/);
});

test("parseAndValidateRouteBundle: enforces N1 forbidden accounts, destination WSOL ATA, and SLIP-001 floor", () => {
  const good = parseAndValidateRouteBundle(makeHealthyRouteBundle(), {
    inputMint: MEME_MINT,
    outputMint: WSOL_MINT,
    slippageBps: 300,
    destinationTokenAccount: DEST_WSOL_ATA,
    forbiddenAccounts: [TREASURY_PDA],
    impliedPoolWsolOutLamports: 500_000_000n,
  });
  assert.equal(good.minOutLamports, 485_000_000n);

  // Poisoned with forbidden treasury account (N1)
  assert.throws(
    () =>
      parseAndValidateRouteBundle(
        makeHealthyRouteBundle({
          extraAccounts: [{ pubkey: TREASURY_PDA, isSigner: false, isWritable: true }],
        }),
        {
          inputMint: MEME_MINT,
          outputMint: WSOL_MINT,
          destinationTokenAccount: DEST_WSOL_ATA,
          forbiddenAccounts: [TREASURY_PDA],
        },
      ),
    (err) => err instanceof JupiterRehearsalError && err.code === "n1-forbidden-account",
  );

  // Wrong program ID
  const wrongProg = makeHealthyRouteBundle();
  wrongProg.swapInstruction.programId = SPL_TOKEN_PROGRAM;
  assert.throws(
    () =>
      parseAndValidateRouteBundle(wrongProg, {
        inputMint: MEME_MINT,
        outputMint: WSOL_MINT,
        destinationTokenAccount: DEST_WSOL_ATA,
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "wrong-jupiter-program",
  );

  // Missing writable destination WSOL ATA
  const readOnlyDest = makeHealthyRouteBundle();
  readOnlyDest.swapInstruction.accounts[2].isWritable = false;
  assert.throws(
    () =>
      parseAndValidateRouteBundle(readOnlyDest, {
        inputMint: MEME_MINT,
        outputMint: WSOL_MINT,
        destinationTokenAccount: DEST_WSOL_ATA,
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "missing-destination-account",
  );

  // NaN slippageBps must fail closed even when quoteResponse.slippageBps is absent
  const noSlipQuote = makeHealthyRouteBundle();
  delete noSlipQuote.quoteResponse.slippageBps;
  assert.throws(
    () =>
      parseAndValidateRouteBundle(noSlipQuote, {
        inputMint: MEME_MINT,
        outputMint: WSOL_MINT,
        slippageBps: Number.NaN,
        destinationTokenAccount: DEST_WSOL_ATA,
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "invalid-slippage",
  );

  // SLIP-001 pool-implied floor breach
  assert.throws(
    () =>
      parseAndValidateRouteBundle(makeHealthyRouteBundle({ outAmount: "400000000" }), {
        inputMint: MEME_MINT,
        outputMint: WSOL_MINT,
        slippageBps: 300,
        destinationTokenAccount: DEST_WSOL_ATA,
        impliedPoolWsolOutLamports: 500_000_000n,
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "slippage-floor-breached",
  );
});

test("verifyJupiterProgramAvailable & verifyRouteAccountDependencies fail closed on missing fork state", async () => {
  await assert.rejects(
    () =>
      verifyJupiterProgramAvailable({
        rpcUrl: "http://127.0.0.1:8899",
        fetchImpl: makeMockForkRpc({ jupiterLoaded: false }),
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "jupiter-program-missing",
  );

  await assert.rejects(
    () =>
      verifyJupiterProgramAvailable({
        rpcUrl: "http://127.0.0.1:8899",
        fetchImpl: makeMockForkRpc({ jupiterExecutable: false }),
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "jupiter-program-not-executable",
  );

  const validated = parseAndValidateRouteBundle(makeHealthyRouteBundle(), {
    inputMint: MEME_MINT,
    outputMint: WSOL_MINT,
    destinationTokenAccount: DEST_WSOL_ATA,
  });

  await assert.rejects(
    () =>
      verifyRouteAccountDependencies({
        rpcUrl: "http://127.0.0.1:8899",
        validatedRoute: validated,
        fetchImpl: makeMockForkRpc({ missingAccounts: new Set([POOL_ACCOUNT]) }),
      }),
    (err) =>
      err instanceof JupiterRehearsalError &&
      err.code === "missing-route-dependencies" &&
      err.details.missingAccounts.includes(POOL_ACCOUNT),
  );
});

test("loadLocalForkKeypair & buildLegacyTransaction produce verifiable Ed25519 signature", () => {
  const { file, publicKeyObj, publicKeyBase58 } = makeEphemeralKeypairFile();
  const kp = loadLocalForkKeypair(file);
  assert.equal(kp.publicKey, publicKeyBase58);

  const validated = parseAndValidateRouteBundle(makeHealthyRouteBundle({ user: kp.publicKey }), {
    inputMint: MEME_MINT,
    outputMint: WSOL_MINT,
    destinationTokenAccount: DEST_WSOL_ATA,
  });
  const tx = buildLegacyTransaction({
    feePayer: kp.publicKey,
    recentBlockhash: RECENT_BLOCKHASH,
    instructions: [validated.swapInstruction],
    signerKeypair: kp,
  });

  assert.ok(tx.signature);
  assert.equal(base58Decode(tx.signature).length, 64);
  // First byte is compact-u16(1), followed by 64-byte signature, followed by messageBytes
  const sigBytes = tx.txBytes.subarray(1, 65);
  const messageBytes = tx.txBytes.subarray(65);
  assert.equal(ed25519Verify(null, messageBytes, publicKeyObj, sigBytes), true);
});

test("runJupiterRehearsal: refuses live Mainnet/Devnet and passes simulation + fork-only execution", async () => {
  // Refuses live Mainnet-Beta genesis
  await assert.rejects(
    () =>
      runJupiterRehearsal({
        rpcUrl: "http://127.0.0.1:8899",
        routeBundle: makeHealthyRouteBundle(),
        inputMint: MEME_MINT,
        userPublicKey: USER_PUBKEY,
        destinationTokenAccount: DEST_WSOL_ATA,
        fetchImpl: makeMockForkRpc({ genesisHash: MAINNET_BETA_GENESIS_HASH }),
      }),
    (err) => err instanceof LocalForkGuardError && err.code === "live-mainnet-refused",
  );

  // Refuses live Devnet genesis
  await assert.rejects(
    () =>
      runJupiterRehearsal({
        rpcUrl: "http://127.0.0.1:8899",
        routeBundle: makeHealthyRouteBundle(),
        inputMint: MEME_MINT,
        userPublicKey: USER_PUBKEY,
        destinationTokenAccount: DEST_WSOL_ATA,
        fetchImpl: makeMockForkRpc({ genesisHash: DEVNET_GENESIS_HASH }),
      }),
    (err) => err instanceof LocalForkGuardError && err.code === "live-devnet-refused",
  );

  // Refuses non-loopback RPC URL
  await assert.rejects(
    () =>
      runJupiterRehearsal({
        rpcUrl: "https://api.mainnet-beta.solana.com",
        routeBundle: makeHealthyRouteBundle(),
        inputMint: MEME_MINT,
        userPublicKey: USER_PUBKEY,
        destinationTokenAccount: DEST_WSOL_ATA,
        fetchImpl: makeMockForkRpc(),
      }),
    (err) => err instanceof LocalForkGuardError && err.code === "non-loopback-rpc",
  );

  // Full simulation + fork-only execution
  const { file } = makeEphemeralKeypairFile();
  const kp = loadLocalForkKeypair(file);
  const report = await runJupiterRehearsal({
    rpcUrl: "http://127.0.0.1:8899",
    routeBundle: makeHealthyRouteBundle({ user: kp.publicKey }),
    inputMint: MEME_MINT,
    outputMint: WSOL_MINT,
    slippageBps: 300,
    userPublicKey: kp.publicKey,
    inputTokenAccount: INPUT_ATA,
    destinationTokenAccount: DEST_WSOL_ATA,
    execute: true,
    payerKeypair: kp,
    fetchImpl: makeMockForkRpc({ payerPubkey: kp.publicKey }),
    now: new Date("2026-12-18T12:00:00.000Z"),
  });

  assert.equal(report.schemaVersion, JUPITER_REHEARSAL_SCHEMA_VERSION);
  assert.equal(report.environment, LOCAL_MAINNET_FORK_CLUSTER);
  assert.equal(report.liveMainnetMutation, false);
  assert.equal(report.programCheck.executable, true);
  assert.equal(report.dependencyCheck.missingAccounts.length, 0);
  assert.equal(report.simulation.passed, true);
  assert.equal(report.simulation.simulatedOutLamports, "500000000");
  assert.equal(report.execution.executed, true);
  assert.equal(report.execution.inputSpent, "1000000");
  assert.equal(report.execution.actualOutLamports, "500000000");

  // Fails closed when simulation output breaches slippage floor
  await assert.rejects(
    () =>
      runJupiterRehearsal({
        rpcUrl: "http://127.0.0.1:8899",
        routeBundle: makeHealthyRouteBundle({ user: kp.publicKey }),
        inputMint: MEME_MINT,
        userPublicKey: kp.publicKey,
        destinationTokenAccount: DEST_WSOL_ATA,
        fetchImpl: makeMockForkRpc({ payerPubkey: kp.publicKey, swapOutputDelta: 100_000_000n }),
      }),
    (err) => err instanceof JupiterRehearsalError && err.code === "simulation-slippage-breached",
  );
});
