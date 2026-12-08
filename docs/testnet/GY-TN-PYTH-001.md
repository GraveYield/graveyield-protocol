# GY-TN-PYTH-001 — Pyth Network Testnet Integration Design & Validation Plan

- **Document ID:** `GY-TN-PYTH-001`
- **Version:** `1.0.0`
- **Date:** 2026-12-08 (UTC+8)
- **Status:** **DESIGN & VALIDATION PLAN (Category A Only — Not Implementation or Deployment Authorization)**
- **Decision Basis:** [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md) (`DR-004` in [`../DECISIONS.md`](../DECISIONS.md)); `TN-D-6 = Option 2` (D5-first sequencing)
- **Companion Records:** [`../ops/pyth-oracle-integration.md`](../ops/pyth-oracle-integration.md), [`GY-TN-READINESS-001.md`](GY-TN-READINESS-001.md), [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md)

> **Binding Boundary:** `ORACLE-001` (168-byte Ed25519 first-swap launch-price
> attestation) remains the sole current Criterion 2 (C2) mechanism. The current
> implementation has **zero** Pyth dependency. This plan defines the approved
> Testnet-phase engineering workstream for evaluating Pyth without modifying
> current C2 behavior, without introducing a production dependency, and without
> authorizing any public Testnet RPC call, deployment, or transaction.

---

## 1. Purpose and Relationship to ORACLE-001 (Workstream B1)

### 1.1 Why Pyth Is Introduced in the Testnet Phase
- The protocol owner has selected Pyth Network as the protocol's data-oracle
  provider (`GY-D5-TRACK-B-001`) and approved Pyth as a planned Testnet-phase
  engineering workstream (`GY-D5-TRACK-B-002`).
- Introducing Pyth in a bounded Testnet engineering phase allows GraveYield to
  evaluate external oracle data availability, confidence-interval behavior,
  freshness constraints, and failure modes empirically before any decision is
  made on whether Pyth should participate in future protocol versions.

### 1.2 Relationship to ORACLE-001
- **Current authority unchanged:** `ORACLE-001` (`record_launch_price`,
  168-byte Ed25519 attestation signed by `ProtocolConfig.launch_price_oracle`,
  recomputing current spot price from validated Raydium V4 reserves, requiring
  `>= 9,900` bps decline) remains the **only** current C2 mechanism.
- **No silent replacement:** Nothing in this Testnet workstream replaces,
  weakens, or bypasses `ORACLE-001`, `ORACLE-002` (C1 activity attestation),
  or the `C1`–`C6` thresholds. Any change to the on-chain C2 mechanism requires
  a separate owner-approved specification decision and a formal revision of
  [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md).

### 1.3 Open Architectural Alternatives (Owner Decision `PYTH-OD-1` Required)
The final architectural role of Pyth is **explicitly OPEN** and must not be
pre-decided without Testnet technical evidence and a separate owner decision:

| Alternative | Role Description | On-Chain C2 Impact | Key Trade-Offs |
|---|---|---|---|
| **Option A — Reference / Comparison Source (Off-Chain or Shadow)** | Pyth prices are fetched/logged alongside `ORACLE-001` for diagnostic comparison, monitoring, or quote-asset USD valuation (e.g., SOL/USD) without gating on-chain C2. | None (ORACLE-001 unchanged). | Lowest blast radius; works even when derelict memecoins lack Pyth feeds; preserves full ORACLE-001 determinism. |
| **Option B — Additional Validation Source (Cross-Check)** | Pyth acts as a secondary sanity/corroboration check for pools where a supported feed exists (e.g., verifying quote-side reference or flagging severe oracle-vs-reserve divergence). | Additive gate only if separately specified & approved; requires explicit missing-feed policy. | Adds defense-in-depth for covered assets, but introduces an external availability/coverage dependency that must fail closed or define explicit scope. |
| **Option C — Proposed Future Alternative to ORACLE-001** | Pyth replaces or supersedes part of the ORACLE-001 C2 price path in a future protocol version. | Breaking specification change; requires separate owner spec amendment. | Structurally constrained by long-tail memecoin feed coverage and historical first-swap baseline availability (§2.1, §2.2.10). |

---

## 2. Technical Design Requirements (Workstream B2)

This section strictly separates **Researched Facts** (cited from official Pyth
documentation) from **Proposed GraveYield Design Requirements** (requiring
future owner sign-off under `PYTH-OD-1` through `PYTH-OD-4`). No feed IDs,
account layouts, program addresses, or trust assumptions are invented.

