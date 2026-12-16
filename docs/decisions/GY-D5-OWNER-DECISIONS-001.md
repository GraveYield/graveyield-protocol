# GY-D5-OWNER-DECISIONS-001 — Consolidated D5 Owner-Settled Decisions Record

- **Decision ID:** `GY-D5-OWNER-DECISIONS-001`
- **Register entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-005`)
- **Date:** 2026-12-09 (UTC+8)
- **Status:** **OWNER-SETTLED DECISIONS RECORDED (Operational Verification, Evidence, and Execution Gates Remain Open)**
- **Execution Classification:** Category A only (documentation & governance record — zero public-cluster interaction)
- **Governing baseline inspected:** `GraveYield/graveyield-protocol` `main @ 90a9d8bae30f48e92773c883a7ee76ac9c80bcdb`
- **Append-only addendum (`DR-006`, 2026-12-10):** See [§5](#5-addendum--owner-approved-d5-decisions-2026-12-10-dr-006)
- **Append-only addendum (`DR-009`, 2026-12-16):** See [§8](#8-addendum--od-1-owner-evaluation-and-closure-2026-12-16-dr-009) (full record: [`GY-D5-OD1-CLOSURE-001.md`](GY-D5-OD1-CLOSURE-001.md)) (inspected at `GraveYield/graveyield-protocol` `main @ 2387ea922148f107d450165878c6d709e6e3ff5f`). Historical §§1–7 below remain untouched.
- **Append-only addendum (`DR-008`, 2026-12-11):** See [§7](#7-addendum--od-2-owner-acceptance-of-provider-infrastructure-residual-risk-2026-12-11-dr-008) (full record: [`GY-D5-OD2-RESOLUTION-001.md`](GY-D5-OD2-RESOLUTION-001.md)) (inspected at `GraveYield/graveyield-protocol` `main @ ec5efd7e12dfaadec661633804bbe5ee81de76b4`, after PR #144 `61b22ae715f18cd66c7986288f1eb97c9ca28050`). Sections §§1–4 below preserve the original 2026-12-09 (`DR-005`, PR #144) record untouched for historical auditability.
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

---

## 5. Addendum — Owner-Approved D5 Decisions (2026-12-10, `DR-006`)

- **Register entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-006`)
- **Approval Date:** 2026-12-10 (UTC+8)
- **Baseline Inspected:** `GraveYield/graveyield-protocol` `main @ ec5efd7e12dfaadec661633804bbe5ee81de76b4` (historical `DR-005` baseline merged in PR #144 at `61b22ae715f18cd66c7986288f1eb97c9ca28050` preserved untouched in §§1–4 above)
- **Execution Classification:** Category A only (documentation and governance record — zero public-cluster interaction, zero operational authorization)

### Status Taxonomy Used in This Addendum

| Label | Meaning |
|---|---|
| **OWNER APPROVED** | Explicit governance decision approved by the protocol owner on the stated date; does not by itself satisfy operational verification or execution gates. |
| **SELECTED** | Candidate, provider, reviewer, or parameter chosen by the owner; selection alone does not establish verification, independence, or execution approval. |
| **VERIFIED** | Directly established by primary repository, workflow, or independent audit evidence. |
| **PARTIALLY VERIFIED** | Governance selection or implementation/preparatory controls exist, while operational evidence, independence proof, or live verification remains incomplete. |
| **UNVERIFIED** | Required evidence, operational configuration, enumeration, or attestation has not yet been produced or independently checked. |
| **BLOCKED** | Action or gate cannot proceed until prerequisite evidence and/or separate explicit owner authorization is recorded. |

### Summary of 2026-12-10 Approved Owner Decisions (`DR-006`)

| Item | Approved Owner Decision (2026-12-10) | Governance Status | Verification / Execution Status |
|---|---|---|---|
| **OD-1 (Independent D5 Reviewer)** | **Gemini Agent** supersedes **Neon 4** (historically appointed 2026-12-09 under `DR-005` / PR #144) as the current owner-designated independent D5 reviewer. | **OWNER APPROVED** / **SELECTED** | **UNVERIFIED** (qualification evidence, independence evidence, and actual review not yet complete; cannot approve D5 on owner's behalf) |
| **OD-1 (Evidence Retention)** | Adopt stricter rule: retain D5 certification evidence for **certification lifetime plus at least two additional years**; preserve `GraveYield / D5 / Evidence Archive`, SHA-256 manifest, dated run folders, and separate encrypted backup. | **OWNER APPROVED** | **UNVERIFIED** (archive configuration, access controls, manifest execution, and encrypted backup verification not yet completed) |
| **OD-2 (RPC Provider Allocation)** | Retain existing allocation: **Helius** (snapshot producer, `SNAPSHOTTER_RPC_URL`) and **Alchemy** (independent RPC revalidator, `GY_REVALIDATION_RPC_URL`). Provider selection is not reopened. | **OWNER APPROVED** / **SELECTED** | **PARTIALLY VERIFIED** (provider selection settled; underlying infrastructure independence and shared-upstream exclusion remain **UNVERIFIED**) |
| **OD-3 (FISHIN/WSOL Pool Accounting)** | Record **FISHIN/WSOL** as the settled initial salvage candidate; next accounting work must produce an independently reviewable per-pool `gy.sink-ledger.v1` reconciling every LP-token holding account, balance, authority/program, custody classification, and exclusions. | **OWNER APPROVED** / **SELECTED** | **UNVERIFIED** (LP-holder inventory, custody investigation, and exclusion ledger not yet complete; public Mainnet RPC investigation **BLOCKED** pending separate authorization) |
| **OD-4 (Production Snapshot Commitment)** | Approve **`finalized`** as the commitment level for the D5 production snapshot. | **OWNER APPROVED** / **SELECTED** | **UNVERIFIED** / **BLOCKED** (exact pool, AMM program, LP mint, token program, and run parameters still **UNVERIFIED**; producer dispatch `OD-5` remains **BLOCKED**) |
| **GitHub Controls (`OD-8`) & Secrets (`RC-0`)** | Verify effective GitHub ruleset/branch-protection posture without modifying rulesets; reconcile live workflow secret requirements before provisioning; fail-closed presence checks only; preserve `GY_CLAIMS_GITHUB_TOKEN` discrepancy until reconciled. | **OWNER APPROVED** (preparation direction) | **UNVERIFIED** (effective `OD-8` ruleset confirmation and `RC-0` secret reconciliation/presence checks not yet complete; ruleset modification and secret provisioning **BLOCKED** without separate authorization) |

### 5.1 OD-1 — Independent D5 Reviewer (Gemini Agent Supersedes Neon 4)

- **Decision (`OWNER APPROVED` / `SELECTED`, 2026-12-10):**
  - **Gemini Agent** supersedes **Neon 4** (recorded as **Gemini Neon 4** in `DR-005` / PR #144 on 2026-12-09) as the current owner-designated independent D5 reviewer under [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) (rev 2).
  - **Historical record preserved:** Neon 4's prior 2026-12-09 appointment in §§1–2.1 and `DR-005` (PR #144, `61b22ae`) is preserved untouched as part of the historical governance audit trail.
- **Mandatory review requirements:**
  - Fresh review context isolated from prior producer/operator sessions.
  - Read-only access to the frozen evidence bundle.
  - Strict separation from the producer and evidence-preparation process.
  - Structured written review explicitly identifying **passed**, **failed**, and **unverified** requirements (aligned with `GY-D5-AGENT-REVIEW-001.md` §2 and §5, `reviewer_kind = "independent-agent"`).
  - **Model/version and invocation attestation:** Because Gemini Agent's underlying model will evolve over time, every D5 review attestation under `GY-D5-AGENT-REVIEW-001.md` (rev 2, §5) must explicitly record `agent_identity`, the exact `agent_model_version`, the fresh `reviewer_invocation_identity`, the `review_procedure` (name, version, and digest), and the `evidence_bundle_digest_sha256` and `evidence_artifact_digests[]` reviewed.
  - **Authority boundary:** The reviewer **cannot approve D5 on the owner's behalf**; final D5 acceptance remains solely an owner decision (`OD-7`).
- **Verification boundary (`UNVERIFIED`):**
  - The owner's appointment decision is **OWNER APPROVED**.
  - The review itself, Gemini Agent's qualification evidence, and its independence evidence are **UNVERIFIED** and not yet complete. Appointing Gemini Agent does **not** satisfy `BL-04`, `BL-06`, `BL-11`, or D5 Gate 9.

### 5.2 OD-1 (Evidence Retention) — Stricter Retention Rule Adopted

- **Decision (`OWNER APPROVED`, 2026-12-10):**
  - The owner adopts the stricter retention rule: **retain D5 certification evidence for the certification lifetime plus at least two additional years**.
  - This resolves the open retention-baseline reconciliation flagged in `DR-005` §2.2 in favor of the stricter [`../ops/GY-OPS-RB-05.md`](../ops/GY-OPS-RB-05.md) (`certification lifetime + >=2 years`) standard rather than a standalone two-year minimum.
- **Preserved archive arrangements (`OWNER APPROVED`):**
  - Primary archive: **`GraveYield / D5 / Evidence Archive`** in the owner's Google Drive.
  - **SHA-256 manifest** for every frozen evidence bundle.
  - **Dated run folders** isolating each run's frozen bundle.
  - **Separate encrypted backup** independent of the primary Google Drive archive.
- **Verification boundary (`UNVERIFIED`):**
  - The retention policy decision is **OWNER APPROVED**.
  - Operational setup, access controls, SHA-256 manifest workflow execution, and encrypted backup configuration/recovery verification remain **UNVERIFIED**. This record does **not** claim that the archive or backup has been configured or verified.

### 5.3 OD-2 — RPC Provider Allocation (Helius & Alchemy Retained)

- **Decision (`OWNER APPROVED` / `SELECTED`, 2026-12-10):**
  - Retain the existing owner-selected RPC provider allocation (reaffirming `GY-D5-TRACK-B-001` and `DR-005`):
    - **Helius**: snapshot producer (`SNAPSHOTTER_RPC_URL`).
    - **Alchemy**: independent RPC revalidator (`GY_REVALIDATION_RPC_URL`).
  - Provider selection is **settled** and is not reopened; no provider switch or plan upgrade is proposed or authorized here.
- **Distinction between provider selection and infrastructure independence (`PARTIALLY VERIFIED` / `UNVERIFIED`):**
  - Helius and Alchemy are separate competing RPC providers (**VERIFIED** at company level per `GY-D5-TRACK-B-001` §3.1).
  - Their underlying **infrastructure independence has not yet been established** (**UNVERIFIED**).
  - Shared upstream infrastructure, validator pools, peering, or subcontractor dependencies have **not been ruled out**.
  - Commercial competition alone does **not** prove infrastructure independence. Any unknowns must remain explicitly documented as **UNVERIFIED** until the written provider-independence attestation (`BL-02`, [`../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md`](../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md)) is completed and independently reviewed.

### 5.4 OD-3 — FISHIN/WSOL Pool Accounting & Sink Ledger Requirements

- **Decision (`OWNER APPROVED` / `SELECTED`, 2026-12-10):**
  - **FISHIN/WSOL** is recorded as the settled initial salvage candidate.
- **Required next accounting work (`UNVERIFIED` / pending):**
  - Identify and reconcile:
    1. Every LP-token holding account;
    2. Each account's raw LP-token balance;
    3. The controlling authority or program;
    4. The account's custody classification;
    5. Any burn, locker, protocol-controlled, treasury-related, or other exclusion classification;
    6. Evidence supporting each classification and exclusion.
  - Produce an independently reviewable per-pool **`gy.sink-ledger.v1`** exclusion ledger.
  - If no qualifying exclusion accounts exist, the ledger must explicitly document that result with supporting evidence (explicit-empty ledger under `D-04-D`).
- **Verification boundary (`UNVERIFIED` / `BLOCKED`):**
  - Candidate selection is **OWNER APPROVED** / **SELECTED**.
  - The LP-holder inventory, custody investigation, and exclusion ledger are **UNVERIFIED** and not yet complete. No account classifications are invented here, and no holder enumeration has occurred. Public Mainnet RPC investigation of FISHIN/WSOL remains **BLOCKED** pending separate owner authorization (`D-1-FISHIN-RO-001`).

### 5.5 OD-4 — Production Snapshot Commitment (`finalized`)

- **Decision (`OWNER APPROVED` / `SELECTED`, 2026-12-10):**
  - **`finalized`** is approved as the commitment level for the D5 production snapshot.
- **Verification & execution boundary (`UNVERIFIED` / `BLOCKED`):**
  - The exact pool address, AMM program, LP mint, token program, and all other production run parameters remain **UNVERIFIED** and must be verified and documented in a governed run-parameter record before any producer dispatch.
  - Approval of the `finalized` commitment level does **not** authorize executing the snapshot; producer workflow dispatch remains **BLOCKED** behind separate explicit owner authorization (`OD-5`).

### 5.6 GitHub Controls (`OD-8`) & Secret Requirements (`RC-0`)

- **Decision (`OWNER APPROVED` preparation direction, 2026-12-10):**
  - Verify the effective GitHub repository ruleset and branch-protection posture (`OD-8`).
  - Do **not** modify repository rulesets without separate owner authorization.
  - Reconcile the actual workflow secret requirements against the live workflow definitions before provisioning any secrets (`RC-0`).
  - Use **fail-closed secret-presence checks only**.
  - **Never** read back, display, log, or commit secret values.
- **Preserved `GY_CLAIMS_GITHUB_TOKEN` discrepancy (`UNVERIFIED` / open reconciliation):**
  - As documented in [`../ops/d5-run-preparation/run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md) (Amendment note, 2026-12-05, rev 3), no live workflow currently references a repository secret literally named `GY_CLAIMS_GITHUB_TOKEN` (`publish-claims-artifact.yml` declares `permissions: contents: write` and falls back to the automatic `GITHUB_TOKEN`), whereas older `RC-0` checklists list five secret placements including `GY_CLAIMS_GITHUB_TOKEN`.
  - This discrepancy is explicitly preserved until the live workflow definitions are reconciled. An unnecessary secret must **not** be provisioned based solely on an outdated checklist.
- **Verification boundary (`UNVERIFIED` / `BLOCKED`):**
  - Effective `OD-8` ruleset confirmation and `RC-0` secret reconciliation/presence verification remain **UNVERIFIED**. Ruleset modifications and secret provisioning remain **BLOCKED** pending separate authorization.

### 5.7 D5 Gate Status & Outstanding Operational Requirements (Unchanged)

- **D5 Operational Acceptance Gate Status:** **`0 of 9` gates fully passed** (`0` Verified / `6` Partially verified / `2` Not verified / `1` Not verified/Blocked). No D5 gate is marked passed by `DR-006`.
- **Outstanding requirements before any genuine D5 producer run (`OD-5`):**
  - `OD-1` / `BL-04`: Gemini Agent qualification and independence evidence; operational setup and verification of `GraveYield / D5 / Evidence Archive` and the separate encrypted backup.
  - `OD-2` / `BL-02`: Completed written Helius/Alchemy infrastructure-independence attestation (`OWNER-REQUIRED` fields + independent review).
  - `OD-3` / `BL-05`: Complete FISHIN/WSOL LP-holder inventory, custody reconciliation, and independently reviewed per-pool `gy.sink-ledger.v1` (or explicit-empty ledger with supporting evidence) with owner approval (`D-04-D`).
  - `OD-4` / `BL-07`: Verified and documented exact pool, AMM program, LP mint, token program, and remaining run parameters (paired with approved `finalized` commitment).
  - `OD-8` / `BL-03`: Owner verification and confirmation of effective GitHub ruleset/branch-protection posture (without unauthorized ruleset changes).
  - `RC-0`: Reconciliation of live workflow secret requirements (including `GY_CLAIMS_GITHUB_TOKEN` disposition) and fail-closed secret-presence verification only (zero credential readback).
  - `BL-06`: Execution and independent-agent review of `GY-OPS-RB-05` locker screening (`gy.locker-screening.v2`).
  - Separate execution authorizations: `OD-5` (producer dispatch), `OD-6` (exact-byte publication), and `OD-7` (final D5 acceptance).

### 5.8 Preserved Invariants & Explicit Non-Authorization Statement (`DR-006`)

This addendum **preserves unchanged** all protocol invariants listed in §4 (C1–C6 eligibility criteria, exact `40% / 40% / 20%` settlement split, non-expiring LP-holder claims, `D-04` stranded Salvor leaf, no protocol token/NFT/points/staking/airdrop, all nine D5 gates, and all historical decision IDs `DR-001`–`DR-005` and PR #144).

**Explicit Non-Authorization Statement:**
Recording these 2026-12-10 owner decisions is strictly **Category A** documentation and governance work. It grants **no operational authorization** and does **not** authorize:

1. Public Mainnet or Testnet RPC activity (including `TN-D-1` / `Category B-RO` or `D-1-FISHIN-RO-001`);
2. Producer workflow dispatch (`OD-5`);
3. Claims artifact publication (`OD-6`);
4. Final D5 acceptance (`OD-7`);
5. Deployment, initialization, on-chain transactions, or salvage (`Category B-SC` or Mainnet);
6. Treasury transfers or wallet operations;
7. Secret provisioning or credential changes;
8. GitHub ruleset or branch-protection modifications;
9. FISHIN/WSOL LP-holder investigation using public Mainnet RPC.
---

## 6. Track B Evidence Progress Update — OD-1 & OD-2 (2026-12-10)

- **Date:** 2026-12-10 (UTC+8)
- **Baseline Inspected:** `GraveYield/graveyield-protocol` `main @ a20cbf34a7032622bfbe02f0ee5c51d019ce091a` and `GraveYield/grave-indexer` `main @ 3274b2f360a69b2d28a8f403a4c4725be5251ddc` (Track A `CLOSED`, not reopened)
- **Execution Classification:** Category A only (evidence preparation and documentation update — zero public RPC calls, zero operational authorization)
- **Historical Preservation:** Sections §§1–5 (`DR-005` and `DR-006`, including Neon 4's historical appointment and all prior records) remain untouched.
- **Consolidated Assessment & Evidence-Gap Report:** [`Track-B-Consolidated-Assessment-Report-2026-12-10.md`](../ops/d5-run-preparation/track-b/Track-B-Consolidated-Assessment-Report-2026-12-10.md) (`GY-D5-TRACK-B-ASSESSMENT-2026-12-10`)
- **Independent External Assessment:** **NOT COMPLETED** (the preparing Gemini Agent session cannot certify its own evidence package; distinct assessor or owner evaluation remains pending for both OD-1 and OD-2).

### 6.1 OD-1 / B-1 — Independent Agent Reviewer Qualification (`PARTIALLY VERIFIED`)
- **Selected Reviewer:** **Gemini Agent** (superseding Neon 4 per `DR-006` §5.1).
- **Evidence Included in PR (`GY-D5-TRACK-B-OD1-2026-12-10`, manifest: [`OD-1/MANIFEST.json`](../ops/d5-run-preparation/track-b/OD-1/MANIFEST.json)):**
  - [`od1-reviewer-qualification-record.md`](../ops/d5-run-preparation/track-b/OD-1/od1-reviewer-qualification-record.md) (`GY-D5-TRACK-B-OD1-ART-01`, `derived`)
  - [`identity-and-separation-evidence.md`](../ops/d5-run-preparation/track-b/OD-1/identity-and-separation-evidence.md) (`GY-D5-TRACK-B-OD1-ART-02`, `derived`)
  - [`fresh-context-exercise-report.md`](../ops/d5-run-preparation/track-b/OD-1/fresh-context-exercise-report.md) (`GY-D5-TRACK-B-OD1-ART-03`, `assessed` limited non-production exercise report — not a conforming §5 production attestation, SHA-256 `620d3b6595b854d09baf72977852839ec68ed5fba9f4feaf70f4ec318e8b8fba`)
  - [`read-only-access-evidence.md`](../ops/d5-run-preparation/track-b/OD-1/read-only-access-evidence.md) (`GY-D5-TRACK-B-OD1-ART-04`, `derived`)
  - [`frozen-input-manifest.json`](../ops/d5-run-preparation/track-b/OD-1/frozen-input-manifest.json) (`GY-D5-TRACK-B-OD1-ART-05`, `original`, SHA-256 `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a`)
  - [`NON-PRODUCTION-PRODUCER-CLAIM.json`](../ops/d5-run-preparation/track-b/OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json) (`GY-D5-TRACK-B-OD1-ART-06`, `original`, SHA-256 `105789e0d27f162b16cf5f2cd26d58a6aa33a37388e6931484cbfa4beed26843`)
- **Non-Production Demonstration Result:** Separate fresh-context invocation checked discretionary read-only permissions (`0555`/`0444`), recomputed all 5 input digests, executed `scripts/validate-locker-docs-schemas.py` (`119/119` checks passed), and caught `2/2` controlled discrepancies (`21315` vs `21325` bytes on `GY-D5-AGENT-REVIEW-001.md`; `118` vs `119` checks on `validate-locker-docs-schemas.py`).
- **Role & Stage Separation:** Dossier preparation and the non-production technical demonstration are separate from (a) distinct external assessor evaluation (**NOT COMPLETED**), (b) owner confirmation of OD-1 closure (**PENDING**), and (c) the eventual independent D5 Gate 9 review (**NOT STARTED / BLOCKED**).
- **Outstanding Limitations & Closure Blockers:**
  1. Exact `agent_model_version` string is unavailable inside the runtime and must be externally recorded by the operator/owner at Gate 9 invocation.
  2. Memory and personalization isolation on the owner's primary Gemini account must be enforced operationally at the actual Gate 9 review.
  3. Production Google Drive archive (`GraveYield / D5 / Evidence Archive`) read-only permissions and separate encrypted backup controls remain `UNVERIFIED` (archive not accessed).
  4. **Independent external assessment: NOT COMPLETED.** Owner confirmation of OD-1 closure remains **PENDING** (self-certification prohibited).
- **Current Decision Status:** **`PARTIALLY VERIFIED`** (NOT `CLOSED`; Gate 9 remains `NOT DEMONSTRATED`).

### 6.2 OD-2 / BL-02 — Helius / Alchemy Infrastructure Independence (`OPEN / UNVERIFIED`)
- **Locked Allocation Preserved:** Helius (`SNAPSHOTTER_RPC_URL`) producer / Alchemy (`GY_REVALIDATION_RPC_URL`) independent revalidator (`GY-D5-TRACK-B-001`, `DR-006`). Not reopened.
- **Evidence Included in PR (`GY-D5-TRACK-B-OD2-2026-12-10`, manifest: [`OD-2/MANIFEST.json`](../ops/d5-run-preparation/track-b/OD-2/MANIFEST.json)):**
  - [`request-a-helius-attestation.md`](../ops/d5-run-preparation/track-b/OD-2/request-a-helius-attestation.md) (`GY-D5-TRACK-B-OD2-ART-01`, `derived`)
  - [`request-b-alchemy-attestation.md`](../ops/d5-run-preparation/track-b/OD-2/request-b-alchemy-attestation.md) (`GY-D5-TRACK-B-OD2-ART-02`, `derived`)
- **Transmission & Response Status:** **Helius request not transmitted; Alchemy request not transmitted; 0 provider responses received.** Transmission was held because the available connected account was not the authorized GraveYield project account. Owner transmission through the authorized project account remains pending.
- **Outstanding Limitations & Closure Blockers:** Infrastructure independence is not established (different hostnames, API keys, commercial brands, or endpoint-independence code guards do not prove underlying infrastructure independence); no provider-issued written responses received; `provider-independence-attestation-DRAFT.md` §§2.1–2.2 `OWNER-REQUIRED` fields remain unpopulated; **Independent external assessment: NOT COMPLETED.**
- **Current Decision Status:** **`OPEN / UNVERIFIED`**.

### 6.3 D5 Operational Acceptance Impact
- **D5 Gate Status:** Unchanged at **`0 of 9` gates fully passed** (`0` Verified / `6` Partially verified / `2` Not verified / `1` Not verified/Blocked).
- **Non-Authorization:** This update grants zero operational authorization (`OD-5`, `OD-6`, `OD-7`, public RPC calls, deployments, and transactions remain `BLOCKED`).

---

## 7. Addendum — OD-2 Owner Acceptance of Provider Infrastructure Residual Risk (2026-12-11, `DR-008`)

- **Authoritative Decision Record:** [`GY-D5-OD2-RESOLUTION-001.md`](GY-D5-OD2-RESOLUTION-001.md) (`DR-008` in [`../DECISIONS.md`](../DECISIONS.md))
- **Approval Date:** 2026-12-11 (UTC+8)
- **Historical Preservation:** Sections §§1–6 above are preserved untouched as historical records.
- **Decision Summary:** The protocol owner explicitly resolves **`OD-2`** by accepting the residual risk that **Helius** (`SNAPSHOTTER_RPC_URL` in `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer`) and **Alchemy** (`GY_REVALIDATION_RPC_URL` in `GraveYield/grave-indexer`) may share underlying infrastructure or upstream dependencies. No provider replacement, plan upgrade, endpoint change, or credential rotation is authorized.
- **Waiver & Status Distinctions:** Written provider-infrastructure attestations and an independent assessment of underlying provider infrastructure independence are **waived as prerequisites for `OD-2` acceptance** under the current D5 profile (superseding only those `OD-2` / `BL-02` attestation prerequisites for Gate 3). **`OD-2`** is **`OWNER-RESOLVED`** (residual infrastructure-dependency risk accepted); **`BL-02`** is **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**; provider infrastructure independence remains **`UNVERIFIED`**; provider attestations and independent infrastructure assessment are **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**; and **`D5`** operational acceptance remains **`OPEN`** at **`0/9`** gates with zero operational authorization granted.
---

## 8. Addendum — OD-1 Owner Evaluation and Closure (2026-12-16, `DR-009`)

- **Authoritative Decision Record:** [`GY-D5-OD1-CLOSURE-001.md`](GY-D5-OD1-CLOSURE-001.md) (`DR-009` in [`../DECISIONS.md`](../DECISIONS.md))
- **Disposition Record:** [`../ops/d5-run-preparation/track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md`](../ops/d5-run-preparation/track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md)
- **Decision Summary:** On 2026-12-16, the protocol owner (`sethoshi18`) evaluated the committed Track B `OD-1` qualification dossier (`GY-D5-TRACK-B-OD1-2026-12-10`) and formally closed **`OD-1` (`B-1` / `BL-04` / `RC-0.1`)** for **Gemini Agent** under the current D5 operational acceptance profile.
- **Status Distinctions & Mandatory Controls:** **`OD-1` (`B-1` / `RC-0.1`)** and **`BL-04`** are **`OWNER-CLOSED`** for Phase 0 scheduling; `GraveYield / D5 / Evidence Archive` (Google Drive, Viewer-only sharing, retention ≥ certification lifetime + 2 years) and its separate encrypted backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**; Gate 9 remains **`NOT DEMONSTRATED`**; and **`D5`** operational acceptance remains **`OPEN`** at **`0/9`** gates with zero operational authorization granted. All four Gate 9 operating controls in `GY-D5-OD1-CLOSURE-001.md` §2 are binding.
