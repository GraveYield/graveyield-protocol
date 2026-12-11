# GY-D5-OD4-PRODUCTION-PARAMETERS-001 — OD-4: D5 Production Parameters Fixed

- **Decision Identifier:** `OD-4` (`B-5` / `BL-07` / `RC-0.6`)
- **Record ID:** `GY-D5-OD4-PRODUCTION-PARAMETERS-001`
- **Register Entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-007`)
- **Decision Title:** D5 production parameters fixed
- **Date:** 2026-12-11 (UTC+8)
- **Status:** **OWNER APPROVED — PRODUCTION PARAMETERS & COMMITMENT FIXED** (governance inputs fixed for the future authorized D5 producer run; live on-chain pool state remains **UNVERIFIED**; D5 operational acceptance remains **0 of 9 gates fully passed**; producer dispatch `OD-5` remains **BLOCKED**)
- **Execution Classification:** Category A only (documentation and governance record — zero public RPC calls, zero workflow dispatches, zero operational authorization)
- **Baselines Inspected:**
  - `GraveYield/graveyield-protocol` `main @ f5c89d955394e5da96e152857b51a9351ee0c41b`
  - `GraveYield/grave-indexer` `main @ ceaea7dfc88496ed6b023ee3a25b0b08fd8139dc`
- **Governing References:**
  - Run-day checklist (`RC-0.6`): [`../ops/d5-run-preparation/run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md)
  - RPC provider allocation (`GY-D5-TRACK-B-001` / `OD-2`): [`../ops/d5-run-preparation/rpc-provider-allocation.md`](../ops/d5-run-preparation/rpc-provider-allocation.md)
  - Consolidated D5 owner decisions (`DR-005` / `DR-006`, §5.5 `finalized` commitment approval): [`GY-D5-OWNER-DECISIONS-001.md`](GY-D5-OWNER-DECISIONS-001.md)
  - Append-only decision register: [`../DECISIONS.md`](../DECISIONS.md)
  - D5 blocker-closure plan (`BL-07`, `OD-4`, `B-5`): [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md)
  - Producer workflow specification: [`../claims-snapshot-workflow.md`](../claims-snapshot-workflow.md)

---

## 1. Decision Summary

This owner decision record fixes the complete set of governed production parameters for **OD-4 / B-5 (`BL-07` / `RC-0.6`)** for the future, separately authorized genuine D5 producer run of `.github/workflows/claims-snapshot.yml` (`grave-snapshotter-cli`).

All candidate pool identifiers, the token-program identity, the cluster, the producer and independent revalidator RPC provider allocation, the dispatch branch, and the owner-approved **`finalized`** commitment level are recorded verbatim below.

---

## 2. Owner-Confirmed Production Parameters

The following values are fixed verbatim by owner decision. Do not normalize, shorten, retype from memory, or substitute any value.

| Parameter | Owner-Confirmed Value |
|---|---|
| Cluster | `Solana Mainnet-Beta` |
| Pool | `B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP` |
| AMM program | `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8` |
| Base mint | `CwoUyDERehjuMVuPQdWFLrYKXahFWDxeoJC2gxNjtW1Z` |
| Quote mint | `So11111111111111111111111111111111111111112` |
| LP mint | `CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB` |
| Token program | Classic SPL Token: `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA` |
| Commitment level | `finalized` |
| Producer provider | Helius |
| Producer endpoint secret name | `SNAPSHOTTER_RPC_URL` |
| Independent revalidator provider | Alchemy |
| Revalidator endpoint secret name | `GY_REVALIDATION_RPC_URL` |
| Dispatch branch | `main` (`refs/heads/main`) |

### 2.1 Explicit Token-Program Identity

