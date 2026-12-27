// SPDX-License-Identifier: Apache-2.0
//
// GraveYieldClient — the top-level entry point for SDK consumers.
//
// The client bundles every "operation" the salvor bot needs into a single
// object that carries the connection, cluster, both program IDs, and the
// cached ProtocolConfig snapshots (so the Charter ceiling is enforced
// on every priority-fee computation without re-fetching).
//
// Construction is intentionally explicit — pass a Solana `Connection`, the
// target cluster, and the on-chain program IDs. The client lazy-loads
// the ProtocolConfig accounts on first access (via `ensureConfigs`),
// re-fetches when explicitly asked, and refuses to submit transactions
// that would violate the on-chain Charter ceiling.
//
// Every top-level operation maps to one of the eight Phase-8 SDK
// functions in the handoff §4 list:
//
//   evaluatePool         — pure read; checks all six criteria
//   recordLaunchPrice    — tx: C2 precompile + record_launch_price
//   phase1               — tx: C1 precompile + evaluate_pool_phase_1
//   phase2               — tx: fresh C1 precompile + evaluate_pool_phase_2
//   snapshotLpHolders    — off-chain LP-holder snapshot + Merkle root
//   buildMerkleTree      — TS port of snapshotter/src/tree.rs
//   certifyAndSalvage    — bundle phase2 + salvage_pool
//   claimLpProceeds      — claim_lp_proceeds tx with proof
//
// All eight rely on the IDL-free pattern proven in
// `scripts/devnet/protocol_admin.mjs` (no Anchor CLI, no IDL JSON, no
// `anchor build` dependency). The instruction builders live in
// `./instructions.ts` and `./salvagePool.ts`; the priority-fee utilities
// in `./priorityFee.ts`; the attestation builders in
// `./lastSwapAttestation.ts` and `./launchPriceAttestation.ts`.

import {
  type Connection,
  type PublicKey,
  type TransactionInstruction,
  SystemProgram,
  ComputeBudgetProgram,
} from "@solana/web3.js";
import BN from "bn.js";

import type { Cluster, EligibilityResult, LpSnapshot, PriorityFeePolicy } from "./types.js";
import {
  eligibilityAnchorPda,
  eligibilityCertPda,
  launchPricePda,
  scannerProtocolConfigPda,
  vaultProtocolConfigPda,
} from "./pdas.js";
import {
  fetchScannerProtocolConfig,
  fetchVaultProtocolConfig,
  fetchEligibilityAnchor,
  fetchLaunchPrice,
  type ScannerProtocolConfig,
  type VaultProtocolConfig,
  SCANNER_PROTOCOL_CONFIG_DEFAULTS,
  VAULT_PROTOCOL_CONFIG_DEFAULTS,
} from "./accountDecoders.js";
import {
  fetchV4Pool,
  readVaultReserve,
  readLpMintSupply,
  quotePerBaseQ64x64,
} from "./raydiumV4.js";
import {
  assertM1Sourcing,
  assertM1SourcingForPool,
  type M1SourcingAccepted,
} from "./m1Sourcing.js";
import { snapshotLpHolders as snapshotLpHoldersImpl, type SnapshotResult } from "./snapshot.js";
import { SnapshotMerkleTree, type HolderEntry } from "./merkle.js";
import { shouldRejectFee, buildPriorityFeePolicy } from "./priorityFee.js";
import {
  buildEvaluatePoolPhase1Ix,
  buildEvaluatePoolPhase2Ix,
  buildRecordLaunchPriceIx,
  buildClaimLpProceedsIx,
} from "./instructions.js";
import { buildSalvagePoolIx } from "./salvagePool.js";
import { buildSnapshotEd25519VerifyInstruction } from "./snapshotAttestation.js";
import {
  buildAttestationMessage,
  buildEd25519VerifyInstruction,
  deriveLastSwapV4,
  type LastSwapDerivation,
} from "./lastSwapAttestation.js";
import {
  buildLaunchPriceMessage,
  buildLaunchPriceEd25519VerifyInstruction,
  type LaunchPriceDerivation,
} from "./launchPriceAttestation.js";

