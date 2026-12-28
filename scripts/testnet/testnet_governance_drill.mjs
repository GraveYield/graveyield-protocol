#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
//
// testnet_governance_drill.mjs — Roadmap v2.2 P4.5.6 live Solana Testnet
// governance, 72-hour DR-015 timelock oracle rotation, treasury rent-floor,
// emergency pause, and 2-step authority transfer drill.
//
// Modes:
//   --phase status          (Category B-RO, read-only; requires TN-D-1)
//   --phase queue           (Category B-SC; immediate drills + queue 72h DR-015 rotation)
//   --phase execute         (Category B-SC; execute queued 72h DR-015 rotation after ETA)
//   --phase authority-drill (Category B-SC; 2-step propose/cancel or round-trip authority drill)
//
// Safety:
//   - Pinned to Solana Testnet genesis hash (`4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`).
//   - Refuses Mainnet/Devnet URLs, NS-3 Devnet keys, and unauthorized execution.
//   - Never writes private keys to disk or stdout.

import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../sdk/package.json", import.meta.url));
const { Connection, Keypair, PublicKey, SystemProgram, Transaction } = require("@solana/web3.js");
import {
  buildScannerAcceptAuthorityIx,
  buildScannerCancelAuthorityTransferIx,
  buildScannerCancelConfigUpdateIx,
  buildScannerEmergencyPauseIx,
  buildScannerExecuteConfigUpdateIx,
  buildScannerProposeAuthorityIx,
  buildScannerQueueConfigUpdateIx,
  buildVaultAcceptAuthorityIx,
  buildVaultCancelAuthorityTransferIx,
  buildVaultCancelConfigUpdateIx,
  buildVaultEmergencyPauseIx,
  buildVaultExecuteConfigUpdateIx,
  buildVaultProposeAuthorityIx,
  buildVaultQueueConfigUpdateIx,
  buildWithdrawProtocolTreasuryIx,
  decodeScannerProtocolConfig,
  decodeVaultProtocolConfig,
  protocolTreasuryPda,
  scannerPendingConfigUpdatePda,
  scannerProtocolConfigPda,
  vaultPendingConfigUpdatePda,
  vaultProtocolConfigPda,
} from "../../sdk/dist/index.js";
import {
  TestnetGuardError,
  assertDistinctTestnetIdentities,
  assertNonDevnetPayer,
  assertTestnetAuthorization,
  assertTestnetGenesisHash,
  assertTestnetRpcUrl,
} from "./cluster_guard.mjs";
import { TESTNET_IDENTITIES, TESTNET_RPC_URL } from "./testnet_identities.mjs";

export const PENDING_CONFIG_HEADER_MIN_BYTES = 56;
export const TREASURY_DRILL_TOPUP_LAMPORTS = 10_000n;

/**
 * Decode the fixed 56-byte header shared by both `grave_scanner` and
 * `grave_vault` `PendingConfigUpdate` accounts:
 *   - bytes 0..8:  Anchor discriminator
 *   - bytes 8..40: proposer (`Pubkey`)
 *   - bytes 40..48: queued_at (`i64` LE Unix timestamp)
 *   - bytes 48..56: eta (`i64` LE Unix timestamp)
 */
