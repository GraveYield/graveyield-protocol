// SPDX-License-Identifier: Apache-2.0
//
// Phase 1 SDK wire-sync regression tests (P1.2 / P1.3 / P1.7 / P1.8 / P2.4).

import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { PublicKey, SYSVAR_INSTRUCTIONS_PUBKEY, SYSVAR_SLOT_HASHES_PUBKEY } from "@solana/web3.js";
import {
  AccountDisc,
  GraveYieldClient,
  RAYDIUM_V4_AMM_INFO_SIZE,
  RAYDIUM_V4_AMM_SLICE_LENGTH,
  RAYDIUM_V4_AMM_SLICE_OFFSET,
  RAYDIUM_V4_PROGRAM_ID,
  SNAPSHOT_ATTESTATION_MSG_LEN,
  SNAPSHOT_IX_MSG_OFFSET,
  UNCX_RAYDIUM_V4_LOCKER_PROGRAM_ID,
  WSOL_MINT,
  buildSalvagePoolIx,
  buildScannerAcceptAuthorityIx,
  buildScannerCancelAuthorityTransferIx,
  buildScannerCancelConfigUpdateIx,
  buildScannerExecuteConfigUpdateIx,
  buildScannerProposeAuthorityIx,
  buildScannerQueueConfigUpdateIx,
  buildSnapshotAttestationMessage,
  buildSnapshotEd25519VerifyInstruction,
  buildVaultAcceptAuthorityIx,
  buildVaultCancelAuthorityTransferIx,
  buildVaultCancelConfigUpdateIx,
  buildVaultExecuteConfigUpdateIx,
  buildVaultInitializeIx,
  buildVaultProposeAuthorityIx,
  buildVaultQueueConfigUpdateIx,
  buildWithdrawProtocolTreasuryIx,
  decodeGraveYieldError,
  decodeGraveYieldErrorCode,
  decodeScannerProtocolConfig,
  decodeVaultProtocolConfig,
  deriveLaunchPriceV4,
  extractCustomErrorCode,
  minLpBurnRequired,
  normalizeV4WsolPair,
  parseSnapshotAttestationMessage,
  parseV4AmmInfoSlice,
  protocolTreasuryPda,
  raydiumV4ScannerRemainingAccounts,
  safeJsonStringify,
  scannerPendingConfigUpdatePda,
  uncxLpTrackerPda,
  vaultPendingConfigUpdatePda,
} from "../src/index.js";
import { encodeAmmInfo, encodeScannerConfig, encodeVaultConfig } from "./fakeRpc.js";

let nextSeed = 1;
const uniquePk = (): PublicKey => {
  const bytes = new Uint8Array(32);
  bytes[0] = nextSeed++;
  bytes[1] = 0x55;
  return new PublicKey(bytes);
};

const SCANNER_ID = uniquePk();
const VAULT_ID = uniquePk();
const AUTHORITY = uniquePk();
const ORACLE = uniquePk();
const POOL = uniquePk();
const LP_MINT = uniquePk();
const MEME_MINT = uniquePk();