/**
 * NS-3 devnet program IDs — the assigned GraveYield devnet deployment
 * (DR-002, owner-generated owner-held keypairs). Deployment and on-chain
 * acceptance are PENDING (docs/DEVNET.md NS-3 record); the NS-2 deployment
 * (CuQZes…/Bd5smh…) is preserved as a legacy record in
 * docs/LEGACY_DEPLOYMENTS.md.
 */
export const DEVNET_SCANNER_PROGRAM_ID = "EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL";
export const DEVNET_VAULT_PROGRAM_ID = "7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya";

/**
 * Solana Testnet Scope A program IDs (DR-018 / P4.5.3, deployed & verified 2026-12-27).
 * Testnet Scope A record only: NOT Mainnet approval (OD-6 / KEYS-003).
 */
export const TESTNET_SCANNER_PROGRAM_ID = "HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG";
export const TESTNET_VAULT_PROGRAM_ID = "5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o";

export const CLUSTER_PROGRAM_IDS = {
  devnet: {
    scanner: DEVNET_SCANNER_PROGRAM_ID,
    vault: DEVNET_VAULT_PROGRAM_ID,
  },
  testnet: {
    scanner: TESTNET_SCANNER_PROGRAM_ID,
    vault: TESTNET_VAULT_PROGRAM_ID,
  },
} as const;

/** Result of `evaluatePool` — the criteria bitmap + per-criterion pass/fail + PDAs. */
export interface EvaluatePoolOutcome {
  poolAddress: PublicKey;
  ammProgramId: PublicKey;
  eligible: boolean;
  /** Per-criterion pass/fail in declaration order (C1..C6). */
  criteria: {
    c1Inactivity: boolean;
    c2PriceCollapse: boolean;
    c3MinTvl: boolean;
    c4LpNotBurned: boolean;
    c5NoLock: boolean;
    c6EpochConfirmed: boolean;
  };
  /** Human-readable names of failed criteria. */
  failedCriteria: string[];
  /** Set when a Phase 1 anchor already exists for this pool. */
  anchorPda: PublicKey;
  /** Set when a Phase 2 cert already exists (TTL may be expired — check `certPda`). */
  certPda: PublicKey;
  /** Set when a LaunchPrice record exists for this pool. */
  launchPricePda: PublicKey;
  /** Live pool snapshot — vaults, mints, reserves. */
  pool: {
    coinVault: PublicKey;
    pcVault: PublicKey;
    baseMint: PublicKey;
    quoteMint: PublicKey;
    lpMint: PublicKey;
    coinReserve: bigint;
    pcReserve: bigint;
    lpSupply: bigint;
  };
  /** LOCKER-002 warning if the UNCX marker PDA appears to be present (Phase 9). */
  uncxMarkerPresent: boolean;
}

/** Inputs to `recordLaunchPrice` — the operator signs `derivation` with the launch-price oracle. */
export interface RecordLaunchPriceInput {
  ammProgramId: PublicKey;
  poolAddress: PublicKey;
  /** The launch-price derivation (from `deriveLaunchPriceV4`). */
  derivation: LaunchPriceDerivation;
  /** Slot at which the indexer issued the attestation (caller chooses — typically the current slot). */
  issuedSlot: number;
  /** 64-byte Ed25519 signature over `buildLaunchPriceMessage(att)` with the launch-price oracle key. */
  signature: Uint8Array;
  /** Public key of the configured `launch_price_oracle`. */
  oraclePublicKey: PublicKey;
  /** Payer for the LaunchPrice PDA rent. */
  payer: PublicKey;
}

