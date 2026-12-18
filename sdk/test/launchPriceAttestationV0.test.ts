import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { PublicKey, type Connection } from "@solana/web3.js";
import { deriveLaunchPriceV4 } from "../src/launchPriceAttestation.js";

describe("deriveLaunchPriceV4 — v0 ALT account key resolution (Track 3E regression)", () => {
  test("passes loadedAddresses to message.getAccountKeys so v0 ALT swaps do not throw", async () => {
    const ammProgramId = new PublicKey("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8");
    const poolAddress = new PublicKey(Buffer.alloc(32, 1));
    const coinVault = new PublicKey(Buffer.alloc(32, 2));
    const pcVault = new PublicKey(Buffer.alloc(32, 3));
    const coinMint = new PublicKey(Buffer.alloc(32, 4));
    const pcMint = new PublicKey("So11111111111111111111111111111111111111112");
    const payer = new PublicKey(Buffer.alloc(32, 5));

    const poolBuf = Buffer.alloc(752);
    coinVault.toBuffer().copy(poolBuf, 336);
    pcVault.toBuffer().copy(poolBuf, 368);
    coinMint.toBuffer().copy(poolBuf, 400);
    pcMint.toBuffer().copy(poolBuf, 432);

    const sig =
      "4UP5oh8PCppYBLpRjkPZEqQ39k735Yk8RjExRNSkxecHacwUUZ26HUFUdWscDrRCELm1rt2V3NzT22WbE6J9E8Ya";
    let sigCalls = 0;

    const fakeConn = {
      async getAccountInfo(pk: PublicKey) {
        if (!pk.equals(poolAddress)) return null;
        return { data: poolBuf, executable: false, lamports: 1_000_000, owner: ammProgramId };
      },
      async getSignaturesForAddress() {
        sigCalls += 1;
        if (sigCalls === 1) {
          return [{ signature: sig, slot: 252126315, blockTime: 1709594123, err: null }];
        }
        return [];
      },
      async getTransaction() {
        const staticKeys = [payer, ammProgramId];
        const loaded = { writable: [poolAddress, coinVault, pcVault], readonly: [] as PublicKey[] };
        return {
          slot: 252126315,
          blockTime: 1709594123,
          transaction: {
            message: {
              getAccountKeys(opts?: { accountKeysFromLookups?: typeof loaded | null }) {
                if (!opts?.accountKeysFromLookups) {
                  throw new Error(
                    "Failed to get account keys because address table lookups were not resolved",
                  );
                }
                return {
                  keySegments: () => [
                    staticKeys,
                    opts.accountKeysFromLookups.writable,
                    opts.accountKeysFromLookups.readonly,
                  ],
                };
              },
              compiledInstructions: [{ programIdIndex: 1, accountKeyIndexes: [2, 3, 4] }],
            },
          },
          meta: {
            err: null,
            loadedAddresses: loaded,
            innerInstructions: [],
            preTokenBalances: [
              { accountIndex: 3, mint: coinMint.toBase58(), uiTokenAmount: { amount: "1000000" } },
              { accountIndex: 4, mint: pcMint.toBase58(), uiTokenAmount: { amount: "500000" } },
            ],
            postTokenBalances: [
              { accountIndex: 3, mint: coinMint.toBase58(), uiTokenAmount: { amount: "1100000" } },
              { accountIndex: 4, mint: pcMint.toBase58(), uiTokenAmount: { amount: "454545" } },
            ],
          },
        };
      },
    } as unknown as Connection;

    const deriv = await deriveLaunchPriceV4(fakeConn, ammProgramId, poolAddress);
    assert.ok(deriv, "expected non-null LaunchPriceDerivation");
    assert.equal(deriv.signature, sig);
    assert.equal(deriv.firstSwapSlot, 252126315);
    assert.equal(deriv.firstSwapUnixTs, 1709594123);
    assert.equal(deriv.launchPriceQ64x64, (500_000n << 64n) / 1_000_000n);
  });
});