describe("P1.8 error decoding & BigInt safety", () => {
  test("decodes all Phase 1 error codes (6035-6037, live 7014, 7022-7033)", () => {
    const expected: Record<number, string> = {
      6035: "TimelockNotElapsed",
      6036: "AuthorityTransferPending",
      6037: "NoPendingAuthorityTransfer",
      7014: "TimelockNotElapsed",
      7022: "InvariantViolation",
      7023: "SnapshotAttestationMissing",
      7024: "InvalidSnapshotAttestationOffsets",
      7025: "SnapshotOracleMismatch",
      7026: "SnapshotAttestationBindingMismatch",
      7027: "SnapshotAttestationStale",
      7028: "SnapshotAttestationSlotHashMismatch",
      7029: "SnapshotAttestationSlotInvalid",
      7030: "InsufficientLpBurn",
      7031: "InsufficientTreasuryBalance",
      7032: "AuthorityTransferPending",
      7033: "NoPendingAuthorityTransfer",
    };
    for (const [codeStr, name] of Object.entries(expected)) {
      const code = Number(codeStr);
      const decoded = decodeGraveYieldErrorCode(code);
      assert.ok(decoded, `missing code ${code}`);
      assert.equal(decoded.name, name);
    }
    assert.ok(!decodeGraveYieldErrorCode(7014)?.description.includes("reserved"));
  });

  test("extracts BigInt and numeric structured InstructionError custom codes", () => {
    const bigErr = { InstructionError: [2n, { Custom: 7022n }] };
    assert.equal(extractCustomErrorCode(bigErr), 7022);
    assert.equal(decodeGraveYieldError(bigErr)?.name, "InvariantViolation");
    assert.equal(safeJsonStringify(bigErr), '{"InstructionError":["2",{"Custom":"7022"}]}');
    const numErr = { InstructionError: [1, { Custom: 6035 }] };
    assert.equal(extractCustomErrorCode(numErr), 6035);
    assert.equal(decodeGraveYieldError(numErr)?.name, "TimelockNotElapsed");
  });
});

describe("P1.3 snapshot attestation & salvage_pool wire layout", () => {
  test("GY_SNAP1 192-byte roundtrip, precompile offset 128, and minLpBurnRequired ceil math", () => {
    const root = new Uint8Array(32).fill(0xab);
    const slotHash = new Uint8Array(32).fill(0xcd);
    const msg = buildSnapshotAttestationMessage({
      ammProgramId: RAYDIUM_V4_PROGRAM_ID,
      poolAddress: POOL,
      lpMint: LP_MINT,
      lpSnapshotMerkleRoot: root,
      lpTotalSupplyAtSnapshot: 100_001n,
      minLpBurnAmount: 1_001n,
      issuedSlot: 42,
      slotHash,
    });
    assert.equal(msg.length, SNAPSHOT_ATTESTATION_MSG_LEN);
    assert.equal(Buffer.from(msg.slice(0, 8)).toString("ascii"), "GY_SNAP1");
    const parsed = parseSnapshotAttestationMessage(msg);
    assert.ok(parsed.poolAddress.equals(POOL));
    assert.ok(parsed.lpMint.equals(LP_MINT));
    assert.equal(parsed.lpTotalSupplyAtSnapshot, 100_001n);
    assert.equal(parsed.minLpBurnAmount, 1_001n);
    assert.equal(parsed.issuedSlot, 42);

    const bad = msg.slice();
    bad[0] = 0;
    assert.throws(() => parseSnapshotAttestationMessage(bad), /domain tag/);

    const precompile = buildSnapshotEd25519VerifyInstruction({
      signature: new Uint8Array(64).fill(9),
      oraclePublicKey: ORACLE,
      salvageInstructionIndex: 3,
    });
    const precompileBuf = Buffer.from(precompile.data);
    assert.equal(precompileBuf.readUInt16LE(10), SNAPSHOT_IX_MSG_OFFSET);
    assert.equal(precompileBuf.readUInt16LE(12), SNAPSHOT_ATTESTATION_MSG_LEN);
    assert.equal(precompileBuf.readUInt16LE(14), 3);

    assert.equal(minLpBurnRequired(0n, 100), 0n);
    assert.equal(minLpBurnRequired(10_001n, 1), 2n); // ceil(10001 / 10000) = 2
    assert.equal(minLpBurnRequired(100n, 1), 1n);
    assert.equal(minLpBurnRequired(10_000n, 100), 100n);

    const ix = buildSalvagePoolIx({
      vaultProgramId: VAULT_ID,
      scannerProgramId: SCANNER_ID,
      ammProgramId: RAYDIUM_V4_PROGRAM_ID,
      poolAddress: POOL,
      salvor: AUTHORITY,
      salvorLpTokenAccount: uniquePk(),
      lpMint: LP_MINT,
      memecoinMint: MEME_MINT,
      lpSnapshotMerkleRoot: root,
      lpTotalSupplyAtSnapshot: 100_001n,
      salvorLpAmount: 1_001n,
      minQuoteOutputLamports: 0n,
      snapshotMsg: msg,
      jupiterRouteData: new Uint8Array([1, 2, 3]),
      jupiterRouteAccountsLen: 0,
      raydiumV4RemainingAccounts: Array.from({ length: 13 }, () => ({
        pubkey: uniquePk(),
        isSigner: false,
        isWritable: false,
      })),
      jupiterRouteAccounts: [],
    });
    assert.equal(ix.keys.length, 23 + 13);
    assert.ok(ix.keys[21]?.pubkey.equals(SYSVAR_INSTRUCTIONS_PUBKEY));
    assert.ok(ix.keys[22]?.pubkey.equals(SYSVAR_SLOT_HASHES_PUBKEY));
    assert.deepEqual(
      Uint8Array.from(ix.data.subarray(SNAPSHOT_IX_MSG_OFFSET, SNAPSHOT_IX_MSG_OFFSET + 192)),
      msg,
    );
  });
});

