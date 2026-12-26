# OD-5 Decision Memo (`P3.3`) — Pyth Integration Scope: Mainnet v1.0 vs. v1.1

- **Document ID:** `GY-OD5-P3-3-MEMO-2026-12-26`
- **Roadmap Workstream:** Phase 3 — **`P3.3`** (part of Owner Decision **`OD-5`**)
- **Date:** 2026-12-26 (`UTC+8`)
- **Status:** **PENDING OWNER DECISION** *(Category A decision memo only — does NOT close `OD-5`, does NOT record a `DR-016` entry, adds zero Pyth dependencies, and does NOT authorize Testnet or Mainnet launch)*
- **Prior Governance Basis:** [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md) (`DR-004`), [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md), [`../ops/pyth-oracle-integration.md`](../ops/pyth-oracle-integration.md), [`../DECISIONS.md`](../DECISIONS.md) (`DR-013`–`DR-015`)
- **Audited `origin/main` Baseline:**
  - `graveyield-protocol`: `98275c7` (includes Phase 1 `P1.1`–`P1.8`, Phase 2.4 E2E PR `#201`, and `P3.1` D6 audit PR `#202`)
  - `salvor-bots`: `82d4ecd`
  - `grave-indexer`: `15133cd`
  - `graveyield-console`: `78076db`

---

## Executive Recommendation

**Approve Option 1 — Keep `ORACLE-001` as the sole Criterion 2 (C2) mechanism for Mainnet v1.0 and formally defer Pyth integration (`GY-TN-PYTH-001`) to v1.1.**

- **Why:** `ORACLE-001` (168-byte Ed25519 first-swap launch-price attestation, `>= 9,900` bps collapse, init-once `LaunchPrice` PDA, live mint-pair re-check) is already hardened in Phase 1, proved end-to-end across all four repositories in Phase 2.4 (`P2-4-E2E-2026-12-26`), and works for **100%** of derelict Raydium V4 memecoin pools—whereas abandoned long-tail memecoins lack Pyth price feeds and Pyth does not observe pool-specific pre-first-swap AMM reserves.
- **Schedule & Audit Effect:** Preserves the exact pinned `solana 3.0.10`/`v0` ELFs (`grave_scanner.so` `11558ca2…`, `grave_vault.so` `1588b5f7…`), avoids adding Wormhole/Pyth Receiver/Lazer audit surface, keeps `P3.2` (`ORACLE-003` hosted oracle service) focused on the three Ed25519 signing domains (`activity_oracle`, `launch_price_oracle`, `snapshot_oracle`), and avoids delaying the `P3.4` external audit freeze.

---

## 1. Decision Scope Within `OD-5`

Roadmap v2.0 groups four Phase 3 owner sign-offs under **`OD-5`**:

1. **D6 Salvor Watchlist operational acceptance** (`P3.1` read-only code audit complete via PR `#202`; activation gated on owner inputs and live `d6-a-6-10-drill.yml` dispatch).
2. **`OWN-14` hosted oracle custodian & payer record** (`P3.2` — upcoming).
3. **Pyth v1.0 vs. v1.1 scope** (**`P3.3` — this memo**).
4. **External audit firm selection & frozen audit commit SHA** (`P3.4` — upcoming).

`DR-004` (`GY-D5-TRACK-B-002`, 2026-12-08) already established that `ORACLE-001` is the sole current C2 mechanism with zero Pyth dependency and approved Pyth as a planned Testnet engineering workstream (`GY-TN-PYTH-001`, with `PYTH-OD-1` through `PYTH-OD-4` open). **`P3.3` resolves the release-scoping question:** does Pyth enter **Mainnet v1.0** (delaying `P3.4` audit freeze), or is it formally **deferred to v1.1**?

---

## 2. Verified Current-State Evidence (All Four Repositories)

Direct code inspection on 2026-12-26 across `graveyield-protocol@98275c7`, `salvor-bots@82d4ecd`, `grave-indexer@15133cd`, and `graveyield-console@78076db` confirms:

- **Zero Pyth code or manifest dependencies:** Excluding documentation and `"Python"` comments, there are **0** Pyth crates, npm packages, program IDs, feed IDs, or `PriceUpdateV2` / Lazer account reads across all four repositories. The only non-Python code references are explicit zero-Pyth guards (`graveyield-protocol/scripts/m1_fork/m1_lifecycle_orchestrator.mjs:327-328` throwing `pyth-prohibited`, and `grave-indexer/scripts/d1/d1_fishin_ro_001.mjs:839` documenting the superseded legacy spec).
- **Proven `ORACLE-001` C2 pipeline:** `record_launch_price` (`programs/grave-scanner/src/instructions/record_launch_price.rs`), `attestation.rs` (168-byte Ed25519 precompile verification), `criteria.rs` (`>= 9,900` bps floor arithmetic), `grave-indexer` C2 derivation (`deriveLaunchPriceV4`), and `salvor-bots` submission are all merged and verified end-to-end in [`../../evidence/p2_4/P2-4-E2E-2026-12-26/README.md`](../../evidence/p2_4/P2-4-E2E-2026-12-26/README.md).
- **Open Pyth design gates remain unresolved:** All four technical decisions in [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) (`PYTH-OD-1` role, `PYTH-OD-2` target feeds, `PYTH-OD-3` staleness/confidence/divergence policy, `PYTH-OD-4` Pyth Core vs. Pyth Pro vs. off-chain Hermes/Benchmarks) and all 12 validation rows (`PYTH-T01`–`PYTH-T12`) remain **OPEN / DESIGNED** (none implemented or executed).

---

## 3. Options Analysis

