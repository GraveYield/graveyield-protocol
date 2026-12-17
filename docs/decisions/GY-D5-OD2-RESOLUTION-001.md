# GY-D5-OD2-RESOLUTION-001 — OD-2: Provider Infrastructure Independence Residual Risk

- **Decision ID:** `GY-D5-OD2-RESOLUTION-001`
- **Decision Identifier:** `OD-2` (`B-2` / `BL-02` / `RC-0.2`)
- **Register Entry:** [`../DECISIONS.md`](../DECISIONS.md) (`DR-008`)
- **Date:** 2026-12-11 (UTC+8)
- **Status:** **`OWNER-RESOLVED`** — residual infrastructure-dependency risk accepted
- **Blocker (`BL-02`) Status:** **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**
- **Provider Infrastructure Independence:** **`UNVERIFIED`**
- **Provider Attestations:** **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**
- **Independent Infrastructure Assessment:** **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**
- **D5 Operational Acceptance:** **`OPEN`** (`0 of 9` gates passed; zero operational authorization granted)
- **Execution Classification:** Category A only (documentation and governance record — zero public RPC calls, zero workflow dispatches, zero secret readback or modification, zero operational authorization)
- **Baselines Inspected:**
  - `GraveYield/graveyield-protocol` `main @ 15268bc7fee42331b4518ab1d200e53b11a7a1ff`
  - `GraveYield/grave-indexer` `main @ c4de7f8f6e1fab37cc134549d300d0f7de6c8259`
- **Governing References:**
  - Consolidated D5 owner decisions (`DR-005` / `DR-006`): [`GY-D5-OWNER-DECISIONS-001.md`](GY-D5-OWNER-DECISIONS-001.md)
  - RPC provider allocation (`GY-D5-TRACK-B-001`): [`../ops/d5-run-preparation/rpc-provider-allocation.md`](../ops/d5-run-preparation/rpc-provider-allocation.md)
  - `OD-2` Track B disposition record: [`../ops/d5-run-preparation/track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md`](../ops/d5-run-preparation/track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md)
  - D5 run-day checklist (`RC-0.2`, `RC-0.3`): [`../ops/d5-run-preparation/run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md)
  - D5 blocker-closure plan (`BL-02`, `OD-2`, `B-2`, Gate 3): [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md)
  - D5-to-Testnet readiness matrix: [`../testnet/GY-TN-READINESS-001.md`](../testnet/GY-TN-READINESS-001.md)
  - Committed historical Roadmap v1.4 (§5.2 Gate 3): [`../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md)

---

## 1. Authoritative Owner Decision (2026-12-11)

On 2026-12-11, the protocol owner explicitly resolved **`OD-2`** by accepting the residual risk that **Helius** and **Alchemy** may share underlying infrastructure or upstream dependencies.

### 1.1 Reaffirmed Provider Allocation (Unchanged)

The owner reaffirms the existing provider allocation without change:

| Role | Provider | Secret Name | Repository Placement |
|---|---|---|---|
| Claims snapshot producer (`grave-snapshotter-cli`) | **Helius** | `SNAPSHOTTER_RPC_URL` | `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer` |
| Independent revalidation provider (`claimsRevalidationCli`) | **Alchemy** | `GY_REVALIDATION_RPC_URL` | `GraveYield/grave-indexer` |

No provider replacement, plan upgrade, endpoint change, or credential rotation is authorized by this decision.

### 1.2 Explicit Owner Acknowledgments

The protocol owner explicitly acknowledges all of the following:

1. **Different provider identities and distinct hostnames do not prove different underlying infrastructure.**
2. **Shared upstream infrastructure, validator pools, peering, or downstream subcontractor dependencies may exist** between Helius and Alchemy.
3. **Hostname-level endpoint-independence checks** (`assertRevalidationEndpointIndependence` / `revalidationEndpointIdentityKey` in `grave-indexer`, and `rc03-secret-preflight`) **are defense-in-depth controls, not proof of infrastructure independence.**
4. **Mandatory Alchemy revalidation does not prove infrastructure independence.**

### 1.3 Governance Waiver & Status Distinctions

