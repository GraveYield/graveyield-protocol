// SPDX-License-Identifier: Apache-2.0
//
// GraveScanner v2 — off-chain indexer (Phase 9 + Q-05 canonical C1 wiring).
//
// The on-chain GraveScanner program is the authority on eligibility for any
// specific pool. The off-chain indexer's job is the wide funnel: enumerate
// every Raydium V4 pool, compute a cheap pre-filter for the six derelict
// criteria, score the survivors, queue them by priority, and submit the
// top N to the on-chain GraveScanner Phase 1. Under Q-05 / D-09
// (GY-M1-SPEC-001 §3, §7.3), canonical C1 attestations come from
// `grave-indexer` via `CanonicalC1EvidenceProvider`.

export * from "./scanner.js";
export {
  preFilterPool,
  CRITERION_INACTIVITY,
  CRITERION_PRICE_COLLAPSE,
  CRITERION_MIN_TVL,
  CRITERION_LP_NOT_BURNED,
  CRITERION_NO_LOCK,
  CRITERION_EPOCH_CONFIRMED,
  ALL_CRITERIA_MASK,
} from "./eligibility.js";
export type { PreFilterThresholds } from "./eligibility.js";
export * from "./types.js";
export * from "./config.js";
export * from "./canonicalC1.js";
export * from "./sources/raydiumV4.js";
export * from "./activity.js";
export * from "./reserves.js";
export * from "./metadata.js";
export * from "./scoring.js";
export * from "./queue.js";
export * from "./submit.js";
export * from "./tracking.js";

import { Connection, PublicKey } from "@solana/web3.js";
import { evaluateM1Sourcing } from "@graveyield/sdk";
import { FileSystemCanonicalC1Provider } from "./canonicalC1.js";
import { loadConfig, type IndexerConfig } from "./config.js";
import { RaydiumV4Source } from "./sources/raydiumV4.js";
import { ActivityIndexer } from "./activity.js";
import { readReserves } from "./reserves.js";
import { readTokenMetadata } from "./metadata.js";
import { preFilterPool, type PreFilterThresholds } from "./eligibility.js";
import { scoreCandidate } from "./scoring.js";
import { CandidateQueue } from "./queue.js";
import { submitCandidate } from "./submit.js";
import { trackSubmission } from "./tracking.js";
import type { Candidate, SubmissionResult } from "./types.js";
import type { ScannerOptions } from "./scanner.js";

/**
 * GraveScannerV2 — the main indexer loop.
 *
 * Construction takes the `ScannerOptions` (connection, sources, thresholds).
 * Call `start()` to run the loop forever (or `runOnce()` for a single cycle).
 */
export class GraveScannerV2 {
  private readonly opts: ScannerOptions;
  private readonly activityIndexer: ActivityIndexer;
  private readonly queue: CandidateQueue;
  private running = false;

  constructor(opts: ScannerOptions) {
    this.opts = opts;
    this.activityIndexer = new ActivityIndexer();
    // The queue is the single candidate-ingestion choke point: with M1
    // sourcing enforced (default) it screens every candidate's
    // discovery-record mint metadata against the D-01 WSOL quote-side
    // predicate, so no alternate discovery/pre-filter path can bypass
    // the metadata filter. Screening only — the authoritative on-chain
    // verification happens in the submission gate (submit.ts).
    this.queue = new CandidateQueue({ m1SourcingEnforced: opts.m1SourcingEnforced ?? true });
  }

