// SPDX-License-Identifier: Apache-2.0
//
// testnet_identities.mjs — Canonical Solana Testnet Scope A public identities
// and RPC endpoint locked by Owner Decision DR-018 (P4.5.2 / OD-5B;
// docs/decisions/GY-TN-SCOPE-A-AUTH-001.md).
//
// PUBLIC KEYS ONLY. All 7 private keypairs are freshly generated and held
// strictly by the protocol owner outside git (TN-D-4).

export const TESTNET_RPC_URL = "https://api.testnet.solana.com";

export const TESTNET_IDENTITIES = Object.freeze({
  deployer: "6pjjhuDBd1SrWSHtqW9gNnzyaYYmDLaq9UivQuqzuU6T",
  scannerProgramId: "HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG",
  vaultProgramId: "5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o",
  governanceAuthority: "8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW",
  activityOracle: "EqAY39BwnaiXW5VaFVYusF61nMctkGrpDL8McfpsaPK3",
  launchPriceOracle: "5tx2FsKa43frKYow267TUzkD99KKBuSGmYHWsxyC4ziH",
  snapshotOracle: "BeZZXzomHbk4N8Hdig2ibRwXfXHggkTq4SunfJHYyRGu",
});
