# Pyth Data-Oracle Integration Specification (D5 Track B, Task C)

- **Record:** `GY-D5-TRACK-B-002` *(record-ID collision note: `docs/ops/d5-run-preparation/provider-independence-attestation-DRAFT.md:3`, merged later in PR #135, also carries `GY-D5-TRACK-B-002`; proposed disambiguation in [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md) retains `GY-D5-TRACK-B-002` for this C2/Pyth decision and proposes re-numbering the BL-02 draft to `GY-D5-TRACK-B-003` upon owner sign-off)*
- **Status:** **PARTIALLY RESOLVED (2026-12-08, `DR-004` / [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md))** — C2 direction **OWNER APPROVED** (`ORACLE-001` remains current with zero Pyth integration; Pyth approved as a planned Testnet-phase engineering workstream per [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md)); detailed Pyth technical role & parameters remain **OPEN** for Testnet design (`PYTH-OD-1`–`PYTH-OD-4`). **No Pyth integration exists in the current implementation, and none is implemented by this record.**
- **Owner selection:** Pyth is the owner's selected data-oracle provider and an approved Testnet-phase engineering workstream. This record establishes what that approval does and does NOT authorize.
- **Related:** `docs/technical-documentation.md` §2 ("Oracle distinction"), `docs/GraveScanner_GraveVault_CombinedTechnicalDocumentation_v4_0.pdf` §1.1 ("What Changed Since Version 3.0"), `docs/published/GraveYield_TechnicalDocumentation_v4_0.pdf` ("Oracle distinction"), `docs/PRE_MAINNET_CHECKLIST.md` (ORACLE-001/002/003), `docs/M1_EXECUTION_SPEC.md`, Roadmap v1.4

## 1. Verified implementation facts (source-backed)

Verified against the current default-branch code and governing docs (baseline:
`graveyield-protocol` `c02deda`):

1. **No protocol operation consumes Pyth data today.** A full-text inspection
   of the program, SDK, snapshotter, indexer, console, and site trees finds no
   Pyth program IDs, price-update accounts, feed identifiers, or client
   integrations. (All textual "pyth" hits in the tree are "Python" false
   positives.) The on-chain programs under `programs/` (`grave-scanner`,
   `grave-vault`) contain no Pyth account reads.
2. **Eligibility is on-chain and attestation-based.** The six criteria (C1–C6)
   are evaluated on-chain by GraveScanner. The external data inputs are:
   - **C1 (trading inactivity):** a 112-byte Ed25519 activity-oracle
     attestation, signature verified in-transaction via the `ed25519_program`
     precompile, with `issued_slot` re-anchored against the SlotHashes sysvar
     (≈512-slot replay window) — ORACLE-002, spec D8.
   - **C2 (price collapse from launch):** a 168-byte Ed25519
     launch-price-oracle attestation (init-once PDA per pool); the evaluator
     recomputes the current spot price from validated pool reserves and checks
     the stored mint pair — ORACLE-001, spec D9. No SlotHashes freshness window
     by design (the baseline is a historical fact; replay is structurally
     impossible).
3. **The legacy Pyth price-oracle design is superseded, not current.** The
   original Technical Documentation v3.0 (May 2026) described a Pyth-based
   price oracle — per the owner's review, legacy price/oracle functions in
   SOL/USD and base-asset USD terms. See §1.1 for the full reconciliation
   and the exact evidence basis for each statement.
4. **M1 boundary preserved.** The C1/C2 attestation identities, the
   G-12 → G-16 → G-17 transaction path, SlotHashes sysvar-pair validation,
   signing, freshness and replay protection are SEPARATE mechanisms from any
   price-data oracle. Nothing in a Pyth integration may remove, replace, or
   weaken them.

### 1.1 Legacy documentation reconciliation (normative)

This subsection reconciles the historical description of the price/oracle
functions with the current implementation, per the D5 Track B review. Each
statement is scoped to its evidence.

**What the legacy documentation specified.** Technical Documentation v3.0
(May 2026) described a Pyth-based price oracle for the price-collapse
criterion — in the owner's review wording, SOL/USD and base-asset USD
price/oracle functions feeding eligibility evaluation. Evidence basis and
limits: the v3.0 document itself is NOT committed in any of the five
repositories, so its exact wording is outside repository-verifiable evidence.
In-repository evidence of the legacy design consists of (a) the published
v4.0 document's "Oracle distinction" correction — "It does not currently use
Pyth as the price-collapse oracle described in the old technical document"
(`docs/technical-documentation.md` §2 and
`docs/published/GraveYield_TechnicalDocumentation_v4_0.pdf`) — and (b) the
combined GraveScanner/GraveVault v4.0 document's §1.1 "What Changed Since
Version 3.0", which records v3.0 as a design-time description superseded by
the shipped implementation. The SOL/USD and base-asset USD characterization
is recorded here from the owner's review statement, not quoted from a
committed v3.0 text.

**What the current implementation and current documentation specify.** The
shipped code contains no Pyth read anywhere (§1 item 1). All protocol price
computation is on-chain from pool state:

- **C2** fixes the launch price as the pool's own reserve ratio
  (Q64.64, base/quote mints byte-bound to the pool) immediately before its
  first successful swap, and evaluates collapse by recomputing the current
  spot price from validated reserves — no USD denomination, no external
  price feed.
- **C3** compares the RAW quote-side token amount against a configured raw
  floor; the documentation explicitly states it is NOT normalized to USD or
  any common decimal scale (it equals "0.5 SOL" only for a WSOL quote mint).
- No protocol operation consumes SOL/USD, base-asset USD, or any other
  external price series today.

**Price-oracle functions are NOT the C1/C2 attestation mechanisms.** These
must not be conflated:

- C1/C2 are evidence-AUTHENTICITY mechanisms: protocol-configured Ed25519
  signing identities (`ProtocolConfig.activity_oracle`,
  `ProtocolConfig.launch_price_oracle`), signature verification via the
  `ed25519_program` precompile, a freshness/replay window for C1
  (SlotHashes re-anchoring, ≈512 slots), and structural replay protection
  for C2 (init-once PDA; no freshness window by design because the baseline
  is a historical fact). The attestation keys sign protocol-DERIVED values;
  they are not external data feeds.
- A Pyth integration would be a different trust model entirely: an external
  DATA SOURCE (publisher-aggregated prices delivered through Wormhole-attested
  price-update accounts), with its own freshness and confidence mechanics.
  Adopting Pyth would add a data-feed dependency; it would not replace,
  modify, or weaken the C1/C2 attestation identity, signing, freshness, or
  replay-protection mechanisms, which are boundary-preserved (§4).

**Recorded state of the owner's decision (updated 2026-12-08, `DR-004` / [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md)).** The owner has
explicitly confirmed that `ORACLE-001` (first-swap Ed25519 attestation, `>= 9,900` bps)
remains the sole current C2 mechanism with **zero** Pyth dependency, and has approved
Pyth as a planned **Testnet-phase engineering workstream** ([`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md)).
The detailed Testnet technical role of Pyth (reference/comparison source, additional
validation source, or proposed future alternative) remains **OPEN** pending Testnet
design evaluation and separate owner approval (`PYTH-OD-1`–`PYTH-OD-4`). No feed,
freshness, confidence, or interface parameter is approved (§3 remains PROPOSED only).

## 2. Required Pyth investigation — answers from source

| # | Question | Answer |
|----|----|----|
| 1 | Which operations consume Pyth data? | **None.** No instruction in `grave-scanner` or `grave-vault` reads a Pyth account. |
| 2 | Which assets/pairs/price measurements would require Pyth? | **Undefined.** No approved requirement names an asset, pair, or measurement for Pyth. The only price computations in the protocol (C2 spot price from reserves; salvage conversion ceiling) are computed on-chain from pool state and explicitly require no oracle. |
| 3 | Which Pyth feed identifiers correspond? | **N/A — none can be derived.** Feed selection requires first deciding what Pyth would be consulted FOR (§3). Inventing feed IDs here would be fabrication. |
| 4 | Feed availability on the relevant cluster | **N/A until #2–#3 are answered.** |
| 5 | Account format / verification mechanism | **N/A today.** If adopted, the recommended interface is Pyth's on-chain price-update accounts verified through the Pyth receiver program (Wormhole-attested VAA signatures), NOT raw publisher-trust reads. PROPOSED only — see §3. |
| 6 | Receiver accounts / price-update accounts / other interface | No interface exists in the code. |
| 7 | How price data would be validated against the pool/asset | Undefined until a consumer exists. Any future integration must bind the Pyth feed to the pool's quote/base mints at the instruction level (echo binding, mirroring the C2 mint-pair check) — PROPOSED. |
| 8 | Confidence intervals, publish times, staleness | Not implemented; nothing to preserve. Policy below is PROPOSED. |
| 9 | Fail-closed behavior for bad oracle states | Not implemented. The protocol's existing general rule applies to any future oracle state: malformed accounts, missing feeds, stale data, and excessive confidence must ABORT the consuming instruction, never default or degrade — consistent with the fail-closed discipline across the codebase. PROPOSED for Pyth specifically. |
| 10 | Tests / local-fork evidence required | If adopted: negative tests for missing/malformed/stale/excess-confidence states, a positive test with a genuine Pyth price-update account fixture, and M1 local-fork evidence with REAL Mainnet Pyth account fixtures (per the cluster ruling: genuine Mainnet program fixtures on the local fork). PROPOSED. |

## 3. Freshness and confidence policy — PROPOSED, NOT APPROVED

**No approved maximum age, slot-based freshness threshold, confidence-interval
limit, or feed parameter exists anywhere in the governing requirements.**
Nothing was invented and nothing was implemented. If the owner adopts Pyth,
the following is a technically justified STARTING POINT for owner
consideration, labelled **PROPOSED** and explicitly NOT an owner-approved
protocol rule:

- **Staleness rules (separate from confidence & deviation):** reject a price
  update whose `publish_time` is older than a small wall-clock bound (**PROPOSED**
  starting point: `<= 60` seconds, aligned with [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) §2.2),
  whose `publish_time` is in the future (`> clock.unix_timestamp`), OR whose
  price is not available at the consuming transaction's slot context.
  Justification: eligibility evaluation is a slow process (C6 spans epochs)
  relative to which a sub-minute bound is conservative without being
  operationally brittle.
- **Confidence-interval limits (separate from staleness & deviation):** reject
  when `confidence / price` exceeds an owner-approved maximum uncertainty ratio
  (**PROPOSED** starting point: `1%–5%` / `100–500` bps, harmonized with
  [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) §2.2 — replacing the
  earlier unaligned `1–10%` placeholder; NOT approved), when `price <= 0`, or
  when confidence fails policy checks. Justification: a C2-adjacent
  determination must not rest on a price the oracle itself reports as
  low-confidence.
- **Price-deviation / cross-source disagreement thresholds (separate from
  confidence & staleness):** divergence between Pyth-derived prices and on-chain
  pool reserve spot price / `ORACLE-001` evidence must be governed by an
  independent tolerance (**PROPOSED / TBD** pending empirical Testnet
  observation under `PYTH-OD-3`, never conflated with Pyth's internal
  confidence interval).
- **Feed binding:** the feed's exponent, mint binding, and echo fields must be
  validated in-transaction; unsupported feeds/networks fail closed.
- **Failure semantics:** missing feed, malformed account, unavailable update,
  excessive confidence, or stale price ⇒ the consuming instruction FAILS with
  a typed error. No fallback price source, no cached price, no default.

Each of these values requires an explicit owner decision and, if approved, a
spec amendment — they must never be introduced silently as if approved.

## 4. Implementation boundary (unchanged by the Pyth selection)

The owner's selection of Pyth does NOT authorize changes to any of the
following, all of which remain exactly as approved:

- Eligibility thresholds (C1–C6 defaults and bounds).
- Approved C1/C2 attestation semantics, keys, and verification paths.
- Holder entitlements, claim calculations, distribution rules.
- The exact 40/40/20 allocation.
- Salvor LP-holder treatment.
- Critical settlement atomicity.
- The D5 acceptance gates (§5).

## 5. D5 gate impact

None. This record changes no code, no workflow, and no gate. D5 remains
**implementation merged / operational acceptance pending**. If a Pyth
integration is later approved, it must be assessed against all nine D5 gates
(an oracle read adds a new external dependency to whatever operation consumes
it, and its failure modes must join the fail-closed demonstration matrix).

## 6. Narrowed open technical decisions (deferred to Testnet phase)

*Updated 2026-12-08 (`DR-004` / [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md)): the C2 methodology decision is **CLOSED / APPROVED** (`ORACLE-001` remains current; Pyth does not replace `ORACLE-001` today; Pyth is established as a planned Testnet-phase engineering workstream). The remaining open technical decisions below are tracked in [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) and do not reopen the approved C2 decision:*

1. **Architectural role (`PYTH-OD-1`):** Select whether Pyth in the Testnet phase
   serves as (a) a reference/comparison source alongside `ORACLE-001`, (b) an
   additional validation source, or (c) a proposed future alternative (which
   would require a separate specification amendment).
2. **Target assets & feeds (`PYTH-OD-2`):** Which feed IDs, on which cluster,
   bound to which mints (unanswerable until `PYTH-OD-1` is decided).
3. **Policy parameters (`PYTH-OD-3`):** Freshness bound, confidence limit,
   outlier/disagreement tolerance, and exponent handling (§3 values remain
   PROPOSED starting points only).
4. **Interface (`PYTH-OD-4`):** On-chain **Pyth Core** (`PriceUpdateV2`,
   listed on Solana Mainnet & Devnet only) vs. on-chain **Pyth Pro**
   (per-transaction signed updates via `pyth-lazer-solana-contract`, listed on
   Solana Mainnet, Devnet & Testnet) vs. **off-chain Hermes/Benchmarks**.
5. **Historical v3.0 errata:** The legacy v3.0 Pyth statement is explicitly
   reconciled and labeled **HISTORICAL / SUPERSEDED** in
   [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md) and
   [`../technical-documentation.md`](../technical-documentation.md) §2.