/** Inputs to `phase1` — the operator signs `derivation` with the activity oracle. */
export interface Phase1Input {
  ammProgramId: PublicKey;
  poolAddress: PublicKey;
  /** Last-swap derivation (from `deriveLastSwapV4`). NOTE: `buildPhase1Ix`
   *  reads `derivation.slot` as the attestation's `issuedSlot`, so it MUST
   *  be the exact slot paired with `slotHash` below — both from one
   *  SlotHashes sysvar snapshot (`fetchRecentSlotHash`, or
   *  `fetchSlotHash` for a specific slot). A slot manufactured by
   *  `getSlot()` arithmetic is not guaranteed to exist in the sysvar. */
  derivation: LastSwapDerivation;
  /** 32-byte SlotHashes sysvar hash for `derivation.slot` (from
   *  `fetchSlotHash` / `fetchRecentSlotHash`) — never
   *  `getBlock(slot).blockhash`, which is not the sysvar entry. */
  slotHash: Uint8Array;
  /** 64-byte Ed25519 signature over `buildAttestationMessage(att)` with the activity oracle key. */
  signature: Uint8Array;
  /** Public key of the configured `activity_oracle`. */
  oraclePublicKey: PublicKey;
  /** Writer (signer) paying for the EligibilityAnchor PDA. */
  writer: PublicKey;
  /** `remaining_accounts`: coin_vault, pc_vault, lp_mint, uncx_marker (+ locker accounts). */
  remainingAccounts?: import("@solana/web3.js").AccountMeta[];
  /** Transaction index of the scanner instruction (defaults to `1`). */
  scannerInstructionIndex?: number;
}

/** Inputs to `phase2` — same shape as `Phase1Input` but writes a cert (TTL = 1h). */
export interface Phase2Input extends Phase1Input {}

/** Inputs to `claimLpProceeds` — the LP holder supplies their proof from the snapshot artifact. */
export interface ClaimLpProceedsInput {
  poolAddress: PublicKey;
  lpHolder: PublicKey;
  /** LP token balance at snapshot for this holder. */
  lpBalanceAtSnapshot: number | bigint;
  /** Sorted-pair Merkle proof — `proofs[index]` from the snapshot. */
  merkleProof: ReadonlyArray<Uint8Array>;
}

/** A (precompile, certify, [snapshotPrecompile], salvage) instruction bundle. */
export interface CertifyAndSalvageIxs {
  precompileIx: TransactionInstruction;
  certifyIx: TransactionInstruction;
  snapshotPrecompileIx?: TransactionInstruction;
  salvageIx: TransactionInstruction;
}

/**
 * GraveYieldClient — the salvor bot's window into GraveYield.
 *
 * The client caches both ProtocolConfig snapshots after `ensureConfigs`
 * and uses them to enforce the Charter priority-fee ceiling on every
 * transaction (see `priorityFee.ts::shouldRejectFee`). Operators cannot
 * opt out: a transaction whose `compute_unit_price` would exceed the
 * on-chain ceiling is rejected with a clear error before it ever reaches
 * `sendAndConfirmTransaction`.
 */
export class GraveYieldClient {
  readonly connection: Connection;
  readonly cluster: Cluster;
  readonly graveScannerProgramId: PublicKey;
  readonly graveVaultProgramId: PublicKey;

  private scannerConfig: ScannerProtocolConfig | null = null;
  private vaultConfig: VaultProtocolConfig | null = null;

  constructor(opts: {
    connection: Connection;
    cluster: Cluster;
    graveScannerProgramId: PublicKey;
    graveVaultProgramId: PublicKey;
  }) {
    this.connection = opts.connection;
    this.cluster = opts.cluster;
    this.graveScannerProgramId = opts.graveScannerProgramId;
    this.graveVaultProgramId = opts.graveVaultProgramId;
  }

  /** Lazy-load both ProtocolConfig snapshots from the cluster. */
  async ensureConfigs(): Promise<{ scanner: ScannerProtocolConfig; vault: VaultProtocolConfig }> {
    if (!this.scannerConfig) {
      const cfg = await fetchScannerProtocolConfig(
        this.connection,
        scannerProtocolConfigPda(this.graveScannerProgramId),
      );
      if (!cfg) throw new Error("GraveScanner ProtocolConfig not initialized on this cluster");
      this.scannerConfig = cfg;
    }
    if (!this.vaultConfig) {
      const cfg = await fetchVaultProtocolConfig(
        this.connection,
        vaultProtocolConfigPda(this.graveVaultProgramId),
      );
      if (!cfg) throw new Error("GraveVault ProtocolConfig not initialized on this cluster");
      this.vaultConfig = cfg;
    }
    return { scanner: this.scannerConfig, vault: this.vaultConfig };
  }

