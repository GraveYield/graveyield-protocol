// SPDX-License-Identifier: Apache-2.0
//
// PROTO-10: pin Scope A Solana Testnet program IDs, genesis hash, RPC URL,
// and the `"testnet"` Cluster union member against the canonical identities
// in `scripts/testnet/testnet_identities.mjs`.

import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { Connection, PublicKey } from "@solana/web3.js";

import {
  GraveYieldClient,
  TESTNET_SCANNER_PROGRAM_ID,
  TESTNET_VAULT_PROGRAM_ID,
  TESTNET_GENESIS_HASH,
  TESTNET_RPC_URL,
  type Cluster,
} from "../src/index.js";

describe("Scope A Solana Testnet SDK identities (PROTO-10)", () => {
  test("exports canonical Scope A testnet program IDs and network identity", () => {
    assert.equal(TESTNET_SCANNER_PROGRAM_ID, "HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG");
    assert.equal(TESTNET_VAULT_PROGRAM_ID, "5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o");
    assert.equal(TESTNET_GENESIS_HASH, "4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY");
    assert.equal(TESTNET_RPC_URL, "https://api.testnet.solana.com");

    // Both program IDs must parse cleanly as Solana PublicKeys.
    assert.equal(new PublicKey(TESTNET_SCANNER_PROGRAM_ID).toBase58(), TESTNET_SCANNER_PROGRAM_ID);
    assert.equal(new PublicKey(TESTNET_VAULT_PROGRAM_ID).toBase58(), TESTNET_VAULT_PROGRAM_ID);
  });

  test("GraveYieldClient accepts cluster: 'testnet'", () => {
    const cluster: Cluster = "testnet";
    const client = new GraveYieldClient({
      connection: new Connection(TESTNET_RPC_URL, "confirmed"),
      cluster,
      graveScannerProgramId: new PublicKey(TESTNET_SCANNER_PROGRAM_ID),
      graveVaultProgramId: new PublicKey(TESTNET_VAULT_PROGRAM_ID),
    });

    assert.equal(client.cluster, "testnet");
    assert.equal(client.graveScannerProgramId.toBase58(), TESTNET_SCANNER_PROGRAM_ID);
    assert.equal(client.graveVaultProgramId.toBase58(), TESTNET_VAULT_PROGRAM_ID);
  });
});