  /**
   * Run a single scan cycle. Discovers pools, indexes activity, reads
   * reserves + metadata, pre-filters, scores, queues, and submits the
   * top N candidates. Returns the submission results.
   */
  async runOnce(): Promise<SubmissionResult[]> {
    const thresholds: PreFilterThresholds = this.opts.thresholds ?? {
      inactivitySeconds: 7_776_000n,
      priceCollapseBps: 9_900,
      minTvlLamports: 500_000_000n,
      lpBurnDustThreshold: 1_000n,
    };

    const results: SubmissionResult[] = [];
    // D-01 M1 sourcing enforcement (GY-M1-ODR-001 §3): default ON for the
    // M1 milestone.
    const m1Enforced = this.opts.m1SourcingEnforced ?? true;

    for (const source of this.opts.sources) {
      let discoveredCount = 0;
      let candidateCount = 0;
      let m1SourcingRejected = 0;

      for await (const pool of source.enumeratePools(this.opts.connection)) {
        discoveredCount++;

        if (m1Enforced) {
          const verdict = evaluateM1Sourcing(pool.pool);
          if (!verdict.accepted) {
            m1SourcingRejected++;
            console.log(
              `[m1-sourcing] rejected ${pool.poolAddress.toBase58()} (${verdict.reason}) — ${verdict.detail}`,
            );
            continue;
          }
        }

        // 2. Index activity (cached).
        const activity = await this.activityIndexer.indexActivity(this.opts.connection, pool, {
          scanLimit: this.opts.signatureScanLimit ?? 1000,
        });

        // 3. Read reserves + TVL.
        const reserves = await readReserves(this.opts.connection, pool);
        if (!reserves) continue; // account missing or no WSOL side

        // 4. Read token metadata.
        const metadata = await readTokenMetadata(this.opts.connection, pool);
        if (!metadata) continue; // mint missing or uninitialized

        // 5. Pre-filter (6 criteria).
        const preFilter = preFilterPool(activity, reserves, metadata, thresholds);
        if (!preFilter.passed) continue;

        // 6. Score the candidate.
        const candidate: Candidate = {
          poolAddress: pool.poolAddress,
          ammProgramId: source.programId,
          discovery: pool,
          activity,
          reserves,
          metadata,
          preFilter,
        };
        const scored = scoreCandidate(candidate, {
          inactivitySeconds: thresholds.inactivitySeconds,
          minTvlLamports: thresholds.minTvlLamports,
          priceCollapseBps: thresholds.priceCollapseBps,
        });

        // 7. Enqueue.
        this.queue.enqueue(scored);
        candidateCount++;
      }

      console.log(
        `[${source.name}] discovered ${discoveredCount} pools, ${m1SourcingRejected} m1-sourcing-rejected, ${candidateCount} passed pre-filter, queue size ${this.queue.size()}`,
      );
    }

    // 8. Drain the top N candidates and submit.
    const maxSubmit = this.opts.maxCandidatesPerCycle ?? 5;
    const top = this.queue.drain(maxSubmit);
    const allowLegacyLocal = this.opts.allowLegacyLocalC1Signing === true;
    for (const scored of top) {
      const submitOpts: Parameters<typeof submitCandidate>[3] = {};
      if (this.opts.writerKeypair) submitOpts.writer = this.opts.writerKeypair;
      if (this.opts.canonicalC1Provider) {
        submitOpts.canonicalC1Provider = this.opts.canonicalC1Provider;
      }
      if (this.opts.expectedActivityOraclePublicKey) {
        submitOpts.expectedOraclePublicKey = this.opts.expectedActivityOraclePublicKey;
      }
      if (this.opts.oracleKeypair) submitOpts.oracleKeypair = this.opts.oracleKeypair;

      const result = await submitCandidate(
        this.opts.connection,
        {
          rpcUrl: this.opts.connection.rpcEndpoint,
          cluster: this.opts.cluster ?? "devnet",
          scannerProgramId: this.opts.scannerProgramId,
          vaultProgramId: this.opts.vaultProgramId,
          allowLegacyLocalC1Signing: allowLegacyLocal,
          activityOracleSecretKey: allowLegacyLocal
            ? (this.opts.oracleKeypair?.secretKey ?? null)
            : null,
          activityOraclePublicKey:
            this.opts.expectedActivityOraclePublicKey ??
            this.opts.oracleKeypair?.publicKey ??
            PublicKey_default(),
          minTvlLamports: thresholds.minTvlLamports,
          inactivitySeconds: thresholds.inactivitySeconds,
          priceCollapseBps: thresholds.priceCollapseBps,
          lpBurnDustThreshold: thresholds.lpBurnDustThreshold,
          maxCandidatesPerCycle: maxSubmit,
          pollIntervalMs: this.opts.intervalMs ?? 300_000,
          maxPoolsPerScan: this.opts.maxPoolsPerScan ?? 1000,
          signatureScanLimit: this.opts.signatureScanLimit ?? 1000,
          m1SourcingEnforced: m1Enforced,
        },
        scored.candidate,
        submitOpts,
      );
      results.push(result);

      console.log(
        `[submit] ${scored.candidate.poolAddress.toBase58()} score=${scored.score.toFixed(2)} status=${result.status}${result.signature ? ` sig=${result.signature.slice(0, 16)}...` : ""}${result.error ? ` err=${result.error}` : ""}`,
      );

      // 9. Track the submission.
      if (result.status === "confirmed" || result.status === "submitted") {
        const tracking = await trackSubmission(
          this.opts.connection,
          this.opts.scannerProgramId,
          scored.candidate.poolAddress,
        );

        console.log(
          `[track] ${scored.candidate.poolAddress.toBase58()} status=${tracking.status}` +
            `${tracking.anchorFirstEligibleEpoch ? ` epoch=${tracking.anchorFirstEligibleEpoch}` : ""}` +
            `${tracking.certExpiresAt ? ` cert_expires=${tracking.certExpiresAt}` : ""}`,
        );
      }
    }

    return results;
  }

