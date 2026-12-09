# GY-D5-OWNER-DECISIONS-001 — Consolidated D5 Owner-Settled Decisions Record

- **Decision ID:** `GY-D5-OWNER-DECISIONS-001`
- **Register entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-005`)
- **Date:** 2026-12-09 (UTC+8)
- **Status:** **OWNER-SETTLED DECISIONS RECORDED (Operational Verification, Evidence, and Execution Gates Remain Open)**
- **Execution Classification:** Category A only (documentation & governance record — zero public-cluster interaction)
- **Governing baseline inspected:** `GraveYield/graveyield-protocol` `main @ 90a9d8bae30f48e92773c883a7ee76ac9c80bcdb`
- **Companion records (preserved untouched):**
  - [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) (Independent agent-review amendment, D5 Gate 9, rev 2)
  - [`../ops/d5-run-preparation/rpc-provider-allocation.md`](../ops/d5-run-preparation/rpc-provider-allocation.md) (`GY-D5-TRACK-B-001`, RPC provider allocation)
  - [`GY-D5-TRACK-B-002.md`](GY-D5-TRACK-B-002.md) (`DR-004`, Approved C2 oracle decision & Pyth Testnet workstream)
  - [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) (Pyth Testnet engineering design plan)
  - [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md) (D5-to-Testnet readiness & sequencing reconciliation)
  - [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) (D5 blocker register & Track A–E closure plan)

> **Historical Record Preservation & Record-ID Hygiene Notice:**
> This record consolidates the owner-settled D5 governance decisions as of
> 2026-12-09 so they do not need to be repeatedly re-established across sessions
> or companion documents. It **preserves all existing decision IDs and
> historical records unchanged** (`DR-001`–`DR-004`, `GY-D5-AGENT-REVIEW-001`,
> `GY-D5-TRACK-B-001`, `GY-D5-TRACK-B-002`, `GY-TN-PYTH-001`,
> `GY-TN-READINESS-001`, and historical PR #135). In particular, this record
> does **not** silently renumber `GY-D5-TRACK-B-002`: the pre-existing ID
> collision between [`../ops/pyth-oracle-integration.md`](../ops/pyth-oracle-integration.md) /
> [`GY-D5-TRACK-B-002.md`](GY-D5-TRACK-B-002.md) and
> [`../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md`](../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md)
> remains flagged exactly as documented in `DR-004` pending a separate
> owner-approved hygiene update.

---

## 1. Summary of Owner-Settled Decisions (2026-12-09)

| Item | Settled Owner Decision | Current Status | Open Requirements / Remaining Gaps |
|---|---|---|---|
| **OD-1 (Reviewer Appointment)** | **Gemini Neon 4** is formally appointed as the independent D5 reviewer under [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) (rev 2). | **APPOINTMENT SETTLED** (full OD-1/BL-04 closure **OPEN**) | Qualification and independence evidence for Gemini Neon 4 remain to be documented before OD-1/BL-04 is fully evidenced and before RB-05 screening or D5 bundle review can qualify as passed. |
| **OD-1 (Evidence Archive)** | Primary archive: Google Drive **`GraveYield / D5 / Evidence Archive`**; minimum **two-year retention**; **SHA-256 manifest** per frozen bundle; **dated run folders**; **separate encrypted backup**. | **POLICY SETTLED** (retention-baseline reconciliation & operational verification **OPEN**) | Owner clarification remains **OPEN** on whether the minimum two-year policy supersedes the older RB-05 baseline (`certification lifetime + >=2 years`) or whether `certification lifetime + >=2 years` remains applicable. Archive folder provisioning, access controls, SHA-256 manifest workflow, and separate encrypted backup restoration/integrity verification remain operationally **UNVERIFIED**. |
| **OD-2 (RPC Provider Selection)** | **Helius** for the Rust snapshot producer (`SNAPSHOTTER_RPC_URL`); **Alchemy** for independent revalidation (`GY_REVALIDATION_RPC_URL`). | **PROVIDER SELECTION SETTLED** (independence & secrets **UNVERIFIED**) | Written provider-infrastructure independence attestation (BL-02: owner-required fields in `provider-independence-attestation-DRAFT.md` + independent review) and all five required `RC-0` secret placements (`SNAPSHOTTER_RPC_URL` in both repos, `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN`, `GY_CLAIMS_GITHUB_TOKEN`; presence gates only, no value readback) remain **UNVERIFIED**. |
| **C2 / Pyth Direction** | **`ORACLE-001`** (168-byte Ed25519 first-swap launch-price attestation, >=9,900 bps collapse) remains the current C2 mechanism. **Pyth** is a planned Testnet engineering workstream, not a current C2 dependency. | **C2 DIRECTION SETTLED** (`DR-004` / `GY-D5-TRACK-B-002`; Pyth Testnet technical decisions **OPEN**) | Zero Pyth dependency today. Pyth Testnet design decisions (`PYTH-OD-1` through `PYTH-OD-4`) remain open in [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md) for post-D5 Testnet evaluation. |
| **Testnet Sequencing (`TN-D-6`)** | **D5 operational acceptance first, then Testnet.** Testnet is **not skipped**. | **SEQUENCING SETTLED** (`TN-D-6 = Option 2`) | All public Testnet activity (`Category B-RO` and `Category B-SC`, Scope A deployment/init, `TN-D-1`–`TN-D-5`) remains **HELD** until D5 operational acceptance (`OD-7`) closes. |

---

## 2. Detailed Decision Records & Verification Boundaries

### 2.1 OD-1 — Independent D5 Reviewer Appointment (Gemini Neon 4)

- **Settled decision:** The protocol owner formally appoints **Gemini Neon 4** as the independent D5 reviewer for RB-05 locker-screening review (`gy.locker-screening.v2`) and D5 evidence-bundle review (Gate 9), operating under [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) (rev 2).
- **Mandatory independent-agent constraints preserved:**
  - Separate reviewer identity, separate fresh-context invocation, read-only evidence access, independent re-derivation of verifiable checks, and reproducible structured attestation per [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) §2 and §5.
  - `reviewer_kind` is fixed to `independent-agent`; agent review is never represented as a human signature or personal certification, and an agent verdict does not substitute for owner approval.
- **What remains OPEN (not closed by this record):**
  - Documenting **Gemini Neon 4's qualification and independence basis** (model/version configuration, fresh-context isolation boundary, read-only credential posture, and separation from any producer/operator invocation).
  - Executing the actual RB-05 screening review (`BL-06`) and D5 evidence-bundle review (`BL-11`) once genuine run evidence exists.
  - Recording this appointment does **not** constitute a completed review, reviewer attestation, or closure of D5 Gate 9.

### 2.2 OD-1 Archive — D5 Evidence Archive & Retention Arrangement

- **Settled decision:** The protocol owner establishes the following D5 evidence-bundle retention and archival design:
  1. **Primary archive location:** Google Drive folder **`GraveYield / D5 / Evidence Archive`**.
  2. **Minimum retention period:** **at least two (2) years** (owner-selected retention policy).
  3. **Integrity manifest:** a **SHA-256 manifest** recorded per frozen evidence bundle (aligned with [`../ops/d5-run-preparation/evidence-bundle-template.md`](../ops/d5-run-preparation/evidence-bundle-template.md) and `MANIFEST.template.json`).
  4. **Folder organization:** **dated run folders** separating each run's frozen bundle.
  5. **Redundancy:** a **separate encrypted backup** independent of the primary Google Drive archive.
- **Retention-baseline distinction (OPEN — not silently reconciled):**
  - The existing D5 blocker-closure and RB-05 retention precedent in [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) (§3 Gate 9, §5 OD-1; citing `GY-OPS-RB-05.md:153`) specifies **`certification lifetime + >=2 years`**.
  - A standalone minimum two-year retention period is **not necessarily equivalent** to `certification lifetime + >=2 years`. This record preserves the owner-selected minimum two-year policy without claiming equivalence to the older RB-05 baseline. Whether the owner-selected two-year minimum supersedes the `certification lifetime + >=2 years` baseline or whether `certification lifetime + >=2 years` remains applicable requires explicit owner clarification and remains **OPEN**.
- **What remains OPEN (operational verification required):**
  - Explicit owner clarification of the retention-baseline relationship above (`>=2 years` vs. `certification lifetime + >=2 years`).
  - Operational verification of the Google Drive folder structure, access-control / immutability discipline, copy-out and SHA-256 manifest generation procedure, and encrypted backup creation/recovery check remains **OPEN / UNVERIFIED**.
  - Selecting the archive design does **not** close the retention operational check or satisfy Gate 9.

### 2.3 OD-2 — RPC Provider Allocation (Helius & Alchemy)

- **Settled decision (reaffirmed from `GY-D5-TRACK-B-001`):**
  - **Helius** is assigned as the Solana mainnet-beta RPC provider for the Rust `grave-snapshotter` production snapshot producer, configured via Actions secret **`SNAPSHOTTER_RPC_URL`**.
  - **Alchemy** is assigned as the Solana mainnet-beta RPC provider for independent state revalidation in `grave-indexer`, configured via Actions secret **`GY_REVALIDATION_RPC_URL`**.
  - Provider roles are not interchangeable without prior owner approval; secrets are referenced by **name only** (never values, keys, or credential-bearing URLs).
- **Cross-repository operational note (`RC-0`):** Per [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md) §4 (`RC-0`), `SNAPSHOTTER_RPC_URL` must be provisioned on both `GraveYield/graveyield-protocol` (producer) and `GraveYield/grave-indexer` (fail-closed production endpoint-independence guard in `publish-claims-artifact.yml`), alongside `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN`, and `GY_CLAIMS_GITHUB_TOKEN`.
- **What remains UNVERIFIED (not closed by provider selection):**
  - **Provider-infrastructure independence (`BL-02`):** *"Selection is not independence."* Completing the `OWNER-REQUIRED` fields in [`../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md`](../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md) (account/plan tier, shared vs. dedicated node posture, independence basis) and obtaining independent review remain **UNVERIFIED**. Shared upstream infrastructure is not ruled out by provider naming alone.
  - **Secret provisioning (`RC-0`):** All **five** required `RC-0` secret placements defined in [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md) §4 remain **UNVERIFIED** and must be verified strictly through approved fail-closed workflow presence gates, without reading back or disclosing credential values:
    1. `SNAPSHOTTER_RPC_URL` in `GraveYield/graveyield-protocol`
    2. `SNAPSHOTTER_RPC_URL` in `GraveYield/grave-indexer`
    3. `GY_REVALIDATION_RPC_URL` in `GraveYield/grave-indexer`
    4. `GY_CLAIMS_PRODUCER_TOKEN` in `GraveYield/grave-indexer`
    5. `GY_CLAIMS_GITHUB_TOKEN` in `GraveYield/grave-indexer`

### 2.4 C2 Oracle Mechanism & Pyth Testnet Workstream

- **Settled decision (reaffirmed from `DR-004` / [`GY-D5-TRACK-B-002.md`](GY-D5-TRACK-B-002.md)):**
  - **`ORACLE-001` remains the current Criterion 2 (C2) mechanism:** protocol-configured 168-byte Ed25519 first-swap launch-price attestations (`ProtocolConfig.launch_price_oracle`, `record_launch_price`, init-once `LaunchPrice` PDA) enforcing a price decline of at least **9,900 basis points (99%)**.
  - **Pyth is not a current C2 dependency.** Zero Pyth code, account types, or feed dependencies exist in the current implementation. Historical Whitepaper v4.0 / v3.0 prose describing Pyth as an active C2 dependency remains superseded.
  - **Pyth is a planned Testnet-phase engineering workstream** governed by [`../testnet/GY-TN-PYTH-001.md`](../testnet/GY-TN-PYTH-001.md), where technical decisions `PYTH-OD-1` through `PYTH-OD-4` (role, assets/feeds, policy parameters, integration path) remain **OPEN** pending post-D5 Testnet evaluation and separate owner approval. Any future change to on-chain C2 requires a separate owner-approved revision of [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md).

### 2.5 Testnet Sequencing (`TN-D-6 = Option 2`)

- **Settled decision:** **D5 operational acceptance comes first, followed by Testnet. Testnet is not skipped.**
- **Locked sequence (matching [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md)):**
  `Devnet (recorded smoke test) → D5 Operational Acceptance (OD-7) → Testnet Scope A → Testnet Scope B → Scope C Reassessment → Local Mainnet-Fork M1 Validation`
- **Sequencing boundaries preserved:**
  - All public Testnet work (`Category B-RO` and `Category B-SC`, Scope A deployment/initialization, `TN-D-1` through `TN-D-5`, and Pyth Testnet integration) remains **HELD** until D5 operational acceptance (`OD-7`) closes.
  - Under `TN-D-6 = Option 2`, only strictly local, read-only `Category A` preparation/inspection (zero public-cluster RPC calls, including from CI) is permitted prior to `OD-7`.
  - Testnet validation remains a required phase after D5 and before final progression; it is deferred behind D5, **not** omitted.

---

## 3. D5 Operational Acceptance Status & Remaining Open Track B/C Items

Documenting these owner-settled decisions does **not** alter the D5 operational acceptance gate status:

- **D5 Gate Status:** **`0 of 9` gates fully passed** (`0` Verified / `6` Partially verified / `2` Not verified / `1` Not verified/Blocked), per [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) and [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md).
- **Still open before any genuine D5 producer run (`OD-5`) can be authorized:**
  - `OD-1` evidence completion: Gemini Neon 4 qualification/independence record, owner clarification of the retention baseline (`>=2 years` vs. RB-05 `certification lifetime + >=2 years`), and operational verification of `GraveYield / D5 / Evidence Archive` + separate encrypted backup.
  - `OD-2` / `BL-02`: completed written provider-independence attestation + independent review.
  - `OD-3` / `BL-05`: governed per-pool `gy.sink-ledger.v1` exclusion ledger (or explicit-empty ledger) with owner approval (`D-04-D`) and independent review.
  - `OD-4` / `BL-07`: complete governed run-parameter confirmation (`pool`, `amm`, `lp_mint`, token program, `confirmed` or `finalized` commitment).
  - `OD-8` / `BL-03`: owner audit and confirmation that effective `main` repository rulesets satisfy D5 run-day controls.
  - `RC-0`: provisioning verification of all five required secret placements (`SNAPSHOTTER_RPC_URL` in both `graveyield-protocol` and `grave-indexer`, plus `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN`, and `GY_CLAIMS_GITHUB_TOKEN` in `grave-indexer`) via fail-closed workflow presence gates only (no credential readback).
  - `BL-06`: RB-05 locker screening execution with `gy.locker-screening.v2` independent-agent attestation.

---

## 4. Preserved Invariants & Explicit Non-Authorization Statement

This decision record **preserves unchanged**:
- All six conjunctive eligibility criteria (`C1`–`C6`) and default thresholds;
- The exact `40% / 40% / 20%` settlement split and non-expiring pro-rata LP-holder claims;
- The stranded/unclaimed Salvor LP-holder leaf policy (`D-04` / P2);
- No protocol token, NFTs, points, staking, or airdrop layer;
- All nine D5 operational acceptance gates (`0 of 9` currently passed);
- All existing decision IDs and historical records (`DR-001`–`DR-004`, `GY-D5-AGENT-REVIEW-001`, `GY-D5-TRACK-B-001`, `GY-D5-TRACK-B-002`, `GY-TN-PYTH-001`, `GY-TN-READINESS-001`, and [`../M1_EXECUTION_SPEC.md`](../M1_EXECUTION_SPEC.md)).

**Explicit Non-Authorization Statement:**
Recording these owner-settled decisions is strictly **Category A** governance
documentation. These decisions do **not** close any D5 operational acceptance
gate and do **not** authorize:

1. **Public RPC activity** on Solana Mainnet or Testnet (including `Category B-RO` / `TN-D-1` or `D-1-FISHIN-RO-001`);
2. **Program deployment or initialization** on any cluster (`Category B-SC` or Mainnet);
3. **On-chain transactions** or state-changing operations of any kind;
4. **D5 producer workflow dispatch** (`claims-snapshot.yml` — retains separate authorization gate **`OD-5`**);
5. **Exact-byte immutable artifact publication** (`publish-claims-artifact.yml` — retains separate authorization gate **`OD-6`**);
6. **Final D5 operational acceptance** (`GY_D6_D5_ACCEPTANCE_REF` — retains separate authorization gate **`OD-7`**).

Every action above retains its separate, explicit owner-authorization gate.
