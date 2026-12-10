# GraveYield — Track B Consolidated Evidence Assessment Report (OD-1 & OD-2)

- **Artifact ID:** `GY-D5-TRACK-B-ASSESSMENT-2026-12-10`
- **Assessment Date:** 2026-12-10 (UTC+8)
- **Evidence Classification:** `derived` (consolidated readiness and evidence-gap report prepared by the Gemini Agent dossier-authoring session; **NOT** an independent certification)
- **Evidence Packages Covered:**
  - `GY-D5-TRACK-B-OD1-2026-12-10` ([`OD-1/MANIFEST.json`](OD-1/MANIFEST.json))
  - `GY-D5-TRACK-B-OD2-2026-12-10` ([`OD-2/MANIFEST.json`](OD-2/MANIFEST.json))
- **Independent External Assessment:** **NOT COMPLETED**
- **Owner Confirmation:** **PENDING** (separate from `DR-006` reviewer selection and provider allocation decisions)
- **Was This Assessment Genuinely Independent?** **NO.** The preparing agent cannot certify its own evidence package. Evaluation by a distinct qualified assessor or the project owner remains pending for both OD-1 and OD-2.

---

## 1. Explicit Separation of Roles & Review Stages

1. **Dossier Preparation (Completed — Not Independent):** Gemini Agent prepared the OD-1 qualification dossier and OD-2 provider attestation requests.
2. **Non-Production Technical Demonstration (Completed — Limited Scope):** A separate fresh-context subagent invocation executed the non-production OD-1 exercise ([`OD-1/fresh-context-exercise-report.md`](OD-1/fresh-context-exercise-report.md)).
3. **Distinct Assessor Evaluation:** **Independent external assessment: NOT COMPLETED.**
4. **Owner Confirmation of OD-1 / OD-2 Closure:** **PENDING.**
5. **Eventual Independent D5 Gate 9 Review:** **NOT STARTED / BLOCKED** until a genuine D5 evidence bundle exists and is independently reviewed.

---

## 2. OD-1 / B-1 Assessment Summary (Independent Agent Reviewer Qualification)