  /** Force re-fetch both ProtocolConfig snapshots (e.g. after a multisig update). */
  async refreshConfigs(): Promise<{ scanner: ScannerProtocolConfig; vault: VaultProtocolConfig }> {
    this.scannerConfig = null;
    this.vaultConfig = null;
    return this.ensureConfigs();
  }

  /** Charter priority-fee ceiling (lamports per CU) — pinned by the on-chain ProtocolConfig. */
  async priorityFeeCeilingLamportsPerCu(): Promise<BN> {
    const { vault } = await this.ensureConfigs();
    return new BN(vault.maxPriorityFeeCeilingLamports.toString());
  }

  /**
   * Build a Charter-aware priority fee policy. The SDK refuses to
   * submit any transaction whose `compute_unit_price` would exceed the
   * on-chain ceiling — operators cannot opt out via SDK config.
   */
  async buildPriorityFeePolicy(opts: {
    expectedProfitLamports: BN;
    marginRatio?: number;
  }): Promise<PriorityFeePolicy> {
    const ceiling = await this.priorityFeeCeilingLamportsPerCu();
    // exactOptionalPropertyTypes-safe: only pass `marginRatio` when set.
    const args: {
      expectedProfitLamports: BN;
      protocolCeilingLamportsPerCu: BN;
      marginRatio?: number;
    } = {
      expectedProfitLamports: opts.expectedProfitLamports,
      protocolCeilingLamportsPerCu: ceiling,
    };
    if (opts.marginRatio !== undefined) {
      args.marginRatio = opts.marginRatio;
    }
    return buildPriorityFeePolicy(args);
  }

  /**
   * Charter guard — refuse to submit a transaction whose compute-unit
   * price exceeds either operational or protocol ceiling. Returns the
   * rejection reason or `null` if the fee is acceptable.
   */
  async charterGuard(opts: { feeLamportsPerCu: BN }): Promise<string | null> {
    const policy = await this.buildPriorityFeePolicy({
      expectedProfitLamports: opts.feeLamportsPerCu, // pass the same fee to keep the policy simple
      marginRatio: 1, // operational == ceiling effectively
    });
    if (shouldRejectFee(opts.feeLamportsPerCu, policy)) {
      return `Charter guard: compute_unit_price ${opts.feeLamportsPerCu.toString()} exceeds the on-chain ceiling ${policy.protocolCeilingLamportsPerCu.toString()}`;
    }
    return null;
  }

  // --------------------------------------------------------- evaluatePool
  //
  // Pure read. Walks the six derelict-pool criteria exactly the way the
  // on-chain `criteria::evaluate` does, returns a per-criterion pass/fail
  // plus the canonical PDA addresses. Useful for "would this pool pass
  // Phase 1 right now?" checks without spending SOL.