The governed LP token program for this candidate pool is **Classic SPL Token** (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`), consistent with the Raydium AMM V4 v1 implementation scope and the `grave-snapshotter` classic SPL Token `getProgramAccounts` enumeration path (`dataSize = 165`, mint `memcmp` at offset `0`).

### 2.2 Commitment Level and Source of Owner Approval

- **Selected commitment level:** **`finalized`** (one of the two claims-grade values accepted by `claims-snapshot.yml:67-69, 130` and `snapshotter/src/rpc.rs`; `processed` is rejected fail-closed and no default exists).
- **Authoritative source of owner approval:** Explicitly **OWNER APPROVED / SELECTED** on **2026-12-10** in:
  1. [`GY-D5-OWNER-DECISIONS-001.md`](GY-D5-OWNER-DECISIONS-001.md), **§5 ("Addendum — Owner-Approved D5 Decisions (2026-12-10, `DR-006`)")**, Summary Table and **§5.5 ("OD-4 — Production Snapshot Commitment (`finalized`)")** (merged via PR #148, `a20cbf34a7032622bfbe02f0ee5c51d019ce091a`).
  2. [`../DECISIONS.md`](../DECISIONS.md), Register row **`DR-006`** and **`DR-006` item 5** (2026-12-10).

### 2.3 RPC Provider Allocation Boundary

- **Producer (`grave-snapshotter-cli`):** Helius via Actions secret `SNAPSHOTTER_RPC_URL` (referenced by secret name only; required on `GraveYield/graveyield-protocol` for producer execution and on `GraveYield/grave-indexer` for the fail-closed endpoint-independence guard in `publish-claims-artifact.yml`).
- **Independent revalidator (`grave-indexer`):** Alchemy via Actions secret `GY_REVALIDATION_RPC_URL` (referenced by secret name only).
- **Selection is not independence:** Recording this Helius/Alchemy provider allocation does **not** establish or attest underlying infrastructure independence. Under [`GY-D5-OD2-RESOLUTION-001.md`](GY-D5-OD2-RESOLUTION-001.md) (`DR-008`, 2026-12-11), **`OD-2`** is **`OWNER-RESOLVED`** (residual infrastructure-dependency risk accepted), **`BL-02`** is **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**, written provider attestations and independent infrastructure assessment are **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**, and underlying provider infrastructure independence remains **`UNVERIFIED`**.
- **Credential hygiene:** No endpoint URLs, API keys, credentials, secret values, or provider account details are recorded or requested here.

### 2.4 Cluster Identity Boundary (Target Selection vs. Runtime Enforcement)

- **Target cluster only (not runtime-enforced):** `Solana Mainnet-Beta` is the **owner-selected target cluster**, not a runtime-enforced guarantee in the current producer or workflow.
- **Current code and workflow boundary:** Per [`../ops/d5-run-preparation/rpc-provider-allocation.md`](../ops/d5-run-preparation/rpc-provider-allocation.md) §4.1, cluster identity is **not** pinned by an in-code genesis-hash check — the configured RPC endpoint determines the cluster. `.github/workflows/claims-snapshot.yml` verifies `SNAPSHOTTER_RPC_URL` secret presence at the preflight gate, but does not verify the Mainnet-Beta genesis hash.
- **Pre-dispatch requirement:** The configured endpoint's cluster identity must be independently established before any separately authorized producer run.
- **Hardening deferred to separate owner decision:** Adding an explicit code-level genesis-hash pin remains a separate owner decision (`GY-D5-TRACK-B-001` §6 item 3) and is deliberately not implemented in this documentation record.

---

## 3. Dispatch Governance and Immutability Rules

1. **Exact copy into workflow inputs:** These parameters govern the future owner-authorized genuine D5 producer run. Immediately before an authorized dispatch (`RC-2.1`, `RC-2.2`, `RC-2.5`), the operator must copy `pool`, `amm`, `lp_mint`, and `commitment` (`finalized`) **byte-for-byte** from Section 2 into the `claims-snapshot.yml` `workflow_dispatch` inputs on branch `main` (`refs/heads/main`), paired with the separately approved governed `sink_ledger` (`OD-3`).
2. **Change control:** Changing **any** governed parameter in Section 2 — including pool address, AMM program, base/quote/LP mint, token program, commitment level, provider allocation, or dispatch branch — requires a **new or explicitly amended owner decision record before dispatch**. Silent substitution, normalization, or operator override is prohibited.
3. **Owner approval is not live on-chain verification:** Owner approval of these parameter values fixes the governed run inputs. It does **not** constitute independent verification of live Mainnet-Beta pool state, LP supply, holder balances, or locker status.

---

## 4. Scope Boundary and Explicit Non-Authorization

Recording `OD-4` is strictly **Category A** governance documentation. Fixing these production parameters:

- Does **not** satisfy any of the nine D5 operational acceptance gates (**`0 of 9` gates fully passed**);
- Does **not** authorize **producer workflow dispatch** (`claims-snapshot.yml` — remains **BLOCKED** pending separate explicit owner authorization **`OD-5`**);
- Does **not** authorize **public RPC activity** on Solana Mainnet-Beta, Devnet, or Testnet (including contacting Helius or Alchemy);
- Does **not** authorize **independent revalidation** or **exact-byte artifact publication** (`publish-claims-artifact.yml` — remains **BLOCKED** pending **`OD-6`**);
- Does **not** authorize **final D5 operational acceptance** (`OD-7`);
- Does **not** authorize **program deployment, initialization, funding, simulation, or on-chain transactions**;
- Does **not** authorize **reading, printing, copying, or modifying secrets** or **changing GitHub repository rulesets/branch protections**.

---

## 5. Remaining Independent Prerequisites (Deliberately Left Open)

Closing parameter fixation under `OD-4` does **not** close Phase 0 of [`../ops/d5-run-preparation/run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md). The following independent prerequisites remain open and must be satisfied under their own governing records before a genuine D5 producer run can be authorized or accepted:

| Item | Precondition / Blocker | Status |
|---|---|---|
| `OD-1` / `BL-04` (`RC-0.1`) | Independent agent-reviewer qualification closure, external assessment, and operational verification of `GraveYield / D5 / Evidence Archive` + separate encrypted backup | **PARTIALLY VERIFIED** (not closed) |
| `OD-2` / `BL-02` (`RC-0.2`) | Helius / Alchemy provider infrastructure-independence residual risk (`GY-D5-OD2-RESOLUTION-001.md` / `DR-008`) | **`OWNER-RESOLVED`** (`BL-02`: **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**; infrastructure independence **`UNVERIFIED`**; attestations & independent assessment **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**) |
| `RC-0.3` (`BL-02`, `BL-03`) | Live workflow secret reconciliation (including `GY_CLAIMS_GITHUB_TOKEN` disposition) and fail-closed secret-presence verification only (no credential readback) | **UNVERIFIED** |
| `OD-8` / `BL-03` (`RC-0.4`) | Effective `graveyield-protocol` `main` repository ruleset / branch-protection verification (read-only; no unauthorized ruleset changes) | **UNVERIFIED** |
| `OD-3` / `BL-05` (`RC-0.5`) | Complete FISHIN/WSOL LP-holder inventory, custody reconciliation, and owner-approved + independently reviewed `gy.sink-ledger.v1` exclusion ledger (dedicated single-signature treasury selection preserved and not reopened) | **OPEN / UNVERIFIED** |
| `BL-06` (`RC-0.7`) | `GY-OPS-RB-05` locker screening executed and independently reviewed (`gy.locker-screening.v2` with complete independent-agent `reviewer_attestation`) | **OPEN / UNVERIFIED** |
| `OD-5` / `BL-01` (`RC-0.8`) | Explicit separate owner authorization to dispatch the genuine D5 producer run (`claims-snapshot.yml` on `main`) | **BLOCKED** |
| `OD-6` / `BL-08` (`RC-0.9`) | Separate owner authorization for exact-byte immutable publication (`publish-claims-artifact.yml`, after gates 1–5 have evidence) | **BLOCKED** (deferred) |
| `OD-7` | Final D5 operational acceptance after independent agent review of the complete 9-gate evidence bundle | **BLOCKED** (post-run) |

---

## 6. Provenance and Consistency Verification

- **Cross-repository consistency check (read-only, zero RPC):** All six on-chain identifiers in Section 2 (`pool`, `amm`, `base_mint`, `quote_mint`, `lp_mint`, and Classic SPL Token `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`) were verified verbatim against `GraveYield/grave-indexer` `main @ ceaea7dfc88496ed6b023ee3a25b0b08fd8139dc` (`scripts/d1/README.md`, `scripts/d1/d1_fishin_ro_001.mjs`, `docs/ops/d1-fishin-ro-001/D-1-FISHIN-RO-001-EXT-01-authorization-2026-12-10.md`, and `docs/ops/d1-fishin-ro-001/EXT-01-operator-execution-runbook.md`). Zero parameter conflicts were found.
- **Historical record preservation:** All prior decision records (`DR-001`–`DR-006`, `GY-D5-OWNER-DECISIONS-001.md`, `GY-D5-AGENT-REVIEW-001.md`, `GY-D5-TRACK-B-001`, `GY-D5-TRACK-B-002.md`) and all protocol invariants (`C1`–`C6`, `40% / 40% / 20%` settlement split, non-expiring LP-holder claims, `D-04` stranded Salvor leaf, no protocol token/NFT/points/staking/airdrop) are preserved untouched.
