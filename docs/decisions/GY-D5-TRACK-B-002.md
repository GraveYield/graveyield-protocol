# GY-D5-TRACK-B-002 — Approved Criterion 2 (C2) Oracle Decision & Pyth Testnet Workstream

- **Decision ID:** `GY-D5-TRACK-B-002`
- **Register entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-004`)
- **Date:** 2026-12-08 (UTC+8)
- **Status:** **OWNER APPROVED (C2 Direction Settled; Pyth Testnet Technical Role Open)**
- **Execution Classification:** Category A only (documentation & governance formalization — zero public-cluster interaction)
- **Companion specification:** [`../ops/pyth-oracle-integration.md`](../ops/pyth-oracle-integration.md)
- **Testnet engineering plan:** [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md)
- **Testnet readiness sequence:** [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md)
- **Governing baseline inspected:** `GraveYield/graveyield-protocol` `main @ 997db398cb6f0c9edcf3b743c3512c74f291c840`

> **Record-ID Collision Notice & Proposed Correction (historical records preserved):**
> Both [`../ops/pyth-oracle-integration.md`](../ops/pyth-oracle-integration.md)
> (line 3, merged first via PR #134) and
> [`../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md`](../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md)
> (line 3, merged later via PR #135) carry the identifier `GY-D5-TRACK-B-002`.
> This decision record governs the **Pyth / C2 oracle decision** registered under
> `GY-D5-TRACK-B-002` in Roadmap v1.5.1 §4.8 and §11. The provider-independence
> attestation draft (BL-02 / OD-2) is a separate D5 Gate 3 artifact and is not
> modified or satisfied by this decision.
> **Proposed correction (owner sign-off required):** retain `GY-D5-TRACK-B-002`
> for this C2/Pyth oracle decision and re-assign the BL-02 provider-independence
> attestation draft to **`GY-D5-TRACK-B-003`** in a separate documentation-hygiene
> update (leaving PR #135's historical commit intact).

---

## 1. Binding Owner Decision (Approved 2026-12-08)

The protocol owner has explicitly approved the following binding C2 oracle
direction:

1. **ORACLE-001 remains the current C2 mechanism.** On-chain Criterion 2
   (price collapse from launch) continues to use protocol-configured Ed25519
   launch-price attestations (`ProtocolConfig.launch_price_oracle`) verified
   in-transaction via the Solana `ed25519_program` precompile and stored once
   per pool in the init-once `LaunchPrice` PDA.
2. **First-swap launch-price baseline preserved.** The launch-price baseline
   is defined as the pool's quote-per-base reserve ratio (Q64.64 fixed-point)
   immediately before its first successful swap, derived off-chain from
   Raydium AMM V4 transaction history and cryptographically bound to
   `(amm_program_id, pool_address, base_mint, quote_mint, first_swap_slot, first_swap_unix_ts, launch_price_q64x64, issued_slot)`.
3. **99% collapse threshold unchanged.** Criterion 2 requires a price decline
   of at least **9,900 basis points (99%)**:
   `floor((launch_price_q64x64 - current_price_q64x64) * 10_000 / launch_price_q64x64) >= price_collapse_bps`
   (default `9_900`).
4. **Zero Pyth dependency in the current implementation.** Pyth does **not**
   replace ORACLE-001 in the current implementation. No on-chain program
   (`grave-scanner`, `grave-vault`), SDK builder, snapshotter, indexer, or
   console path reads Pyth accounts or depends on Pyth feeds today.
5. **Pyth approved as a planned Testnet-phase engineering workstream.** Pyth
   integration is established as a planned engineering and validation workstream
   for the upcoming Testnet phase, governed by
   [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) and sequenced
   strictly under locked policy `TN-D-6 = Option 2` (D5-first).
6. **Detailed Pyth technical role remains OPEN.** Whether Pyth is ultimately
   adopted in Testnet (or later) as a reference/comparison source, an additional
   validation source, or a proposed future alternative to ORACLE-001 is **not**
   decided here and must be defined through Testnet design evaluation and a
   separate owner decision.
7. **Separate specification amendment required for any C2 change.** Any future
   change to the current on-chain C2 mechanism, attestation wire format, or
   eligibility threshold requires a separate owner-approved specification
   decision and formal revision of [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md).

---

## 2. Source-Backed Verification of Current C2 Implementation

Verified directly against `graveyield-protocol` `main @ 997db398cb6f0c9edcf3b743c3512c74f291c840`:

| Component | Source Path & Lines | Verified Behavior |
|---|---|---|
| `record_launch_price` instruction | `programs/grave-scanner/src/instructions/record_launch_price.rs:1-138` | Creates init-once `LaunchPrice` PDA (`["launch_price", amm_program_id, pool_address]`); verifies protocol is not paused (line 92); verifies 168-byte Ed25519 attestation via `attestation::verify_launch_price_attestation` (lines 103–117); stores `launch_price_q64x64`, `first_swap_slot`, `first_swap_unix_ts`, `recorded_slot`, `recorded_at` (lines 121–134). |
| C2 attestation wire format & precompile checks | `programs/grave-scanner/src/attestation.rs:79-130, 183-192, 490-620` | Enforces 168-byte canonical message (`amm_program_id ‖ pool_address ‖ base_mint ‖ quote_mint ‖ first_swap_slot ‖ first_swap_unix_ts ‖ launch_price_q64x64 ‖ issued_slot`), pinned `ed25519_program` precompile offsets, exact oracle key match (`ProtocolConfig.launch_price_oracle`), strict params echo binding, `launch_price_q64x64 > 0` (`InvalidLaunchPrice` 6032), timestamp/slot sanity (`0 < ts <= now`, `0 < slot <= now_slot`). Deliberately omits SlotHashes freshness check because the baseline is a historical fact and the PDA is init-once. |
| C2 evaluator & collapse arithmetic | `programs/grave-scanner/src/criteria.rs:123-133, 188-207` | Rejects `launch_price_q64x64 == 0` (`LaunchPriceNotFound` 6002); computes `floor((launch - current) * 10_000 / launch)` clamped to `[0, 10_000]` with fail-closed `MathOverflow` (6004); passes iff `drop_bps >= thresholds.price_collapse_bps` (default `9_900` bps, line 221). Unit, adversary (`ADV-MP-07`, `ADV-DC-08`, `ADV-FD-03`), and property tests in lines 283–362, 508–610, 660–710. |
| Canonical specification | [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md) §4 C2 (lines 324–353), §5 (lines 393–394), §7 D9 (lines 709–739), §8 row 12 (line 860) | Documents ORACLE-001 (retired in Phase 1.3), 168-byte attestation, first-swap reserve-ratio baseline, mint-pair re-check (`LaunchPriceMintMismatch` 6033), and residual operator trust boundary (derivation honesty, archive RPC availability, init-once permanence; operational runbook tracked under `ORACLE-003`). |
| Zero Pyth code dependency | Repo-wide scan across `programs/`, `sdk/`, `snapshotter/`, `scripts/` | Zero Pyth program IDs, price-update account types, feed IDs, or SDK dependencies exist in code. |

No implementation defect in C2 was found during this review; no protocol behavior
was modified.

---

## 3. Historical Documentation Reconciliation

- **Legacy v3.0 Technical Documentation & Whitepaper v4.0 prose:** Historical
  statements describing Pyth Network as an active on-chain price-collapse
  dependency in `GraveScanner` are **HISTORICAL / SUPERSEDED** by the shipped
  ORACLE-001 Ed25519 attestation architecture and this decision record.
- **Canonical living documents aligned in this PR:**
  - [`../ops/pyth-oracle-integration.md`](../ops/pyth-oracle-integration.md)
  - [`../ops/d5-run-preparation/rpc-provider-allocation.md`](../ops/d5-run-preparation/rpc-provider-allocation.md)
  - [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md)
  - [`../M1_EXECUTION_SPEC.md`](../M1_EXECUTION_SPEC.md)
  - [`../technical-documentation.md`](../technical-documentation.md)
  - [`../PRE_MAINNET_CHECKLIST.md`](../PRE_MAINNET_CHECKLIST.md)
  - [`../DECISIONS.md`](../DECISIONS.md) (`DR-004`)

---

## 4. Narrowed Open Questions (Deferred to Testnet Design)

Because the owner's C2 direction is now approved, `GY-D5-TRACK-B-002` is no
longer an unresolved blocker on whether ORACLE-001 remains current. The
following narrower technical decisions remain **OPEN** for the Testnet phase
and are tracked in [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md):

1. **PYTH-OD-1 (Architectural Role):** Select whether Pyth in Testnet serves as
   (a) a reference/comparison source alongside ORACLE-001, (b) an additional
   validation source, or (c) a proposed future alternative (requiring a separate
   spec amendment).
2. **PYTH-OD-2 (Target Assets & Feeds):** Identify which pairs/feeds (e.g.,
   quote-asset USD reference vs. candidate pool token feeds) are in scope and
   verify Testnet/Mainnet feed coverage.
3. **PYTH-OD-3 (Policy Parameters):** Approve concrete maximum staleness age,
   maximum confidence-interval ratio, outlier/disagreement thresholds, and
   verification level (`VerificationLevel::Full` vs. partial).
4. **PYTH-OD-4 (Integration Path):** Approve on-chain **Pyth Core**
   (`PriceUpdateV2`, listed on Solana Mainnet & Devnet only) vs. on-chain
   **Pyth Pro** (per-transaction signed updates via `pyth-lazer-solana-contract`,
   listed on Solana Mainnet, Devnet & Testnet) vs. **off-chain Hermes/Benchmarks**.

---

## 5. Preserved Invariants & Explicit Non-Authorization

This decision record **preserves unchanged**:
- All six conjunctive eligibility criteria (`C1`–`C6`) and default thresholds;
- The exact `40% / 40% / 20%` settlement split and non-expiring LP-holder claims;
- The stranded/unclaimed Salvor LP-holder leaf rule (`D-04` / P2);
- No governance token, NFTs, points, staking, or airdrop program;
- All nine D5 operational acceptance gates (`0 of 9` currently passed);
- The D5-first sequencing policy (`TN-D-6 = Option 2`).

**Non-Authorization Statement:** Recording this owner-approved C2 decision does
**not** close any D5 gate, does **not** authorize public Testnet RPC queries
(`Category B-RO` / `TN-D-1`), does **not** authorize Testnet deployment,
initialization, or transactions (`Category B-SC`), does **not** authorize D5
producer dispatch (`OD-5`), publication (`OD-6`), or acceptance (`OD-7`), and
does **not** authorize `D-1-FISHIN-RO-001` or any Mainnet activity.