  async evaluatePool(
    poolAddress: PublicKey,
    opts?: {
      ammProgramId?: PublicKey;
      /**
       * D-01 M1 WSOL quote-side sourcing enforcement (GY-M1-ODR-001 §3).
       * DEFAULT TRUE — fail-closed: `evaluatePool` IS the production M1
       * candidate acceptance/evaluation path, so the sourcing predicate is
       * enforced here on the freshly fetched + decoded AmmInfo account
       * (never on caller-supplied metadata). A pool account that is
       * missing, non-Raydium, non-canonical, or whose decoded orientation
       * is not exactly (pc_mint == WSOL, coin_mint != WSOL) throws before
       * any criterion is evaluated — direct invocation cannot bypass the
       * guard. Set false ONLY for explicit non-M1 operation, which
       * restores the legacy either-orientation evaluation behavior.
       */
      m1SourcingEnforced?: boolean;
    },
  ): Promise<EvaluatePoolOutcome> {
    const ammProgramId =
      opts?.ammProgramId ?? (await this.connection.getAccountInfo(poolAddress))?.owner;
    if (!ammProgramId) {
      throw new Error(`pool ${poolAddress.toBase58()} not found — cannot determine AMM program ID`);
    }
    const { scanner } = await this.ensureConfigs();
    const pool = await fetchV4Pool(this.connection, poolAddress);

    // D-01 M1 sourcing guard at the production acceptance boundary. The
    // pool above came from `fetchV4Pool` (owner + canonical 752-byte
    // layout validated, coin_mint/pc_mint decoded at offsets 400/432) —
    // the decoded values are authoritative; candidate-supplied metadata
    // is never consulted. Fail-closed: assertM1Sourcing throws
    // M1SourcingError on any missing/ambiguous/mis-oriented input, so a
    // wrongly sourced candidate cannot be accepted, evaluated further,
    // queued, or submitted. M1 sourcing only — with the explicit non-M1
    // opt-out the settlement-adjacent orientation logic below (C2/C3
    // math) keeps its legacy either-orientation behavior.
    if (opts?.m1SourcingEnforced ?? true) {
      assertM1Sourcing(pool);
    }
    const coinReserve = await readVaultReserve(this.connection, pool.coinVault);
    const pcReserve = await readVaultReserve(this.connection, pool.pcVault);
    const lpSupply = await readLpMintSupply(this.connection, pool.lpMint);
    const launchPrice = await fetchLaunchPrice(
      this.connection,
      launchPricePda(this.graveScannerProgramId, ammProgramId, poolAddress),
    );

    // --- C1: inactivity via deriveLastSwapV4 ---
    // Correction 001 §1 contract: a returned value is a verified swap,
    // `null` is a DEFINITIVE no_swap_in_scan (complete scan, every
    // candidate provably not a swap — treated conservatively here as
    // before: C1 stays false), and INCOMPLETE evidence throws
    // LastSwapEvidenceIncompleteError, which fails C1 closed below.
    let c1Inactivity = false;
    try {
      const lastSwap = await deriveLastSwapV4(this.connection, ammProgramId, poolAddress);
      if (lastSwap) {
        const slot = await this.connection.getSlot();
        let block;
        try {
          block = await this.connection.getBlock(slot, { maxSupportedTransactionVersion: 1 });
        } catch (err) {
          if (!String(err).includes("version")) throw err;
          block = await this.connection.getBlock(slot, { maxSupportedTransactionVersion: 0 });
        }
        const now = Number(block?.blockTime ?? Math.floor(Date.now() / 1000));
        const elapsed = now - lastSwap.lastSwapUnixTs;
        c1Inactivity = elapsed >= Number(scanner.inactivitySeconds);
      }
    } catch {
      // Incomplete history (LastSwapEvidenceIncompleteError) or any RPC
      // failure must never pass C1 — the criterion stays false until the
      // evidence is complete.
      c1Inactivity = false;
    }

    // --- C2 & C3: canonical WSOL/memecoin orientation (P1.2) ---
    // On-chain `grave-scanner` normalizes both `coin=WSOL` and `pc=WSOL`
    // pools so `quote_reserve` is always WSOL lamports and spot price is
    // always `WSOL / memecoin`; non-WSOL / both-WSOL pairs fail closed.
    const { WSOL_MINT } = await import("./raydiumV4Constants.js");
    const coinIsWsol = pool.baseMint.equals(WSOL_MINT);
    const pcIsWsol = pool.quoteMint.equals(WSOL_MINT);
    const validWsolOrientation = coinIsWsol !== pcIsWsol;
    const memecoinReserve = coinIsWsol ? pcReserve : coinReserve;
    const wsolReserve = coinIsWsol ? coinReserve : pcReserve;

    let c2PriceCollapse = false;
    if (validWsolOrientation && launchPrice && launchPrice.launchPriceQ64x64 > 0n) {
      const launch = launchPrice.launchPriceQ64x64;
      const current = quotePerBaseQ64x64(memecoinReserve, wsolReserve);
      if (current < launch && launch > 0n) {
        const dropBps = Number(((launch - current) * 10_000n) / launch);
        c2PriceCollapse = dropBps >= scanner.priceCollapseBps;
      }
    }

    // --- C3: TVL ≥ minTvlLamports from WSOL vault balance ---
    const c3MinTvl = validWsolOrientation && wsolReserve >= scanner.minTvlLamports;

    // --- C4: LP not burned — supply > dust threshold ---
    const c4LpNotBurned = lpSupply > scanner.lpBurnDustThreshold;

    // --- C5: no LP locked — UNCX marker PDA absence (Phase 9: full evidence) ---
    // The SDK surfaces this as a flag. v1.0 of the SDK assumes no lock
    // unless the operator explicitly supplies locker evidence in
    // phase1/phase2 `remaining_accounts`. The on-chain adapter is the
    // authoritative check; the SDK warning is best-effort.
    const c5NoLock = true; // default-safe; Phase 9 indexer will produce the marker query.
    const uncxMarkerPresent = false;

    // --- C6: ≥2 consecutive epochs since Phase 1 anchor ---
    const anchor = await fetchEligibilityAnchor(
      this.connection,
      eligibilityAnchorPda(this.graveScannerProgramId, ammProgramId, poolAddress),
    );
    let c6EpochConfirmed = false;
    if (anchor) {
      const currentEpoch = await this.connection.getEpochInfo().then((e) => e.epoch);
      const elapsed = Number(currentEpoch) - Number(anchor.firstEligibleEpoch);
      c6EpochConfirmed = elapsed >= 2; // MIN_EPOCH_CONFIRMATION = 2
    }

    const failedCriteria: string[] = [];
    if (!c1Inactivity) failedCriteria.push("C1-inactivity");
    if (!c2PriceCollapse) failedCriteria.push("C2-price-collapse");
    if (!c3MinTvl) failedCriteria.push("C3-min-tvl");
    if (!c4LpNotBurned) failedCriteria.push("C4-lp-not-burned");
    if (!c5NoLock) failedCriteria.push("C5-no-lock");
    if (!c6EpochConfirmed) failedCriteria.push("C6-epoch-confirmed");

    return {
      poolAddress,
      ammProgramId,
      eligible: failedCriteria.length === 0,
      criteria: {
        c1Inactivity,
        c2PriceCollapse,
        c3MinTvl,
        c4LpNotBurned,
        c5NoLock,
        c6EpochConfirmed,
      },
      failedCriteria,
      anchorPda: eligibilityAnchorPda(this.graveScannerProgramId, ammProgramId, poolAddress),
      certPda: eligibilityCertPda(this.graveScannerProgramId, ammProgramId, poolAddress),
      launchPricePda: launchPricePda(this.graveScannerProgramId, ammProgramId, poolAddress),
      pool: {
        coinVault: pool.coinVault,
        pcVault: pool.pcVault,
        baseMint: pool.baseMint,
        quoteMint: pool.quoteMint,
        lpMint: pool.lpMint,
        coinReserve,
        pcReserve,
        lpSupply,
      },
      uncxMarkerPresent,
    };
  }