export function decodePendingConfigUpdateHeader(data) {
  const bytes = data instanceof Uint8Array ? data : Uint8Array.from(data);
  if (bytes.length < PENDING_CONFIG_HEADER_MIN_BYTES) {
    throw new TestnetGuardError(
      "INVALID_PENDING_CONFIG_DATA",
      `PendingConfigUpdate account too short: ${bytes.length} < ${PENDING_CONFIG_HEADER_MIN_BYTES} bytes.`,
    );
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const proposer = new PublicKey(bytes.subarray(8, 40)).toBase58();
  const queuedAt = view.getBigInt64(40, true);
  const eta = view.getBigInt64(48, true);
  return {
    proposer,
    queuedAt: Number(queuedAt),
    eta: Number(eta),
    queuedAtIso: new Date(Number(queuedAt) * 1000).toISOString(),
    etaIso: new Date(Number(eta) * 1000).toISOString(),
  };
}

/**
 * Pure offline transaction plan builder for `--phase queue` (unit-tested in Category A).
 */
export function buildGovernanceDrillPhaseQueuePlan({ identities, authorityPubkey }) {
  const ids = assertDistinctTestnetIdentities(identities);
  const authority = assertNonDevnetPayer(authorityPubkey);
  if (authority.toBase58() !== ids.governanceAuthority.toBase58()) {
    throw new TestnetGuardError(
      "AUTHORITY_MISMATCH",
      `Signer ${authority.toBase58()} does not match governanceAuthority ${ids.governanceAuthority.toBase58()}.`,
    );
  }

  return {
    identities: ids,
    pauseOnScannerIx: buildScannerEmergencyPauseIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
      paused: true,
    }),
    pauseOffScannerIx: buildScannerEmergencyPauseIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
      paused: false,
    }),
    pauseOnVaultIx: buildVaultEmergencyPauseIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
      paused: true,
    }),
    pauseOffVaultIx: buildVaultEmergencyPauseIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
      paused: false,
    }),
    treasuryTopupIx: SystemProgram.transfer({
      fromPubkey: authority,
      toPubkey: protocolTreasuryPda(ids.vaultProgramId),
      lamports: Number(TREASURY_DRILL_TOPUP_LAMPORTS),
    }),
    treasuryWithdrawDrillIx: buildWithdrawProtocolTreasuryIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
      destination: authority,
      amountLamports: TREASURY_DRILL_TOPUP_LAMPORTS,
    }),
    scannerQueueRotationIx: buildScannerQueueConfigUpdateIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
      params: {
        activityOracle: ids.activityOracle,
        launchPriceOracle: ids.launchPriceOracle,
      },
    }),
    scannerCancelIx: buildScannerCancelConfigUpdateIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
    }),
    vaultQueueRotationIx: buildVaultQueueConfigUpdateIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
      params: {
        snapshotOracle: ids.snapshotOracle,
      },
    }),
    vaultCancelIx: buildVaultCancelConfigUpdateIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
    }),
  };
}

/**
 * Pure offline transaction plan builder for `--phase execute` (unit-tested in Category A).
 */
export function buildGovernanceDrillPhaseExecutePlan({ identities, authorityPubkey }) {
  const ids = assertDistinctTestnetIdentities(identities);
  const authority = assertNonDevnetPayer(authorityPubkey);
  if (authority.toBase58() !== ids.governanceAuthority.toBase58()) {
    throw new TestnetGuardError(
      "AUTHORITY_MISMATCH",
      `Signer ${authority.toBase58()} does not match governanceAuthority ${ids.governanceAuthority.toBase58()}.`,
    );
  }
  return {
    identities: ids,
    scannerExecuteIx: buildScannerExecuteConfigUpdateIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
    }),
    vaultExecuteIx: buildVaultExecuteConfigUpdateIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
    }),
  };
}

/**
 * Pure offline transaction plan builder for `--phase authority-drill` (unit-tested in Category A).
 */
export function buildAuthorityTransferDrillPlan({ identities, authorityPubkey, candidatePubkey }) {
  const ids = assertDistinctTestnetIdentities(identities);
  const authority = assertNonDevnetPayer(authorityPubkey);
  const candidate = assertNonDevnetPayer(candidatePubkey);
  if (authority.toBase58() !== ids.governanceAuthority.toBase58()) {
    throw new TestnetGuardError(
      "AUTHORITY_MISMATCH",
      `Signer ${authority.toBase58()} does not match governanceAuthority ${ids.governanceAuthority.toBase58()}.`,
    );
  }
  if (candidate.toBase58() === authority.toBase58()) {
    throw new TestnetGuardError(
      "CANDIDATE_EQUALS_AUTHORITY",
      "Candidate authority must differ from current governanceAuthority.",
    );
  }
  return {
    identities: ids,
    scannerProposeIx: buildScannerProposeAuthorityIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
      newAuthority: candidate,
    }),
    scannerCancelIx: buildScannerCancelAuthorityTransferIx({
      scannerProgramId: ids.scannerProgramId,
      authority,
    }),
    scannerAcceptIx: buildScannerAcceptAuthorityIx({
      scannerProgramId: ids.scannerProgramId,
      pendingAuthority: candidate,
    }),
    scannerRestoreProposeIx: buildScannerProposeAuthorityIx({
      scannerProgramId: ids.scannerProgramId,
      authority: candidate,
      newAuthority: authority,
    }),
    scannerRestoreAcceptIx: buildScannerAcceptAuthorityIx({
      scannerProgramId: ids.scannerProgramId,
      pendingAuthority: authority,
    }),
    vaultProposeIx: buildVaultProposeAuthorityIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
      newAuthority: candidate,
    }),
    vaultCancelIx: buildVaultCancelAuthorityTransferIx({
      vaultProgramId: ids.vaultProgramId,
      authority,
    }),
    vaultAcceptIx: buildVaultAcceptAuthorityIx({
      vaultProgramId: ids.vaultProgramId,
      pendingAuthority: candidate,
    }),
    vaultRestoreProposeIx: buildVaultProposeAuthorityIx({
      vaultProgramId: ids.vaultProgramId,
      authority: candidate,
      newAuthority: authority,
    }),
    vaultRestoreAcceptIx: buildVaultAcceptAuthorityIx({
      vaultProgramId: ids.vaultProgramId,
      pendingAuthority: authority,
    }),
  };
}