describe("P1.7 ProtocolConfig decoders, governance & treasury builders", () => {
  test("decodes 252B Scanner and 210B Vault ProtocolConfig Phase 1 fields", () => {
    const sRaw = encodeScannerConfig({
      authority: AUTHORITY,
      activityOracle: ORACLE,
      launchPriceOracle: ORACLE,
      timelockSeconds: 300_000n,
    });
    assert.equal(sRaw.length, 252);
    const sCfg = decodeScannerProtocolConfig(sRaw);
    assert.equal(sCfg.timelockSeconds, 300_000n);
    assert.deepEqual(
      Buffer.from(sCfg.accountDiscriminator),
      Buffer.from(AccountDisc.ProtocolConfig),
    );

    const vRaw = encodeVaultConfig({
      authority: AUTHORITY,
      snapshotOracle: ORACLE,
      minLpBurnBps: 250,
    });
    assert.equal(vRaw.length, 210);
    const vCfg = decodeVaultProtocolConfig(vRaw);
    assert.ok(vCfg.snapshotOracle.equals(ORACLE));
    assert.equal(vCfg.minLpBurnBps, 250);
  });

  test("builds OBS-04 vault init and P1.7 governance/treasury instructions with exact accounts", () => {
    const initIx = buildVaultInitializeIx({
      vaultProgramId: VAULT_ID,
      authority: AUTHORITY,
      payer: AUTHORITY,
    });
    assert.equal(initIx.keys.length, 4);
    assert.ok(initIx.keys[3]?.pubkey.equals(protocolTreasuryPda(VAULT_ID)));
    assert.equal(initIx.keys[3]?.isWritable, true);

    const nextAuth = uniquePk();
    const sq = buildScannerQueueConfigUpdateIx({
      scannerProgramId: SCANNER_ID,
      authority: AUTHORITY,
      params: { timelockSeconds: 259_200n },
    });
    assert.ok(sq.keys[1]?.pubkey.equals(scannerPendingConfigUpdatePda(SCANNER_ID)));
    assert.equal(
      buildScannerExecuteConfigUpdateIx({ scannerProgramId: SCANNER_ID, authority: AUTHORITY }).keys
        .length,
      3,
    );
    assert.equal(
      buildScannerCancelConfigUpdateIx({ scannerProgramId: SCANNER_ID, authority: AUTHORITY }).keys
        .length,
      3,
    );
    assert.equal(
      buildScannerProposeAuthorityIx({
        scannerProgramId: SCANNER_ID,
        authority: AUTHORITY,
        newAuthority: nextAuth,
      }).data.length,
      40,
    );
    assert.equal(
      buildScannerAcceptAuthorityIx({ scannerProgramId: SCANNER_ID, pendingAuthority: nextAuth })
        .keys.length,
      2,
    );
    assert.equal(
      buildScannerCancelAuthorityTransferIx({ scannerProgramId: SCANNER_ID, authority: AUTHORITY })
        .keys.length,
      2,
    );

    const vq = buildVaultQueueConfigUpdateIx({
      vaultProgramId: VAULT_ID,
      authority: AUTHORITY,
      params: { minLpBurnBps: 100, snapshotOracle: ORACLE },
    });
    assert.ok(vq.keys[1]?.pubkey.equals(vaultPendingConfigUpdatePda(VAULT_ID)));
    assert.equal(
      buildVaultExecuteConfigUpdateIx({ vaultProgramId: VAULT_ID, authority: AUTHORITY }).keys
        .length,
      3,
    );
    assert.equal(
      buildVaultCancelConfigUpdateIx({ vaultProgramId: VAULT_ID, authority: AUTHORITY }).keys
        .length,
      3,
    );
    assert.equal(
      buildVaultProposeAuthorityIx({
        vaultProgramId: VAULT_ID,
        authority: AUTHORITY,
        newAuthority: nextAuth,
      }).data.length,
      40,
    );
    assert.equal(
      buildVaultAcceptAuthorityIx({ vaultProgramId: VAULT_ID, pendingAuthority: nextAuth }).keys
        .length,
      2,
    );
    assert.equal(
      buildVaultCancelAuthorityTransferIx({ vaultProgramId: VAULT_ID, authority: AUTHORITY }).keys
        .length,
      2,
    );
    const wd = buildWithdrawProtocolTreasuryIx({
      vaultProgramId: VAULT_ID,
      authority: AUTHORITY,
      destination: nextAuth,
      amountLamports: 100_000n,
    });
    assert.equal(wd.keys.length, 5);
    assert.ok(wd.keys[1]?.pubkey.equals(protocolTreasuryPda(VAULT_ID)));
  });
});