  /**
   * Start the scan loop. Re-scans every `intervalMs` milliseconds until
   * `stop()` is called.
   */
  async start(): Promise<void> {
    this.running = true;
    const intervalMs = this.opts.intervalMs ?? 300_000;

    console.log(`graveyield-indexer: starting scan loop (interval ${intervalMs}ms)`);

    while (this.running) {
      try {
        await this.runOnce();
      } catch (err) {
        console.error("scan cycle failed:", err);
      }
      await sleep(intervalMs);
    }
  }

  /** Stop the scan loop (after the current cycle completes). */
  stop(): void {
    this.running = false;
  }

  /** Current queue size (for observability). */
  queueSize(): number {
    return this.queue.size();
  }
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/** Default PublicKey placeholder (for discovery-only mode without an oracle key). */
function PublicKey_default(): import("@solana/web3.js").PublicKey {
  return new PublicKey("11111111111111111111111111111111");
}

/**
 * Build a GraveScannerV2 from the environment-driven `IndexerConfig`.
 * This is the convenience constructor for the CLI entry point.
 */
export function buildScanner(config: IndexerConfig): GraveScannerV2 {
  const connection = new Connection(config.rpcUrl, "confirmed");
  const source = new RaydiumV4Source({ maxPools: config.maxPoolsPerScan });
  const scannerOpts: ScannerOptions = {
    connection,
    sources: [source],
    cluster: config.cluster,
    intervalMs: config.pollIntervalMs,
    maxCandidatesPerCycle: config.maxCandidatesPerCycle,
    maxPoolsPerScan: config.maxPoolsPerScan,
    signatureScanLimit: config.signatureScanLimit,
    scannerProgramId: config.scannerProgramId,
    vaultProgramId: config.vaultProgramId,
    allowLegacyLocalC1Signing: config.allowLegacyLocalC1Signing ?? false,
    expectedActivityOraclePublicKey: config.activityOraclePublicKey,
    // D-01 M1 sourcing: default enforced (config may disable explicitly
    // for non-M1 operation via M1_SOURCING_ENFORCED=false).
    m1SourcingEnforced: config.m1SourcingEnforced ?? true,
    thresholds: {
      inactivitySeconds: config.inactivitySeconds,
      priceCollapseBps: config.priceCollapseBps,
      minTvlLamports: config.minTvlLamports,
      lpBurnDustThreshold: config.lpBurnDustThreshold,
    },
  };
  if (config.canonicalC1EvidenceDir) {
    scannerOpts.canonicalC1Provider = new FileSystemCanonicalC1Provider(
      config.canonicalC1EvidenceDir,
    );
  }
  return new GraveScannerV2(scannerOpts);
}

async function main(): Promise<void> {
  const config = loadConfig();

  let safeRpc = "[REDACTED_URL]";
  try {
    safeRpc = new URL(config.rpcUrl).origin;
  } catch {
    safeRpc = "[REDACTED_URL]";
  }
  console.log(
    `graveyield-indexer: cluster=${config.cluster} rpc=${safeRpc} scanner=${config.scannerProgramId.toBase58()}`,
  );
  if (config.canonicalC1EvidenceDir) {
    console.log(`  Q-05 canonical C1 evidence dir=${config.canonicalC1EvidenceDir}`);
  } else if (!config.activityOracleSecretKey) {
    console.log(
      "  running in discovery-only mode (no CANONICAL_C1_EVIDENCE_DIR set; local C1 signing disabled by Q-05)",
    );
  }

  const scanner = buildScanner(config);
  await scanner.start();
}

if (import.meta.url === `file://${process.argv[1]}`) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