  // --------------------------------------------- assertM1CandidateSourcing
  //
  // D-01 M1 sourcing guard (GY-M1-ODR-001 §3) at the SDK candidate
  // acceptance boundary. Independently re-validates a pool from chain
  // state (owner + canonical 752-byte layout + exact WSOL quote-side
  // orientation) AFTER any earlier discovery/pre-filter decision, so a
  // wrongly sourced candidate cannot be accepted merely because it
  // passed an upstream filter.
  //
  // Fail-closed: missing accounts, non-Raydium owners, non-canonical
  // layouts and ambiguous orientations all throw (M1SourcingError for
  // orientation rejections). M1 sourcing only — this guard never touches
  // the settlement-adjacent orientation logic in `evaluatePool`.

  assertM1CandidateSourcing(poolAddress: PublicKey): Promise<M1SourcingAccepted> {
    return assertM1SourcingForPool(this.connection, poolAddress);
  }

  // --------------------------------------------------- recordLaunchPrice
  //
  // One transaction: ed25519 precompile (C2 attestation) + record_launch_price.

  buildRecordLaunchPriceIx(input: RecordLaunchPriceInput): {
    precompileIx: TransactionInstruction;
    recordIx: TransactionInstruction;
  } {
    const att = {
      ammProgramId: input.ammProgramId,
      poolAddress: input.poolAddress,
      baseMint: input.derivation.baseMint,
      quoteMint: input.derivation.quoteMint,
      firstSwapSlot: input.derivation.firstSwapSlot,
      firstSwapUnixTs: input.derivation.firstSwapUnixTs,
      launchPriceQ64x64: input.derivation.launchPriceQ64x64,
      issuedSlot: input.issuedSlot,
    };
    const msg = buildLaunchPriceMessage(att);
    const recordIx = buildRecordLaunchPriceIx({
      scannerProgramId: this.graveScannerProgramId,
      ammProgramId: input.ammProgramId,
      poolAddress: input.poolAddress,
      baseMint: att.baseMint,
      quoteMint: att.quoteMint,
      launchPriceQ64x64: att.launchPriceQ64x64,
      msg,
      payer: input.payer,
    });
    // The precompile must precede the record instruction in the same tx.
    // We use the same index convention as `lastSwapAttestation.ts`:
    // scannerInstructionIndex is the position of the record instruction
    // AFTER the precompile, so it's 1.
    const precompileIx = buildLaunchPriceEd25519VerifyInstruction({
      signature: input.signature,
      oraclePublicKey: input.oraclePublicKey,
      recordInstructionIndex: 1,
    });
    return { precompileIx, recordIx };
  }