async function loadKeypair(keypairPath) {
  if (!keypairPath) {
    throw new TestnetGuardError(
      "MISSING_KEYPAIR_PATH",
      "Governance keypair path is required (set GY_TESTNET_GOVERNANCE_KEYPAIR or --keypair).",
    );
  }
  const secret = JSON.parse(fs.readFileSync(keypairPath, "utf8"));
  if (
    !Array.isArray(secret) ||
    secret.length !== 64 ||
    !secret.every((b) => Number.isInteger(b) && b >= 0 && b <= 255)
  ) {
    throw new TestnetGuardError(
      "INVALID_KEYPAIR_FILE",
      "Keypair JSON must be a 64-byte array of integers in [0, 255].",
    );
  }
  return await Keypair.fromSecretKey(Uint8Array.from(secret));
}

async function sendAndConfirm(conn, ixOrIxs, signers, feePayer) {
  const ixs = Array.isArray(ixOrIxs) ? ixOrIxs : [ixOrIxs];
  const tx = new Transaction().add(...ixs);
  const { blockhash, lastValidBlockHeight } = await conn.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = feePayer.publicKey;
  await tx.sign(...signers);
  const sig = await conn.sendRawTransaction(await tx.serialize(), { skipPreflight: false });
  await conn.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
  return sig;
}

async function simulateExpectFailure(conn, ix, signers, feePayer, label) {
  const tx = new Transaction().add(ix);
  const { blockhash } = await conn.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = feePayer.publicKey;
  await tx.sign(...signers);
  const sim = await conn.simulateTransaction(tx);
  if (!sim.value.err) {
    throw new Error(`Expected simulated rejection for ${label}, but simulation succeeded!`);
  }
  return { rejected: true, err: sim.value.err };
}