| Dimension | **Option 1 (Recommended): Defer Pyth to v1.1** | **Option 2A: v1.0 Off-Chain Shadow Reference** (`GY-TN-PYTH-001` Option A) | **Option 2B: v1.0 On-Chain Integration** (`GY-TN-PYTH-001` Option B / C) |
|---|---|---|---|
| **v1.0 C2 Mechanism** | `ORACLE-001` sole mechanism (unchanged) | `ORACLE-001` sole on-chain mechanism; off-chain Hermes/Benchmarks diagnostic logging | Additive on-chain Pyth cross-check (Option B) or C2 replacement (Option C) |
| **On-Chain / ELF Impact** | **None** — pinned `3.0.10`/`v0` ELFs stay frozen | **None** on-chain; adds off-chain Hermes client + reconciliation logs in `grave-indexer` | **Breaking** — new Rust crates, account layouts, `PROTOCOL_SPEC.md` amendment, SDK/bot/console sync, full `P2.4` E2E re-run |
| **Derelict Memecoin Coverage** | **100%** of Raydium V4 pools (reserve-ratio baseline) | Quote-side (e.g., SOL/USD) only; derelict base memecoins still lack Pyth feeds | **Structural gap** — abandoned memecoins lack Pyth feeds & pre-first-swap reserve history (`GY-TN-PYTH-001` §2.2 #2, #9, #10); Option C incompatible with C2 |
| **Cluster Availability Friction** | **None** | Off-chain HTTP/429/timeout failure modes (`PYTH-T05`) | Pyth Core (`PriceUpdateV2`) is listed on **Mainnet & Devnet only (not Solana Testnet)**; Pyth Pro (`pyth-lazer-solana-contract`) uses incompatible numeric feed IDs (`GY-TN-PYTH-001` §2.1) |
| **External Audit (`P3.4`) Impact** | **Zero delay**; clean, bounded Ed25519 trust surface | Minor-to-moderate delay (must settle `PYTH-OD-1..4` and implement `PYTH-T01..T08` first) | **Major delay & expanded audit scope/cost** (Wormhole/Pyth Receiver or Lazer trust boundary + re-freezing ELFs) |

---

## 4. Downstream Impact on `P3.2`, `P3.4`, and v1.1

- **If Option 1 is approved (Recommended):**
  - **`P3.2` (`ORACLE-003` / `OWN-14`):** Scopes cleanly to the hosted Ed25519 oracle service covering all three protocol signing domains—**C1** (`activity_oracle`), **C2** (`launch_price_oracle`), and **LP Snapshot** (`snapshot_oracle` / `GY_SNAP1` per `DR-014`)—using isolated KMS/HSM/Keychain keys with zero Pyth operational dependency.
  - **`P3.4` (Audit Freeze):** Proceeds immediately after `P3.2` without modifying `programs/` or `sdk/src/`, keeping the proven `solana 3.0.10`/`v0` ELFs intact.
  - **v1.1 Carryover:** [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) (`PYTH-OD-1`..`PYTH-OD-4`, `PYTH-T01`..`PYTH-T12`) remains preserved intact as a post-v1.0 engineering workstream (e.g., off-chain SOL/USD telemetry or quote-asset corroboration in v1.1).
- **If Option 2A or 2B is selected:**
  - `P3.4` audit freeze is held until `PYTH-OD-1` through `PYTH-OD-4` are explicitly resolved by the owner, `PYTH-T01`–`PYTH-T12` are implemented and verified, and (for Option 2B) `PROTOCOL_SPEC.md`, ELFs, SDK, and Phase 2.4 E2E evidence are re-baselined.

---

## 5. Owner Decision Prompt (To Close `P3.3`)

To record your `P3.3` decision under **`OD-5`** (and update `docs/DECISIONS.md` + `docs/GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md` in a follow-up decision record), please confirm one of:

- [ ] **Option 1 (Recommended):** Confirm `ORACLE-001` as the sole Mainnet v1.0 C2 mechanism and formally defer Pyth (`GY-TN-PYTH-001`) to **v1.1**.
- [ ] **Option 2A:** Include Pyth in v1.0 strictly as an **off-chain shadow/reference** telemetry source (hold `P3.4` until `PYTH-OD-1`..`PYTH-OD-4` are resolved).
- [ ] **Option 2B:** Include Pyth in v1.0 **on-chain** (requires `PYTH-OD-1`..`PYTH-OD-4`, `PROTOCOL_SPEC.md` amendment, ELF rebuild, and `P2.4` E2E re-run before `P3.4`).

*(Optional hygiene note from `DR-004` / `GY-D5-TRACK-B-002`: confirm whether to also re-assign the colliding BL-02 provider-independence attestation draft ID from `GY-D5-TRACK-B-002` to `GY-D5-TRACK-B-003` in a separate docs-hygiene update.)*

---

## 6. Preserved Invariants & Risk Notes

- **Residual `ORACLE-001` trust boundary:** Keeping `ORACLE-001` as sole v1.0 C2 preserves the known operator trust boundary (honest first-swap derivation, full-archive RPC availability, and init-once `LaunchPrice` PDA permanence). This risk is **not** removed by deferring Pyth; it is mitigated operationally by **`P3.2` (`ORACLE-003` / `OWN-14`)** key isolation, deterministic derivation verification, and documented custody/rotation runbooks.
- **No silent policy or code changes:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remains untouched across all committed files; C1–C6 thresholds, 40/40/20 settlement split, and stranded Salvor LP-holder leaf (`DR-003` / `D-04`) are unchanged; zero Pyth dependencies are added.
- **Non-authorization:** This memo is strictly Category A analysis. It does **not** close `OD-5`, does **not** authorize paid cloud/oracle provisioning (`P3.2` plan will be presented first), and does **not** authorize Testnet or Mainnet launch (`OD-6`).