### 2.1 Researched Technical Facts (Official Pyth Documentation)
Official Pyth documentation distinguishes three separate integration surfaces
that are **not** interchangeable (different contracts, SDKs, and feed-ID
formats):

1. **Pyth Core & Pyth Core Compatible (`PriceUpdateV2` / Solana Receiver):**
   - Verifies signed price updates and **stores prices on-chain** in
     `PriceUpdateV2` (ephemeral price-update accounts or persistent price-feed
     accounts) so consuming Solana programs can read them via
     `pyth-solana-receiver-sdk` (`Account<'info, PriceUpdateV2>`, enforcing
     Receiver program ownership, `VerificationLevel`, and
     `get_price_no_older_than(&Clock::get()?, maximum_age, &feed_id)`).
   - Uses **32-byte hexadecimal** feed IDs. Pyth Core was upgraded in place on
     2026-08-26 to use the Pyth Pro router backend while preserving the
     `PriceUpdateV2` interface ("Pyth Core" and "Pyth Core Compatible").
   - **Solana cluster availability (official docs):** Pyth's Contract Addresses
     page lists **Pyth Core** and **Pyth Core Compatible** on **Solana Mainnet
     and Solana Devnet only** — they are **not** listed as deployed on Solana
     Testnet.
   - Sources: [Use Prices on Blockchains](https://docs.pyth.network/pro/use-prices-on-blockchain),
     [Contract Addresses](https://docs.pyth.network/pro/contract-addresses),
     [How the Upgraded Pyth Core Works](https://docs.pyth.network/price-feeds/core/upgrade/how-it-works),
     [Use Prices on Solana and SVM Chains](https://docs.pyth.network/pro/use-prices-on-blockchain/solana),
     [pyth-solana-receiver-sdk](https://lib.rs/crates/pyth-solana-receiver-sdk).
2. **Pyth Pro Signed Updates (formerly Pyth Lazer):**
   - Carries a **signed price update inside each transaction** and verifies it
     on the spot without storing prices on-chain. Consumed in SVM smart
     contracts via the Pyth Lazer SDK (`pyth-lazer-solana-contract`) and
     fetched off-chain via Pyth Pro WebSocket/REST APIs.
   - Uses **numeric** feed IDs (incompatible with Pyth Core 32-byte hex IDs and
     `PriceUpdateV2` accounts).
   - **Solana cluster availability (official docs):** Pyth's Contract Addresses
     page lists the Pyth Pro program on **Solana Mainnet, Solana Devnet, and
     Solana Testnet** (live executable status on Solana Testnet remains
     `UNVERIFIED` until an authorized `Category B-RO` check).
   - Sources: [Use Prices on Blockchains](https://docs.pyth.network/pro/use-prices-on-blockchain),
     [Contract Addresses](https://docs.pyth.network/pro/contract-addresses),
     [Consume Data on Solana and Fogo](https://docs.pyth.network/price-feeds/pro/integrate-as-consumer/svm).
3. **Off-Chain Hermes & Benchmarks APIs:**
   - **Hermes** serves real-time signed pull updates for **Pyth Core**
     (32-byte hex feed IDs) for off-chain consumption or posting to Solana
     `PriceUpdateV2` accounts.
   - **Benchmarks** serves historical **Pyth Core** market data for listed
     feeds over intervals when those feeds were actively published (distinct
     from Pyth Pro's own REST/WebSocket/History endpoints).
   - Sources: [API Instances and Providers](https://docs.pyth.network/price-feeds/core/api-instances-and-providers),
     [Pyth Benchmarks](https://www.pyth.network/blog/introducing-the-pyth-benchmarks).
4. **Fixed-Point Representation & Confidence Intervals:**
   - Pyth publishes prices in fixed-point form (`price * 10^expo`) with a
     confidence interval using the **same** exponent (`conf * 10^expo`),
     measuring publisher estimation uncertainty across venues. Integrators must
     enforce both freshness/staleness and confidence-interval bounds rather
     than consuming bare prices.
   - Sources: [Best Practices](https://docs.pyth.network/pro/best-practices),
     [Pyth Primer: Confidence Intervals](https://www.pyth.network/blog/pyth-primer-dont-be-pretty-confident-be-pyth-confident).

### 2.2 Proposed GraveYield Design Requirements (PROPOSED — NOT APPROVED)

| # | Design Dimension | Proposed Requirement / Technical Assessment | Open Decision / Constraint |
|---|---|---|---|
| 1 | **Product & feed selection** | Never use the deprecated legacy push oracle (`pyth-sdk-solana`). Explicitly choose between (a) **Pyth Core** (`PriceUpdateV2` / Hermes, 32-byte hex feed IDs — listed on Solana Mainnet & Devnet only), (b) **Pyth Pro** (per-transaction signed updates via `pyth-lazer-solana-contract`, numeric feed IDs — listed on Solana Mainnet, Devnet & Testnet), or (c) **off-chain Hermes/Benchmarks** only. Do **not** invent deployment addresses or feed IDs; pin verified identifiers from official Pyth registries only after `PYTH-OD-2` and `PYTH-OD-4`. | `PYTH-OD-2`, `PYTH-OD-4` |
| 2 | **Asset & quote-pair coverage** | Distinguish **quote/base-asset feeds** (e.g., SOL/USD, USDC/USD, which have broad Pyth coverage) from **long-tail derelict memecoin feeds** (most abandoned Raydium V4 memecoins have **no** Pyth feed). Design must explicitly handle missing token feeds without fabricating prices. | `PYTH-OD-1`, `PYTH-OD-2` |
| 3 | **Staleness rules (separate policy parameter)** | Enforce an explicit `maximum_age` wall-clock freshness bound (**PROPOSED** starting point: `<= 60` seconds for live evaluation, aligned across this plan and `docs/ops/pyth-oracle-integration.md` §3) and reject future timestamps (`publish_time > clock.unix_timestamp`). Never accept unbounded or cached stale prices. | `PYTH-OD-3` |
| 4 | **Confidence-interval limits (separate policy parameter)** | Measures Pyth's own publisher-uncertainty band (`conf / price`), strictly separate from cross-source price deviation (#7) and staleness (#3). Require `price > 0`, valid `conf` per policy, and reject when `conf / price` exceeds an owner-approved maximum ratio (**PROPOSED** starting point: `1%–5%` / `100–500` bps, harmonized with `docs/ops/pyth-oracle-integration.md` §3; NOT approved). High-uncertainty oracle quotes must fail closed. | `PYTH-OD-3` |
| 5 | **Price scaling, decimals & raw-unit conversion** | Convert Pyth `(price: i64, conf: u64, expo: i32)` into GraveYield's `Q64.64` (`u128`) or explicit rational representation using checked integer arithmetic (`u128` / `i128`, no floating-point on-chain). Reject negative/zero prices, unsupported exponent ranges, and any intermediate overflow (`MathOverflow` fail-closed). | `PYTH-OD-3` |
| 6 | **Signer, receiver, verification & trust boundaries** | Verification depends on `PYTH-OD-4`: (a) **Pyth Core (`PriceUpdateV2`):** verify account ownership by the pinned Pyth Solana Receiver program (`Account<'info, PriceUpdateV2>`), require `VerificationLevel::Full` unless separately approved, and bind the 32-byte hex feed ID to validated pool mints; (b) **Pyth Pro:** verify signed transaction updates via `pyth-lazer-solana-contract` against the pinned Pyth Pro program and numeric feed ID. Trust boundary: Pyth Pro router quorum / Wormhole verification + Pyth first-party publishers (distinct from GraveYield's Ed25519 oracle keys). | `PYTH-OD-3`, `PYTH-OD-4` |
| 7 | **Price-deviation & disagreement thresholds (separate policy parameter)** | Strictly separate from Pyth's internal confidence interval (#4) and staleness (#3). Define deterministic cross-source divergence bounds (`|pyth_price - reserve_or_oracle001_price| / reference`) — exact bps threshold **PROPOSED / TBD** pending empirical Testnet observation. When exceeded: (a) under Option A, emit structured divergence telemetry; (b) under Option B, fail closed with a typed error (never average or silently pick the lower price). | `PYTH-OD-1`, `PYTH-OD-3` |
| 8 | **Missing feed & unavailable service behavior** | Missing feed ID, missing/uninitialized `PriceUpdateV2`, Hermes HTTP error/429/timeout, or zero-publisher status must **fail closed** (abort with typed error) in any gating path. No silent fallback to stale data, zero prices, or unverified third-party APIs. | `PYTH-OD-1`, `PYTH-OD-4` |
| 9 | **Historical price availability** | Pyth Benchmarks provides historical prices only for feeds listed at the requested timestamp. It cannot supply launch-time prices for pools whose tokens were not listed on Pyth at pool launch. | Structural fact; impacts Option C |
| 10 | **First-swap launch-price baseline compatibility** | `ORACLE-001` defines C2's baseline as the pool's own pre-first-swap reserve ratio (`quote_reserve / base_reserve`). Pyth publishes aggregate market prices (typically USD-denominated) and does not observe pool-specific pre-first-swap AMM reserves. Therefore, Pyth is **not** drop-in compatible with the first-swap baseline definition without a separate C2 spec amendment. | `PYTH-OD-1`; separate C2 spec amendment if ever changed |
| 11 | **Reconciliation with ORACLE-001 evidence** | Any reconciliation layer must record both evidence payloads side-by-side (ORACLE-001 168-byte attestation fields + Pyth `feed_id`, `price`, `conf`, `expo`, `publish_time`, `posted_slot`, `verification_level`) with deterministic unit normalization so independent reviewers can reproduce divergence calculations. | `PYTH-OD-1`, `PYTH-OD-4` |
| 12 | **On-chain Pyth Core vs. on-chain Pyth Pro vs. off-chain paths** | Compare three distinct paths: (a) **on-chain Pyth Core** (`PriceUpdateV2` via `pyth-solana-receiver-sdk` — listed on Solana Mainnet & Devnet only, not Testnet); (b) **on-chain Pyth Pro** (per-transaction signed updates via `pyth-lazer-solana-contract` — listed on Solana Mainnet, Devnet & Testnet); and (c) **off-chain Hermes / Benchmarks** (indexer/tooling queries off-chain APIs and logs/reconciles evidence alongside `ORACLE-001` with zero on-chain program change). Recommend evaluating off-chain/local interfaces first before any on-chain program change. | `PYTH-OD-4` |
| 13 | **Failure & fail-closed behavior** | Every error class (wrong owner, wrong feed ID, partial verification, stale `publish_time`, future `publish_time`, non-positive price, excessive confidence ratio, arithmetic overflow, missing feed, Hermes unavailable, ORACLE-001 disagreement) must map to an explicit typed error and abort with zero state mutation. | Mandatory invariant |

---

## 3. Staged Testnet Validation Matrix (Workstream B3)

Every test row below is strictly classified under the project's test-status
discipline (`DESIGNED` / `IDENTIFIED` / `EXECUTED AND PASSED`). No test in this
matrix is implemented or executed by this PR.

| Test ID | Validation Class | Environment | Required Fixture / Source | Expected Result | Current Status | Required Authorization |
|---|---|---|---|---|---|---|
| `PYTH-T01` | Local design & interface contract | Local unit test (no RPC) | Typed `PythPriceInput` / `PythPolicy` structs & trait mocks | Interface enforces required fields (`feed_id`, `price`, `conf`, `expo`, `publish_time`, `verification_level`) and rejects incomplete structs | **DESIGNED** | Category A |
| `PYTH-T02` | Local deterministic fixtures & mock responses | Local unit/integration test | Committed deterministic JSON/binary `PriceUpdateV2` mock payloads | Identical fixture input yields bit-identical normalized price & evaluation verdict across repeated runs | **DESIGNED** | Category A |
| `PYTH-T03` | Price & confidence conversion | Local unit test | Known `(price, conf, expo)` vectors (positive/negative exponents, small & large magnitudes) | Exact checked integer conversion to Q64.64 / rational representation; zero precision drift beyond documented floor rounding | **DESIGNED** | Category A |
| `PYTH-T04` | Fresh-feed & stale-feed handling | Local unit test | Fixtures with `age == 0`, `age == max_age`, `age == max_age + 1`, and `publish_time > now` | `age <= max_age` passes; `age > max_age` and future timestamps fail closed with `PythPriceStale` / `PythTimestampInvalid` | **DESIGNED** | Category A |
| `PYTH-T05` | Missing-feed & unavailable-provider handling | Local unit / mock HTTP test | Missing feed ID, null/uninitialized account, simulated HTTP 429/503/timeout | Fails closed with typed `PythFeedMissing` / `PythServiceUnavailable`; zero silent fallback to cached or default price | **DESIGNED** | Category A |
| `PYTH-T06` | Invalid confidence & outlier handling | Local unit test | Fixtures with `conf / price` at boundary (`<= max_ratio`, `> max_ratio`), `price <= 0`, extreme outlier spikes | Valid confidence passes; excessive confidence ratio, non-positive price, and out-of-band outliers fail closed | **DESIGNED** | Category A |
| `PYTH-T07` | Decimal & raw-unit boundary tests | Local unit / property test | Extreme exponents (`expo` bounds), `u128::MAX / 10_000` overflow edges, 6/8/9-decimal mints | Checked math handles valid decimal scales accurately and reverts `MathOverflow` (fail-closed) before wrapping | **DESIGNED** | Category A |
| `PYTH-T08` | Disagreement between Pyth & ORACLE-001 | Local integration test | Paired ORACLE-001 attestation + Pyth fixture with matching vs. diverging prices | Agreement passes; divergence beyond threshold triggers configured diagnostic flag (Option A) or fail-closed abort (Option B); ORACLE-001 never silently overridden | **DESIGNED** | Category A |
| `PYTH-T09` | Invalid or unauthorized evidence | Local unit / program-test | Wrong account owner (non-Receiver), wrong `feed_id`, `VerificationLevel::Partial`, tampered account bytes | Fails closed at ownership, verification-level, and feed-binding checks | **DESIGNED** | Category A |
| `PYTH-T10` | End-to-end fail-closed behavior | Local program-test / harness | Matrix combining all negative classes (`PYTH-T04`–`PYTH-T09`) | Zero state mutation, zero cert issuance, deterministic typed error on every negative path | **DESIGNED** | Category A |
| `PYTH-T11` | Deployment & feed availability verification (conditional on `PYTH-OD-4` path) | Conditional on path: (a) Public Solana Testnet (read-only) for Testnet program checks; (b) Devnet or local fork for Pyth Core `PriceUpdateV2`; (c) Off-chain HTTP/API for Hermes/Benchmarks | Official [Pyth Contract Addresses](https://docs.pyth.network/pro/contract-addresses) & [Price Feed IDs](https://docs.pyth.network/price-feeds/core/price-feeds/price-feed-ids) lookup for owner-selected `PYTH-OD-4` path (no invented IDs/addresses) | Confirms deployment/availability for the selected path: (a) **Testnet program inspection** (Pyth Pro live executability on Testnet, or confirming Pyth Core absence on Testnet — no `PriceUpdateV2` accounts exist for Pyth Pro); (b) **Devnet/local-fork validation** (`PriceUpdateV2` layout compatibility for Pyth Core, since official docs list Solana Mainnet & Devnet only); (c) **Off-chain Hermes/Benchmarks** read-only API availability for selected feeds | **DESIGNED** | **Conditional by path:** (a) **Testnet program inspection:** `Category B-RO` (`TN-D-1` + `TN-D-5`, held post-D5); (b) **Devnet/local-fork validation:** `Category A` (local fork) or Devnet read-only authorization rules (separate from `TN-D-1`/`TN-D-5`); (c) **Off-chain API checks:** off-chain read-only API check, classified separately from public Testnet RPC (does not require `TN-D-1`/`TN-D-5`; outside offline CI) |
| `PYTH-T12` | Testnet integration & state-changing validation | Public Solana Testnet (state-changing) | Deployed Testnet GraveYield programs (Scope A) + approved Pyth integration PR | Demonstrates authorized Testnet validation flow under approved `PYTH-OD-1`–`PYTH-OD-4` design without relaxing C1–C6 | **DESIGNED** | **Category B-SC** (Post-D5 `OD-7` + `TN-D-1` + separate B-SC auth + `PYTH-OD-1..4`) |

---

## 4. Implementation Boundary & Non-Authorization (Workstream B4)

1. **Strictly Category A:** This document establishes the design and validation
   plan only. No code changes to `programs/grave-scanner`, `programs/grave-vault`,
   `sdk/`, or `snapshotter/` are introduced, and no Pyth crate or npm dependency
   is added to production manifests.
2. **Sequencing gate:** All public Testnet validation (`PYTH-T11` Testnet
   program-inspection leg and `PYTH-T12`) remains strictly **HELD** behind D5
   Operational Acceptance (`OD-7`) under
   locked sequencing decision `TN-D-6 = Option 2`, and behind owner decisions
   `PYTH-OD-1` through `PYTH-OD-4`, `TN-D-1`, `TN-D-5`, and applicable separate
   `B-SC` authorizations.
3. **No D5 or M1 substitution:** Passing local or Testnet Pyth tests satisfies
   **0 of 9** D5 operational acceptance gates and does not authorize Mainnet
   or Testnet deployment.