export async function runTestnetGovernanceStatus({
  rpcUrl = TESTNET_RPC_URL,
  identities = TESTNET_IDENTITIES,
  env = process.env,
  allowLoopback = false,
}) {
  assertTestnetAuthorization({ mode: "B-RO", env });
  const verifiedUrl = assertTestnetRpcUrl(rpcUrl, { allowLoopback });
  const ids = assertDistinctTestnetIdentities(identities);

  const conn = new Connection(verifiedUrl, "confirmed");
  const genesisHash = await conn.getGenesisHash();
  assertTestnetGenesisHash(genesisHash);

  const rawSlot = await conn.getSlot("confirmed");
  const slot = Number(rawSlot);
  const rawBlockTime = await conn.getBlockTime(rawSlot);
  const blockTime = rawBlockTime !== null ? Number(rawBlockTime) : Math.floor(Date.now() / 1000);
  const minRent = BigInt(await conn.getMinimumBalanceForRentExemption(0));

  const scannerCfgPda = scannerProtocolConfigPda(ids.scannerProgramId);
  const vaultCfgPda = vaultProtocolConfigPda(ids.vaultProgramId);
  const scannerPendingPda = scannerPendingConfigUpdatePda(ids.scannerProgramId);
  const vaultPendingPda = vaultPendingConfigUpdatePda(ids.vaultProgramId);
  const treasuryPda = protocolTreasuryPda(ids.vaultProgramId);

  const [scannerCfgInfo, vaultCfgInfo, scannerPendingInfo, vaultPendingInfo, treasuryInfo] =
    await conn.getMultipleAccountsInfo(
      [scannerCfgPda, vaultCfgPda, scannerPendingPda, vaultPendingPda, treasuryPda],
      "confirmed",
    );

  const scannerCfg = scannerCfgInfo ? decodeScannerProtocolConfig(scannerCfgInfo.data) : null;
  const vaultCfg = vaultCfgInfo ? decodeVaultProtocolConfig(vaultCfgInfo.data) : null;
  const scannerPending = scannerPendingInfo
    ? decodePendingConfigUpdateHeader(scannerPendingInfo.data)
    : null;
  const vaultPending = vaultPendingInfo
    ? decodePendingConfigUpdateHeader(vaultPendingInfo.data)
    : null;

  const describePending = (p) => {
    if (!p) return null;
    const remainingSec = Math.max(0, p.eta - blockTime);
    return {
      ...p,
      remainingSec,
      readyToExecute: blockTime >= p.eta,
    };
  };

  return {
    status: "OK",
    phase: "status",
    environment: "solana-testnet",
    genesisHash,
    slot,
    clusterTimeUnix: blockTime,
    clusterTimeIso: new Date(blockTime * 1000).toISOString(),
    treasury: {
      pda: treasuryPda.toBase58(),
      lamports: treasuryInfo ? String(treasuryInfo.lamports) : "0",
      minRentExemptLamports: String(minRent),
      meetsRentFloor: treasuryInfo ? BigInt(treasuryInfo.lamports) >= minRent : false,
    },
    scanner: {
      programId: ids.scannerProgramId.toBase58(),
      authority: scannerCfg?.authority.toBase58() ?? null,
      paused: scannerCfg?.paused ?? null,
      activityOracle: scannerCfg?.activityOracle.toBase58() ?? null,
      launchPriceOracle: scannerCfg?.launchPriceOracle.toBase58() ?? null,
      oraclesRotated:
        scannerCfg !== null &&
        scannerCfg.activityOracle.toBase58() === ids.activityOracle.toBase58() &&
        scannerCfg.launchPriceOracle.toBase58() === ids.launchPriceOracle.toBase58(),
      pendingUpdate: describePending(scannerPending),
    },
    vault: {
      programId: ids.vaultProgramId.toBase58(),
      authority: vaultCfg?.authority.toBase58() ?? null,
      paused: vaultCfg?.emergencyPaused ?? null,
      snapshotOracle: vaultCfg?.snapshotOracle.toBase58() ?? null,
      oraclesRotated:
        vaultCfg !== null && vaultCfg.snapshotOracle.toBase58() === ids.snapshotOracle.toBase58(),
      pendingUpdate: describePending(vaultPending),
    },
  };
}