  // --------------------------------------------------------------- phase1
  //
  // One transaction: ed25519 precompile (C1 attestation) + evaluate_pool_phase_1.

  buildPhase1Ix(input: Phase1Input): {
    precompileIx: TransactionInstruction;
    phase1Ix: TransactionInstruction;
  } {
    // The on-chain verifier resolves (issued_slot, slotHash) together from
    // the SlotHashes sysvar: the slot placed here must be exactly the slot
    // whose hash is in `input.slotHash` — one pair from one snapshot.
    const att = {
      ammProgramId: input.ammProgramId,
      poolAddress: input.poolAddress,
      lastSwapUnixTs: input.derivation.lastSwapUnixTs,
      issuedSlot: input.derivation.slot,
      slotHash: input.slotHash,
    };
    const msg = buildAttestationMessage(att);
    const phase1IxArgs: Parameters<typeof buildEvaluatePoolPhase1Ix>[0] = {
      scannerProgramId: this.graveScannerProgramId,
      ammProgramId: input.ammProgramId,
      poolAddress: input.poolAddress,
      msg,
      writer: input.writer,
    };
    if (input.remainingAccounts) phase1IxArgs.remainingAccounts = input.remainingAccounts;
    const phase1Ix = buildEvaluatePoolPhase1Ix(phase1IxArgs);
    const precompileIx = buildEd25519VerifyInstruction({
      signature: input.signature,
      oraclePublicKey: input.oraclePublicKey,
      message: msg,
      scannerInstructionIndex: input.scannerInstructionIndex ?? 1,
      messageAddressOffset: 72,
    });
    return { precompileIx, phase1Ix };
  }

  // --------------------------------------------------------------- phase2
  //
  // One transaction: fresh ed25519 precompile (C1 attestation) + evaluate_pool_phase_2.

  buildPhase2Ix(input: Phase2Input): {
    precompileIx: TransactionInstruction;
    phase2Ix: TransactionInstruction;
  } {
    const att = {
      ammProgramId: input.ammProgramId,
      poolAddress: input.poolAddress,
      lastSwapUnixTs: input.derivation.lastSwapUnixTs,
      issuedSlot: input.derivation.slot,
      slotHash: input.slotHash,
    };
    const msg = buildAttestationMessage(att);
    const phase2IxArgs: Parameters<typeof buildEvaluatePoolPhase2Ix>[0] = {
      scannerProgramId: this.graveScannerProgramId,
      ammProgramId: input.ammProgramId,
      poolAddress: input.poolAddress,
      msg,
      writer: input.writer,
    };
    if (input.remainingAccounts) phase2IxArgs.remainingAccounts = input.remainingAccounts;
    const phase2Ix = buildEvaluatePoolPhase2Ix(phase2IxArgs);
    const precompileIx = buildEd25519VerifyInstruction({
      signature: input.signature,
      oraclePublicKey: input.oraclePublicKey,
      message: msg,
      scannerInstructionIndex: input.scannerInstructionIndex ?? 1,
      messageAddressOffset: 72,
    });
    return { precompileIx, phase2Ix };
  }

  // ------------------------------------------------- snapshotLpHolders
  //
  // Off-chain snapshot + Merkle root — the input `salvage_pool` consumes.