Written provider-infrastructure attestations and an independent assessment of underlying provider infrastructure independence are **waived as prerequisites for `OD-2` acceptance** under the current D5 profile.

The following status distinctions are mandatory across all D5 governance, readiness, and evidence documents:

| Item | Mandatory Status |
|---|---|
| `OD-2` | **`OWNER-RESOLVED`** — residual infrastructure-dependency risk accepted |
| `BL-02` | **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`** |
| Provider infrastructure independence | **`UNVERIFIED`** |
| Provider attestations | **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`** |
| Independent infrastructure assessment | **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`** |
| `D5` operational acceptance | **`OPEN`** at **`0/9`** gates |

---

## 2. Roadmap & Gate 3 Governance Amendment

### 2.1 Historical Baseline (Preserved Untouched)

The committed historical Roadmap v1.4 ([`../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md) §5.2 Gate 3 — *Roadmap v1.5.1 is not yet committed in `graveyield-protocol`, and this record does not rewrite Roadmap v1.4 or fabricate Roadmap v1.5.1*) states:

> *Independent RPC revalidation: an authorized, genuinely independent RPC source revalidates the relevant state. Evidence must identify the RPC/validation context without disclosing credentials. Mocks or two aliases to the same underlying source do not establish independence.*

### 2.2 Explicit Precedence Statement & Narrow Gate 3 Amendment

Per Roadmap v1.4 §1 ("later owner-approved decisions take precedence over older roadmap wording"), this dated owner-approved amendment (`GY-D5-OD2-RESOLUTION-001` / `DR-008`, 2026-12-11) **governs only the `OD-2` / `BL-02` provider-infrastructure-independence acceptance condition for the current D5 profile**. Specifically, it supersedes **only** the part of Gate 3 that would otherwise require demonstrating underlying provider-infrastructure independence through written provider-infrastructure attestations and an independent infrastructure-independence assessment.

For the current D5 profile, the amended Gate 3 interpretation is explicitly:

1. **Owner-approved provider allocation:** The owner-approved producer/revalidator allocation is **Helius / Alchemy** (`SNAPSHOTTER_RPC_URL` / `GY_REVALIDATION_RPC_URL`).
2. **Mandatory independent revalidation:** The requirement for full independent revalidation of the actual producer artifact bytes (`claimsRevalidationCli` / `revalidate-independent` gate in `publish-claims-artifact.yml`) remains **mandatory**.
3. **Mandatory fail-closed endpoint-independence guard:** The existing endpoint-independence guard (`assertRevalidationEndpointIndependence` / `revalidationEndpointIdentityKey` in `grave-indexer`, plus `rc03-secret-preflight`) remains **mandatory and fail closed**, rejecting identical normalized hostnames or aliases.
4. **Configuration controls, not proof:** The endpoint guard and different provider hostnames are configuration controls; they do **not** prove independent underlying infrastructure.
5. **Infrastructure independence status:** Underlying provider infrastructure independence remains **`UNVERIFIED`**.
6. **Owner residual-risk acceptance:** The owner has accepted the residual infrastructure-dependency risk through **`GY-D5-OD2-RESOLUTION-001` / `DR-008`**.
7. **Waived acceptance prerequisites:** Written provider attestations and independent infrastructure assessment are no longer acceptance prerequisites for `OD-2` or the amended Gate 3 interpretation under this D5 profile (**`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**).
8. **Acceptance amendment, not technical verification:** This is an **explicit owner-approved acceptance amendment**, not technical verification of infrastructure independence. Evidence must continue to identify the safe RPC/validation context (`endpoint_kind`: `public-rpc` or `private-rpc`, and provider names) without disclosing credentials, URLs, or API keys.

---

## 3. Six Mandatory Controls

1. **Hostname-level endpoint-independence enforcement:** Retain `assertRevalidationEndpointIndependence` / `revalidationEndpointIdentityKey` (`grave-indexer`) and the `rc03-secret-preflight` hostname-distinction check so producer and revalidator endpoints cannot share an identical normalized hostname.
2. **Mandatory independent-provider revalidation:** Every D5 run must still execute full independent revalidation via Alchemy (`GY_REVALIDATION_RPC_URL`) prior to any publication (`publish-claims-artifact.yml` / `claimsRevalidation.ts`).
3. **Secret hygiene and zero credential disclosure:** Never read back, print, log, or commit secret values, endpoint URLs, or API keys; record only safe endpoint kind (`public-rpc` / `private-rpc`) and provider names.
4. **Explicit non-misrepresentation and transparency:** Never claim or imply that Helius and Alchemy are technically verified to have independent underlying infrastructure; all evidence bundles, manifests, and independent reviews must record provider infrastructure independence as **`UNVERIFIED`** and `BL-02` as **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**.
5. **Change control and re-evaluation triggers:** `OD-2` must be re-evaluated if either provider is changed, replaced, or rotated to a different provider, if a shared-infrastructure incident or correlated failure/rate-limit/divergence occurs, or if protocol scope changes beyond the current D5 profile.
6. **Non-authorization and preserved D5 gates:** This governance resolution does not authorize public RPC calls, workflow dispatch (`OD-5`), artifact publication (`OD-6`), final D5 acceptance (`OD-7`), or alter `OD-1`, `OD-3`, `OD-4`, `OD-5`–`OD-8`, or the **`0/9`** D5 gate count.

---

## 4. Historical Record Preservation & Explicit Non-Authorization

- **Historical artifacts preserved untouched:** [`../ops/d5-run-preparation/track-b/OD-2/MANIFEST.json`](../ops/d5-run-preparation/track-b/OD-2/MANIFEST.json), [`../ops/d5-run-preparation/track-b/OD-2/request-a-helius-attestation.md`](../ops/d5-run-preparation/track-b/OD-2/request-a-helius-attestation.md), [`../ops/d5-run-preparation/track-b/OD-2/request-b-alchemy-attestation.md`](../ops/d5-run-preparation/track-b/OD-2/request-b-alchemy-attestation.md), [`../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md`](../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md), [`../ops/d5-run-preparation/provider-independence-review-2026-12-05.md`](../ops/d5-run-preparation/provider-independence-review-2026-12-05.md), [`../ops/d5-run-preparation/track-b/Track-B-Consolidated-Assessment-Report-2026-12-10.md`](../ops/d5-run-preparation/track-b/Track-B-Consolidated-Assessment-Report-2026-12-10.md), and [`../assessments/D5_Operational_Acceptance_Readiness_Audit.md`](../assessments/D5_Operational_Acceptance_Readiness_Audit.md) are preserved untouched as historical records.
- **Explicit non-authorization:** This record is strictly Category A governance documentation. It grants zero operational authorization and does not authorize public RPC calls, secret modifications, workflow dispatches (`OD-5`), publication (`OD-6`), final acceptance (`OD-7`), deployment, or on-chain transactions.

---

## Post-D5 Operational Addendum (2026-12-17, Append-Only — Historical 2026-12-11 Record Preserved)

- **Governing Closure Record:** [`GY-D5-OD7-ACCEPTANCE-001.md`](GY-D5-OD7-ACCEPTANCE-001.md) (`OD-7` / PR #173 `3cbdf0a`, `GY_D6_D5_ACCEPTANCE_REF=GY-D5-ACCEPTANCE-2026-12-16-49812064947`, accepted `2026-12-16T17:55:15Z`).
- **Actual D5 Revalidation Provider:** During D5 operational execution (`2026-12-16`), `GY_REVALIDATION_RPC_URL` was switched from Alchemy Free tier (after hitting HTTP 429 CU/s rate limits) to **Infura** (`solana-mainnet.infura.io`), completing independent revalidation (`EXIT=0`, `12/12` checks, `anchor_slot: 482247683 >= artifact_snapshot_slot: 482228689`).
- **Preserved Governance Posture:**
  - **`OD-2` Provider Infrastructure Independence (Helius vs. Infura):** Remains explicitly **`UNVERIFIED`**.
  - **`BL-02` Status:** Remains **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`** (disposition reaffirmed in `OD-7` Gate 9 Qualification #1).
  - **D5 Operational Acceptance:** **`OWNER ACCEPTED — 9/9 CLOSED (PASS_WITH_QUALIFICATIONS)`**, with `GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved.