export async function runTestnetGovernanceDrill({
  phase,
  rpcUrl = TESTNET_RPC_URL,
  identities = TESTNET_IDENTITIES,
  governanceKeypairPath,
  candidateKeypairPath,
  dryRun = false,
  confirmedBsc = false,
  roundTrip = false,
  env = process.env,
  allowLoopback = false,
}) {
  if (phase === "status") {
    return runTestnetGovernanceStatus({ rpcUrl, identities, env, allowLoopback });
  }
  if (phase !== "queue" && phase !== "execute" && phase !== "authority-drill") {
    throw new TestnetGuardError(
      "INVALID_PHASE",
      `Unsupported --phase "${phase}". Expected: status | queue | execute | authority-drill.`,
    );
  }

  assertTestnetAuthorization({ mode: "B-SC", env });
  const verifiedUrl = assertTestnetRpcUrl(rpcUrl, { allowLoopback });
  if (!dryRun && !confirmedBsc) {
    throw new TestnetGuardError(
      "MISSING_CONFIRM_FLAG",
      "Pass --confirm-testnet-bsc to submit state-changing Testnet transactions (or --dry-run).",
    );
  }

  const authority = await loadKeypair(governanceKeypairPath);

  if (dryRun) {
    if (phase === "queue") {
      buildGovernanceDrillPhaseQueuePlan({ identities, authorityPubkey: authority.publicKey });
    } else if (phase === "execute") {
      buildGovernanceDrillPhaseExecutePlan({ identities, authorityPubkey: authority.publicKey });
    } else {
      const candidate = candidateKeypairPath
        ? await loadKeypair(candidateKeypairPath)
        : await Keypair.generate();
      buildAuthorityTransferDrillPlan({
        identities,
        authorityPubkey: authority.publicKey,
        candidatePubkey: candidate.publicKey,
      });
    }
    return {
      status: "DRY_RUN_READY",
      phase,
      category: "B-SC",
      environment: "solana-testnet",
      rpcUrl: verifiedUrl,
      authority: authority.publicKey.toBase58(),
    };
  }

  const conn = new Connection(verifiedUrl, "confirmed");
  const genesisHash = await conn.getGenesisHash();
  assertTestnetGenesisHash(genesisHash);

  if (phase === "queue") {
    const plan = buildGovernanceDrillPhaseQueuePlan({
      identities,
      authorityPubkey: authority.publicKey,
    });
    const ids = plan.identities;
    const signatures = {};

    // 1. Live emergency_pause ON -> verify on-chain -> OFF -> verify on-chain
    signatures.scannerPauseOn = await sendAndConfirm(
      conn,
      plan.pauseOnScannerIx,
      [authority],
      authority,
    );
    signatures.vaultPauseOn = await sendAndConfirm(
      conn,
      plan.pauseOnVaultIx,
      [authority],
      authority,
    );
    const [scannerPausedInfo, vaultPausedInfo] = await conn.getMultipleAccountsInfo(
      [scannerProtocolConfigPda(ids.scannerProgramId), vaultProtocolConfigPda(ids.vaultProgramId)],
      "confirmed",
    );
    if (
      !scannerPausedInfo ||
      !vaultPausedInfo ||
      !decodeScannerProtocolConfig(scannerPausedInfo.data).paused ||
      !decodeVaultProtocolConfig(vaultPausedInfo.data).emergencyPaused
    ) {
      throw new Error("On-chain pause readback failed: expected paused === true on both programs.");
    }
    signatures.scannerPauseOff = await sendAndConfirm(
      conn,
      plan.pauseOffScannerIx,
      [authority],
      authority,
    );
    signatures.vaultPauseOff = await sendAndConfirm(
      conn,
      plan.pauseOffVaultIx,
      [authority],
      authority,
    );
    const [scannerUnpausedInfo, vaultUnpausedInfo] = await conn.getMultipleAccountsInfo(
      [scannerProtocolConfigPda(ids.scannerProgramId), vaultProtocolConfigPda(ids.vaultProgramId)],
      "confirmed",
    );
    if (
      !scannerUnpausedInfo ||
      !vaultUnpausedInfo ||
      decodeScannerProtocolConfig(scannerUnpausedInfo.data).paused ||
      decodeVaultProtocolConfig(vaultUnpausedInfo.data).emergencyPaused
    ) {
      throw new Error(
        "On-chain unpause readback failed: expected paused === false on both programs.",
      );
    }

    // 2. Unauthorized intruder rejection (simulated, zero state change)
    const intruder = await Keypair.generate();
    const intruderScanner = await simulateExpectFailure(
      conn,
      buildScannerEmergencyPauseIx({
        scannerProgramId: ids.scannerProgramId,
        authority: intruder.publicKey,
        paused: true,
      }),
      [authority, intruder],
      authority,
      "intruder scanner emergency_pause",
    );
    const intruderVault = await simulateExpectFailure(
      conn,
      buildVaultEmergencyPauseIx({
        vaultProgramId: ids.vaultProgramId,
        authority: intruder.publicKey,
        paused: true,
      }),
      [authority, intruder],
      authority,
      "intruder vault emergency_pause",
    );

    // 3. Treasury rent-floor & withdrawal drill
    const minRent = BigInt(await conn.getMinimumBalanceForRentExemption(0));
    signatures.treasuryTopup = await sendAndConfirm(
      conn,
      plan.treasuryTopupIx,
      [authority],
      authority,
    );
    signatures.treasuryWithdraw = await sendAndConfirm(
      conn,
      plan.treasuryWithdrawDrillIx,
      [authority],
      authority,
    );
    const treasuryAfterWithdraw = await conn.getAccountInfo(
      protocolTreasuryPda(ids.vaultProgramId),
      "confirmed",
    );
    const currentTreasuryLamports = BigInt(treasuryAfterWithdraw?.lamports ?? 0);
    const overWithdrawLamports =
      currentTreasuryLamports >= minRent ? currentTreasuryLamports - minRent + 1n : 1n;
    const overWithdrawRejected = await simulateExpectFailure(
      conn,
      buildWithdrawProtocolTreasuryIx({
        vaultProgramId: ids.vaultProgramId,
        authority: authority.publicKey,
        destination: authority.publicKey,
        amountLamports: overWithdrawLamports,
      }),
      [authority],
      authority,
      "treasury over-withdraw below rent floor",
    );

    // 4. Cancel-timelock drill (queue -> cancel -> confirm PDA closed)
    signatures.scannerDrillQueue = await sendAndConfirm(
      conn,
      plan.scannerQueueRotationIx,
      [authority],
      authority,
    );
    signatures.scannerDrillCancel = await sendAndConfirm(
      conn,
      plan.scannerCancelIx,
      [authority],
      authority,
    );
    signatures.vaultDrillQueue = await sendAndConfirm(
      conn,
      plan.vaultQueueRotationIx,
      [authority],
      authority,
    );
    signatures.vaultDrillCancel = await sendAndConfirm(
      conn,
      plan.vaultCancelIx,
      [authority],
      authority,
    );
    const [scannerAfterCancel, vaultAfterCancel] = await conn.getMultipleAccountsInfo(
      [
        scannerPendingConfigUpdatePda(ids.scannerProgramId),
        vaultPendingConfigUpdatePda(ids.vaultProgramId),
      ],
      "confirmed",
    );
    if (scannerAfterCancel !== null || vaultAfterCancel !== null) {
      throw new Error("Cancel-timelock drill failed: PendingConfigUpdate PDA still exists.");
    }

    // 5. Real 72-hour DR-015 oracle rotation queue (remains active until --phase execute)
    signatures.scannerQueueFinal = await sendAndConfirm(
      conn,
      plan.scannerQueueRotationIx,
      [authority],
      authority,
    );
    signatures.vaultQueueFinal = await sendAndConfirm(
      conn,
      plan.vaultQueueRotationIx,
      [authority],
      authority,
    );

    const postStatus = await runTestnetGovernanceStatus({ rpcUrl, identities, env, allowLoopback });
    return {
      status: "QUEUED_72H_DR015",
      phase: "queue",
      genesisHash,
      minRentExemptLamports: String(minRent),
      signatures,
      negativeChecks: {
        intruderScannerRejected: intruderScanner.rejected,
        intruderVaultRejected: intruderVault.rejected,
        treasuryOverWithdrawRejected: overWithdrawRejected.rejected,
      },
      postStatus,
    };
  }

  if (phase === "execute") {
    const preStatus = await runTestnetGovernanceStatus({ rpcUrl, identities, env, allowLoopback });
    const sp = preStatus.scanner.pendingUpdate;
    const vp = preStatus.vault.pendingUpdate;
    if (!sp || !vp) {
      throw new TestnetGuardError(
        "NO_PENDING_UPDATE",
        "Both scanner and vault PendingConfigUpdate PDAs must be queued before --phase execute.",
      );
    }
    if (!sp.readyToExecute || !vp.readyToExecute) {
      const waitSec = Math.max(sp.remainingSec, vp.remainingSec);
      throw new TestnetGuardError(
        "TIMELOCK_NOT_ELAPSED",
        `72h DR-015 timelock has not elapsed yet (${waitSec}s remaining; scanner ETA ${sp.etaIso}, vault ETA ${vp.etaIso}).`,
      );
    }
    const plan = buildGovernanceDrillPhaseExecutePlan({
      identities,
      authorityPubkey: authority.publicKey,
    });
    const scannerExecuteSig = await sendAndConfirm(
      conn,
      plan.scannerExecuteIx,
      [authority],
      authority,
    );
    const vaultExecuteSig = await sendAndConfirm(conn, plan.vaultExecuteIx, [authority], authority);
    const postStatus = await runTestnetGovernanceStatus({ rpcUrl, identities, env, allowLoopback });
    if (!postStatus.scanner.oraclesRotated || !postStatus.vault.oraclesRotated) {
      throw new Error("Post-execute verification failed: oracle slots do not match TN-D-4 keys.");
    }
    return {
      status: "EXECUTED_ORACLES_ROTATED",
      phase: "execute",
      genesisHash,
      signatures: { scannerExecuteSig, vaultExecuteSig },
      postStatus,
    };
  }

  // phase === "authority-drill"
  const candidate = candidateKeypairPath
    ? await loadKeypair(candidateKeypairPath)
    : await Keypair.generate();
  const plan = buildAuthorityTransferDrillPlan({
    identities,
    authorityPubkey: authority.publicKey,
    candidatePubkey: candidate.publicKey,
  });
  const signatures = {};
  signatures.scannerPropose = await sendAndConfirm(
    conn,
    plan.scannerProposeIx,
    [authority],
    authority,
  );
  signatures.vaultPropose = await sendAndConfirm(conn, plan.vaultProposeIx, [authority], authority);

  if (roundTrip) {
    signatures.scannerAccept = await sendAndConfirm(
      conn,
      plan.scannerAcceptIx,
      [authority, candidate],
      authority,
    );
    signatures.vaultAccept = await sendAndConfirm(
      conn,
      plan.vaultAcceptIx,
      [authority, candidate],
      authority,
    );
    signatures.scannerRestorePropose = await sendAndConfirm(
      conn,
      plan.scannerRestoreProposeIx,
      [authority, candidate],
      authority,
    );
    signatures.vaultRestorePropose = await sendAndConfirm(
      conn,
      plan.vaultRestoreProposeIx,
      [authority, candidate],
      authority,
    );
    signatures.scannerRestoreAccept = await sendAndConfirm(
      conn,
      plan.scannerRestoreAcceptIx,
      [authority],
      authority,
    );
    signatures.vaultRestoreAccept = await sendAndConfirm(
      conn,
      plan.vaultRestoreAcceptIx,
      [authority],
      authority,
    );
  } else {
    signatures.scannerCancel = await sendAndConfirm(
      conn,
      plan.scannerCancelIx,
      [authority],
      authority,
    );
    signatures.vaultCancel = await sendAndConfirm(conn, plan.vaultCancelIx, [authority], authority);
  }

  const postStatus = await runTestnetGovernanceStatus({ rpcUrl, identities, env, allowLoopback });
  return {
    status: roundTrip ? "AUTHORITY_ROUND_TRIP_VERIFIED" : "AUTHORITY_PROPOSE_CANCEL_VERIFIED",
    phase: "authority-drill",
    genesisHash,
    candidatePubkey: candidate.publicKey.toBase58(),
    signatures,
    postStatus,
  };
}

