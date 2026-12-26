# GY-OD5-PYTH-SCOPE-001 — Owner Decision `OD-5` (`P3.3`): Pyth Deferred to v1.1; `ORACLE-001` Sole Mainnet v1.0 C2 Mechanism (`DR-016`)

- **Decision ID:** `GY-OD5-PYTH-SCOPE-001`
- **Register Entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-016`)
- **Roadmap Workstream:** Phase 3 — **`P3.3`** (sub-item of Owner Decision **`OD-5`**)
- **Date:** 2026-12-26 (`UTC+8`)
- **Owner / Approver:** `sethoshi18`
- **Status:** **OWNER APPROVED — OPTION 1 SELECTED (`P3.3` CLOSED; OTHER `OD-5` SUB-ITEMS REMAIN OPEN)**
- **Execution Classification:** Category A only (governance & documentation record — zero code changes, zero paid provisioning, zero public-cluster interaction)
- **Decision Basis:** [`../assessments/OD5_P3_3_Pyth_v1_0_vs_v1_1_Decision_Memo_2026_12_26.md`](../assessments/OD5_P3_3_Pyth_v1_0_vs_v1_1_Decision_Memo_2026_12_26.md) (PR `#203`, `b23204a`), [`GY-D5-TRACK-B-002.md`](GY-D5-TRACK-B-002.md) (`DR-004`), [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md)

---

## 1. Binding Owner Decision (Approved 2026-12-26)

Protocol owner `sethoshi18` has explicitly approved **Option 1** from [`../assessments/OD5_P3_3_Pyth_v1_0_vs_v1_1_Decision_Memo_2026_12_26.md`](../assessments/OD5_P3_3_Pyth_v1_0_vs_v1_1_Decision_Memo_2026_12_26.md):

1. **`ORACLE-001` is the sole Criterion 2 (C2) mechanism for Mainnet v1.0.** On-chain C2 (price collapse from launch) remains strictly the protocol-configured 168-byte Ed25519 first-swap launch-price attestation (`ProtocolConfig.launch_price_oracle`, init-once `LaunchPrice` PDA, `>= 9,900` bps decline, live mint-pair re-check) verified end-to-end across all four repositories in Phase 2.4 (`P2-4-E2E-2026-12-26`).
2. **Zero Pyth dependency in Mainnet v1.0.** No Pyth crates, npm packages, program IDs, feed IDs, `PriceUpdateV2` / Lazer account reads, or off-chain Hermes/Benchmarks dependencies are introduced into Mainnet v1.0.
3. **Pyth formally deferred to v1.1.** The planned Pyth engineering and validation workstream ([`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md); `PYTH-OD-1` through `PYTH-OD-4` and `PYTH-T01` through `PYTH-T12`) is preserved intact for **v1.1** (post-v1.0 Mainnet) rather than blocking `P3.4` external audit freeze.
4. **Pinned ELFs and `P3.2` scope locked cleanly:**
   - Active `solana 3.0.10`/`v0` ELF digests (`grave_scanner.so` `11558ca2…`, `grave_vault.so` `1588b5f7…`) remain unchanged by `P3.3`.
   - `P3.2` (`ORACLE-003` / `OWN-14`) scopes strictly to the three Ed25519 oracle signing domains (`activity_oracle` C1, `launch_price_oracle` C2, and `snapshot_oracle` `GY_SNAP1` per `DR-014`) with zero Pyth service dependency.

---

## 2. `OD-5` Sub-Item Status Matrix

Closing `P3.3` resolves **1 of 4** sub-items bundled under Roadmap v2.0 **`OD-5`**:

| `OD-5` Sub-Item | Roadmap ID | Status | Governing Record |
|---|---|---|---|
| Pyth v1.0 vs. v1.1 scope | `P3.3` | **CLOSED (`DR-016` — Option 1)** | This record (`GY-OD5-PYTH-SCOPE-001.md`) |
| D6 Salvor Watchlist operational acceptance | `P3.1` | Code audit complete (PR `#202`); **activation OPEN** pending owner inputs & live `d6-a-6-10-drill.yml` dispatch | [`../assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md`](../assessments/D6_P3_1_Salvor_Watchlist_ReadOnly_Audit_2026_12_26.md) |
| `OWN-14` oracle custodian & payer record | `P3.2` | **OPEN** (zero-cost engineering, Solana Keychain backend, runbook & local-fork rotation drill approved; paid cloud/KMS provisioning deferred to Phase 4/5) | [`../PRE_MAINNET_CHECKLIST.md`](../PRE_MAINNET_CHECKLIST.md) (`ORACLE-003`) |
| External audit firm & frozen audit commit SHA | `P3.4` | **OPEN** (queued after `P3.2`) | [`../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](../GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) §3 |

---

## 3. Preserved Invariants & Risk Notes

- **Residual `ORACLE-001` trust boundary:** Keeping `ORACLE-001` as the sole v1.0 C2 mechanism preserves operator reliance on honest first-swap derivation, full-archive RPC availability, and init-once `LaunchPrice` PDA permanence. This risk is mitigated operationally through `P3.2` (`ORACLE-003` / `OWN-14` Solana Keychain custody, strict key separation, and 72h timelocked `queue_config_update` → `execute_config_update` key-rotation runbook and drill).
- **Standing boundaries unchanged:** All six eligibility criteria (`C1`–`C6`), the `40% / 40% / 20%` settlement split, the stranded Salvor LP-holder leaf (`DR-003` / `D-04`), and `GY_CLAIMS_ACTIONABILITY_GATE=OFF` remain strictly unchanged.
- **Explicit non-authorization:** Recording `DR-016` closes `P3.3` only. It does **not** close the remaining `OD-5` sub-items, does **not** authorize paid cloud/KMS provisioning, and does **not** authorize Testnet or Mainnet launch (`OD-6`).