describe("P1.2 / P2.1 / P2.4 Raydium slice, remainingAccounts, certifyAndSalvage, and v1 tx fallback", () => {
  test("parses 160B slice, normalizes coin=WSOL, and builds scanner remainingAccounts", () => {
    const coinVault = uniquePk();
    const pcVault = uniquePk();
    const full = encodeAmmInfo({
      coinVault,
      pcVault,
      baseMint: WSOL_MINT,
      quoteMint: MEME_MINT,
      lpMint: LP_MINT,
    });
    assert.equal(full.length, RAYDIUM_V4_AMM_INFO_SIZE);
    const slice = full.slice(
      RAYDIUM_V4_AMM_SLICE_OFFSET,
      RAYDIUM_V4_AMM_SLICE_OFFSET + RAYDIUM_V4_AMM_SLICE_LENGTH,
    );
    const parsed = parseV4AmmInfoSlice(POOL, slice);
    assert.ok(parsed.coinVault.equals(coinVault));
    assert.ok(parsed.lpMint.equals(LP_MINT));

    const norm = normalizeV4WsolPair(parsed);
    assert.equal(norm.coinIsWsol, true);
    assert.ok(norm.memecoinMint.equals(MEME_MINT));
    assert.ok(norm.wsolVault.equals(coinVault));
    assert.ok(norm.memecoinVault.equals(pcVault));

    const rem = raydiumV4ScannerRemainingAccounts({
      poolAddress: POOL,
      coinVault,
      pcVault,
      lpMint: LP_MINT,
    });
    assert.equal(rem.length, 4);
    assert.ok(rem[3]?.pubkey.equals(uncxLpTrackerPda(POOL, UNCX_RAYDIUM_V4_LOCKER_PROGRAM_ID)));
  });

  test("buildCertifyAndSalvageIxs returns precompileIx and optional snapshotPrecompileIx", () => {
    const client = new GraveYieldClient({
      connection: {} as never,
      cluster: "localnet",
      graveScannerProgramId: SCANNER_ID,
      graveVaultProgramId: VAULT_ID,
    });
    const out = client.buildCertifyAndSalvageIxs({
      phase2: {
        ammProgramId: RAYDIUM_V4_PROGRAM_ID,
        poolAddress: POOL,
        derivation: { lastSwapUnixTs: 1_700_000_000, slot: 100, signature: "sig" },
        slotHash: new Uint8Array(32).fill(1),
        signature: new Uint8Array(64).fill(2),
        oraclePublicKey: ORACLE,
        writer: AUTHORITY,
        scannerInstructionIndex: 3,
      },
      salvage: {
        vaultProgramId: VAULT_ID,
        scannerProgramId: SCANNER_ID,
        ammProgramId: RAYDIUM_V4_PROGRAM_ID,
        poolAddress: POOL,
        salvor: AUTHORITY,
        salvorLpTokenAccount: uniquePk(),
        lpMint: LP_MINT,
        memecoinMint: MEME_MINT,
        lpSnapshotMerkleRoot: new Uint8Array(32).fill(3),
        lpTotalSupplyAtSnapshot: 1_000n,
        salvorLpAmount: 100n,
        minQuoteOutputLamports: 0n,
        snapshotMsg: new Uint8Array(192).fill(4),
        jupiterRouteData: new Uint8Array(0),
        jupiterRouteAccountsLen: 0,
        raydiumV4RemainingAccounts: Array.from({ length: 13 }, () => ({
          pubkey: uniquePk(),
          isSigner: false,
          isWritable: false,
        })),
        jupiterRouteAccounts: [],
      },
      snapshotAttestation: {
        signature: new Uint8Array(64).fill(5),
        oraclePublicKey: ORACLE,
      },
    });
    assert.ok(out.precompileIx);
    assert.equal(Buffer.from(out.precompileIx.data).readUInt16LE(14), 3);
    assert.ok(out.snapshotPrecompileIx);
    assert.equal(Buffer.from(out.snapshotPrecompileIx.data).readUInt16LE(14), 5);
  });

  test("deriveLaunchPriceV4 falls back from tx v1 to v0 and normalizes coin=WSOL", async () => {
    const coinVault = uniquePk();
    const pcVault = uniquePk();
    const ammData = encodeAmmInfo({
      coinVault,
      pcVault,
      baseMint: WSOL_MINT,
      quoteMint: MEME_MINT,
      lpMint: LP_MINT,
    });
    const versionsSeen: number[] = [];
    const fakeConn = {
      async getAccountInfo(pk: PublicKey) {
        if (pk.equals(POOL)) return { data: Buffer.from(ammData), owner: RAYDIUM_V4_PROGRAM_ID };
        return null;
      },
      async getSignaturesForAddress() {
        return [{ signature: "sig1", slot: 55, blockTime: 1_700_000_000, err: null }];
      },
      async getTransaction(_sig: string, cfg: { maxSupportedTransactionVersion: number }) {
        versionsSeen.push(cfg.maxSupportedTransactionVersion);
        if (cfg.maxSupportedTransactionVersion === 1) {
          throw new Error("Transaction version (1) is not supported");
        }
        return {
          transaction: {
            message: {
              getAccountKeys: () => ({
                keySegments: () => [[RAYDIUM_V4_PROGRAM_ID, POOL, coinVault, pcVault]],
              }),
              compiledInstructions: [{ programIdIndex: 0, accountKeyIndexes: [1, 2, 3] }],
            },
          },
          meta: {
            innerInstructions: [],
            preTokenBalances: [
              { accountIndex: 2, uiTokenAmount: { amount: "2000" } }, // WSOL (coin)
              { accountIndex: 3, uiTokenAmount: { amount: "1000" } }, // meme (pc)
            ],
            postTokenBalances: [
              { accountIndex: 2, uiTokenAmount: { amount: "2100" } },
              { accountIndex: 3, uiTokenAmount: { amount: "950" } },
            ],
          },
        };
      },
    };
    const res = await deriveLaunchPriceV4(fakeConn as never, RAYDIUM_V4_PROGRAM_ID, POOL);
    assert.deepEqual(versionsSeen, [1, 0]);
    assert.ok(res);
    assert.ok(res.baseMint.equals(MEME_MINT));
    assert.ok(res.quoteMint.equals(WSOL_MINT));
    assert.equal(res.launchPriceQ64x64, (2000n << 64n) / 1000n);
  });
});