function parseCliArgs(argv) {
  const out = {
    phase: "status",
    dryRun: false,
    confirmedBsc: false,
    roundTrip: false,
    keypair: process.env.GY_TESTNET_GOVERNANCE_KEYPAIR || "",
    candidateKeypair: process.env.GY_TESTNET_CANDIDATE_KEYPAIR || "",
    rpcUrl: process.env.GY_TESTNET_RPC_URL || TESTNET_RPC_URL,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--phase" && argv[i + 1]) out.phase = argv[++i];
    else if (arg === "--dry-run") out.dryRun = true;
    else if (arg === "--confirm-testnet-bsc") out.confirmedBsc = true;
    else if (arg === "--round-trip") out.roundTrip = true;
    else if (arg === "--keypair" && argv[i + 1]) out.keypair = argv[++i];
    else if (arg === "--candidate-keypair" && argv[i + 1]) out.candidateKeypair = argv[++i];
    else if (arg === "--rpc-url" && argv[i + 1]) out.rpcUrl = argv[++i];
  }
  return out;
}

const isMain = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (isMain) {
  const cli = parseCliArgs(process.argv.slice(2));
  runTestnetGovernanceDrill({
    phase: cli.phase,
    rpcUrl: cli.rpcUrl,
    governanceKeypairPath: cli.keypair,
    candidateKeypairPath: cli.candidateKeypair || undefined,
    dryRun: cli.dryRun,
    confirmedBsc: cli.confirmedBsc,
    roundTrip: cli.roundTrip,
  })
    .then((res) =>
      console.log(JSON.stringify(res, (_, v) => (typeof v === "bigint" ? v.toString() : v), 2)),
    )
    .catch((err) => {
      console.error("TESTNET GOVERNANCE DRILL FAILED:", err);
      process.exit(1);
    });
}