  async snapshotLpHolders(
    poolAddress: PublicKey,
    opts?: { sinkExclusions?: ReadonlyArray<PublicKey> },
  ): Promise<SnapshotResult> {
    return snapshotLpHoldersImpl(this.connection, poolAddress, opts);
  }

  // -------------------------------------------------- buildMerkleTree
  //
  // Pure helper — wraps `SnapshotMerkleTree.fromEntries` so the salvor
  // doesn't have to import the tree class directly. Useful when the
  // snapshot was produced out-of-band (e.g. by the Phase 9 indexer).

  buildMerkleTree(holders: ReadonlyArray<HolderEntry>): SnapshotMerkleTree {
    return SnapshotMerkleTree.fromEntries(holders);
  }

  // -------------------------------------------------- certifyAndSalvage
  //
  // Bundle (precompileIx, phase2Ix, [snapshotPrecompileIx], salvageIx)
  // into a single transaction so the cert TTL (1h) cannot race landing.

  buildCertifyAndSalvageIxs(opts: {
    phase2: Phase2Input;
    salvage: import("./salvagePool.js").SalvagePoolIxInput;
    snapshotAttestation?: {
      signature: Uint8Array;
      oraclePublicKey: PublicKey;
      salvageInstructionIndex?: number;
    };
  }): CertifyAndSalvageIxs {
    const { precompileIx, phase2Ix } = this.buildPhase2Ix(opts.phase2);
    const salvageIx = buildSalvagePoolIx(opts.salvage);
    const out: CertifyAndSalvageIxs = { precompileIx, certifyIx: phase2Ix, salvageIx };
    if (opts.snapshotAttestation) {
      out.snapshotPrecompileIx = buildSnapshotEd25519VerifyInstruction({
        signature: opts.snapshotAttestation.signature,
        oraclePublicKey: opts.snapshotAttestation.oraclePublicKey,
        salvageInstructionIndex:
          opts.snapshotAttestation.salvageInstructionIndex ??
          (opts.phase2.scannerInstructionIndex ?? 1) + 2,
      });
    }
    return out;
  }

  // -------------------------------------------------- claimLpProceeds
  //
  // Build the `claim_lp_proceeds` instruction. Callable during pause.

  buildClaimLpProceedsIx(input: ClaimLpProceedsInput): TransactionInstruction {
    return buildClaimLpProceedsIx({
      vaultProgramId: this.graveVaultProgramId,
      poolAddress: input.poolAddress,
      lpHolder: input.lpHolder,
      lpBalanceAtSnapshot: input.lpBalanceAtSnapshot,
      merkleProof: input.merkleProof,
    });
  }

  // -------------------------------------------------- computeBudgetIxs
  //
  // Helpers to attach a compute-unit price + limit to a transaction in a
  // Charter-aware way. The Charter ceiling is enforced: if the
  // requested `lamportsPerCu` exceeds the on-chain `maxPriorityFeeCeilingLamports`,
  // the helper throws.

  async computeBudgetIxs(opts: {
    lamportsPerCu: BN;
    computeUnitLimit?: number;
  }): Promise<TransactionInstruction[]> {
    const rejection = await this.charterGuard({ feeLamportsPerCu: opts.lamportsPerCu });
    if (rejection) {
      throw new Error(rejection);
    }
    const out: TransactionInstruction[] = [];
    if (opts.computeUnitLimit !== undefined) {
      out.push(ComputeBudgetProgram.setComputeUnitLimit({ units: opts.computeUnitLimit }));
    }
    out.push(
      ComputeBudgetProgram.setComputeUnitPrice({
        microLamports: Number(opts.lamportsPerCu.toString()),
      }),
    );
    return out;
  }
}

// Re-export the snapshot types so consumers can import them from the client.
export type { LpSnapshot, EligibilityResult, PriorityFeePolicy };

// Default-export the canonical defaults so test consumers can assert
// against the devnet ProtocolConfig live values without re-deriving.
export { SCANNER_PROTOCOL_CONFIG_DEFAULTS, VAULT_PROTOCOL_CONFIG_DEFAULTS };
export { SystemProgram };