- **Governing Spec:** [`GY-D5-AGENT-REVIEW-001`](../../../decisions/GY-D5-AGENT-REVIEW-001.md) rev 2 (`91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`)
- **Owner Appointment:** **VERIFIED** (`DR-006`, 2026-12-10, [`GY-D5-OWNER-DECISIONS-001.md`](../../../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.1, `graveyield-protocol@a20cbf34a7032622bfbe02f0ee5c51d019ce091a` — **Gemini Agent** supersedes Neon 4).
- **Criteria Evaluated:** 9 qualification criteria evaluated in [`OD-1/od1-reviewer-qualification-record.md`](OD-1/od1-reviewer-qualification-record.md) (`4 VERIFIED`, `4 PARTIALLY VERIFIED`, `0 UNVERIFIED` standalone, `1 NOT SATISFIED` — independent external/owner assessment).
- **Included Supporting Artifacts (`INCLUDED IN PR`):**
  - [`OD-1/od1-reviewer-qualification-record.md`](OD-1/od1-reviewer-qualification-record.md) (`GY-D5-TRACK-B-OD1-ART-01`, `derived`)
  - [`OD-1/identity-and-separation-evidence.md`](OD-1/identity-and-separation-evidence.md) (`GY-D5-TRACK-B-OD1-ART-02`, `derived`)
  - [`OD-1/fresh-context-exercise-report.md`](OD-1/fresh-context-exercise-report.md) (`GY-D5-TRACK-B-OD1-ART-03`, `assessed` limited non-production exercise report — not a conforming §5 production attestation, SHA-256 `eceae7fee3385822c7d89960c9301761befa38744847879957fe46c5bce3b5bc`)
  - [`OD-1/read-only-access-evidence.md`](OD-1/read-only-access-evidence.md) (`GY-D5-TRACK-B-OD1-ART-04`, `derived`)
  - [`OD-1/frozen-input-manifest.json`](OD-1/frozen-input-manifest.json) (`GY-D5-TRACK-B-OD1-ART-05`, `original`, byte-exact SHA-256 `586512351ddd62a0ff17436127269b3cdf96a2b75682e7ab2f06dfdfee216c0a`)
  - [`OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json`](OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json) (`GY-D5-TRACK-B-OD1-ART-06`, `original`, byte-exact SHA-256 `105789e0d27f162b16cf5f2cd26d58a6aa33a37388e6931484cbfa4beed26843`)
  - [`OD-1/MANIFEST.json`](OD-1/MANIFEST.json) (`GY-D5-TRACK-B-OD1-MANIFEST`, `derived`)
- **Key Technical Finding:** The non-production fresh-context exercise demonstrated separate fresh-context invocation, discretionary read-only inspection (`0555`/`0444`, `PYTHONDONTWRITEBYTECODE=1`), `119/119` schema-validator execution, and detection of **2/2** controlled discrepancies in [`OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json`](OD-1/NON-PRODUCTION-PRODUCER-CLAIM.json).
- **Material Gaps & Limitations:**
  1. Exact runtime `agent_model_version` string is unavailable inside the runtime and must be externally recorded by the operator/owner at Gate 9.
  2. Memory and personalization isolation on the owner's primary Gemini account must be enforced operationally at the actual Gate 9 review.
  3. Sandbox `chmod a-w` is discretionary under a single UID; production Google Drive archive `GraveYield / D5 / Evidence Archive` read-only permissions and separate encrypted backup controls remain `UNVERIFIED` (`AUTHORIZED IMMUTABLE ARCHIVE — NOT ACCESSED / UNVERIFIED`).
  4. **Independent external assessment: NOT COMPLETED.** Owner confirmation of OD-1 closure remains **PENDING**.
- **Current Disposition:** **`PARTIALLY VERIFIED`** (NOT `CLOSED`; Gate 9 remains `NOT DEMONSTRATED`).

---

## 3. OD-2 / BL-02 Assessment Summary (Helius / Alchemy Infrastructure Independence)

- **Governing Allocation (Locked; Not Reopened):** `GY-D5-TRACK-B-001` ([`rpc-provider-allocation.md`](../rpc-provider-allocation.md)) & `DR-006` — Helius (`SNAPSHOTTER_RPC_URL`) producer / Alchemy (`GY_REVALIDATION_RPC_URL`) independent revalidator.
- **Included Supporting Artifacts (`INCLUDED IN PR`):**
  - [`OD-2/request-a-helius-attestation.md`](OD-2/request-a-helius-attestation.md) (`GY-D5-TRACK-B-OD2-ART-01`, `derived`)
  - [`OD-2/request-b-alchemy-attestation.md`](OD-2/request-b-alchemy-attestation.md) (`GY-D5-TRACK-B-OD2-ART-02`, `derived`)
  - [`OD-2/MANIFEST.json`](OD-2/MANIFEST.json) (`GY-D5-TRACK-B-OD2-MANIFEST`, `derived`)
- **Planned / Not Yet Created Artifacts (`PLANNED / NOT YET CREATED`):**
  - Written Helius provider attestation response (`NOT TRANSMITTED / NO RESPONSE RECEIVED`).
  - Written Alchemy provider attestation response (`NOT TRANSMITTED / NO RESPONSE RECEIVED`).
  - Populated `OWNER-REQUIRED` fields in [`provider-independence-attestation-DRAFT.md`](../provider-independence-attestation-DRAFT.md) §§2.1–2.2.
  - Independent external / owner assessment of provider responses (`Independent external assessment: NOT COMPLETED`).
- **Key Findings:**
  1. Verified official support channels (`support@helius.xyz` for Helius Blockchain Technologies Inc.; `support@alchemy.com` / Dashboard Support Widget for Alchemy Insights, Inc.) and prepared complete, secret-free technical attestation requests (`Request A` and `Request B`).
  2. **Transmission Held:** Transmission was held because the available connected account was not the authorized GraveYield project account. Owner transmission through the authorized project account remains pending. **Helius request not transmitted; Alchemy request not transmitted; 0 provider responses received.**
  3. **Infrastructure Independence Not Established:** Public documentation confirms distinct commercial entities and Alchemy's general use of AWS/GCP/Cloudflare (`alchemy.com/security`), but does **not** establish Solana-RPC-specific infrastructure independence or rule out shared upstream node operators, cloud/CDN layers, or subcontractors. Different hostnames, API keys, commercial provider names, or code-level endpoint-independence guards are not proof of underlying infrastructure independence.
  4. **Independent external assessment: NOT COMPLETED.**
- **Current Disposition:** **`OPEN / UNVERIFIED`**.

---

## 4. D5 Operational Acceptance Impact

- **OD-1 Closed?** **NO** (`PARTIALLY VERIFIED` — pending independent external/owner assessment and owner confirmation).
- **OD-2 Closed?** **NO** (`OPEN / UNVERIFIED` — pending owner transmission of Requests A & B, written responses from both Helius and Alchemy, owner-required fields, and independent external/owner assessment).
- **D5 Gate Status:** Remains **`0 of 9` gates fully passed** (`0` Verified / `6` Partially verified / `2` Not verified / `1` Not verified/Blocked). Track A (`GraveYield/grave-indexer@3274b2f360a69b2d28a8f403a4c4725be5251ddc`) remains `CLOSED` (not reopened). `OD-5`, `OD-6`, and `OD-7` remain strictly unauthorized and `BLOCKED`.
