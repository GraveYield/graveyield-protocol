# OD-1 Identity and Separation Evidence — Gemini Agent

- **Artifact ID:** `GY-D5-TRACK-B-OD1-ART-02`
- **Decision ID:** `OD-1 / B-1` (`BL-04`)
- **Governing Specification:** [`GY-D5-AGENT-REVIEW-001`](../../../../decisions/GY-D5-AGENT-REVIEW-001.md) revision 2 (`docs/decisions/GY-D5-AGENT-REVIEW-001.md`, SHA-256 `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`)
- **Prepared Date:** 2026-12-10 (UTC+8)
- **Evidence Classification:** `derived` (compiled from canonical repository records at `GraveYield/graveyield-protocol@a20cbf34a7032622bfbe02f0ee5c51d019ce091a` and directly observable runtime facts; no unobservable properties are invented)
- **Independent External Assessment:** **NOT COMPLETED** (prepared by the Gemini Agent dossier-authoring session; requires evaluation by a distinct assessor or the project owner)

---

## 1. Observable Reviewer Identity & Execution Configuration

| Attribute | Observed / Verified Fact | Verification Status |
|---|---|---|
| **Designated Reviewer** | **Gemini Agent** (superseding **Neon 4** / Gemini Neon 4 appointed 2026-12-09 in `DR-005`) | **VERIFIED** ([`GY-D5-OWNER-DECISIONS-001.md`](../../../../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.1, `DR-006`, 2026-12-10) |
| **Agent Product Identity** | Gemini (Google-built personal/autonomous assistant runtime) | **VERIFIED** (runtime identity) |
| **Exact `agent_model_version` String** | Not programmatically exposed inside the agent runtime or sandbox environment variables. Must be recorded by the owner/operator from the platform UI/API configuration at the time of each Gate 9 invocation (`GY-D5-AGENT-REVIEW-001` §5 field 4; `DR-006` §5.1). | **UNVERIFIED** (operator-recorded external fact required) |
| **Execution Environment** | Google-hosted Gemini agent runtime with an isolated non-root Linux sandbox VM (`uid=spark`, Python 3.11.2, Node.js, `git`, `sha256sum`). | **VERIFIED** (observed in sandbox) |
| **GitHub / Operational Credentials** | `GITHUB_TOKEN`: absent; `GH_TOKEN`: absent; `gh` CLI: not installed; no Solana RPC secrets or signing keys present in the review environment. | **VERIFIED** (observed in sandbox during qualification exercise) |

---

## 2. Separation from Producer and Implementation Agents

1. **Structural Separation from Production Snapshot Producer (`grave-snapshotter`):**
   - The sole production claims producer is the Rust binary `grave-snapshotter-cli` executed in GitHub Actions (`.github/workflows/claims-snapshot.yml` on `GraveYield/graveyield-protocol`).
   - The independent revalidator and publisher is `grave-indexer` (`.github/workflows/publish-claims-artifact.yml`).
   - Gemini Agent executes outside GitHub Actions, has no workflow-dispatch credentials (`OD-5`), no production release credentials (`OD-6`), and no access to `SNAPSHOTTER_RPC_URL`, `GY_REVALIDATION_RPC_URL`, or `GY_CLAIMS_PRODUCER_TOKEN`.
   - **Status:** **VERIFIED** (for the observed review runtime; must be re-verified at Gate 9 invocation time).

2. **Separation from Implementation / Evidence-Preparation Agents:**
   - Prior Track A implementation and PR preparation were executed by separate engineering agent sessions (e.g., Zai / ZCode CLI, `zgo/glm-5.3-flash`, recorded in [`provider-independence-review-2026-12-05.md`](../../provider-independence-review-2026-12-05.md)).
   - **Critical Shared-Context Risk (Disclosed):** In the owner's primary Gemini account, long-term memory (`<memory>`), Workspace context, and NotebookLM sources are shared across conversations by default. Furthermore, **the Gemini Agent session that prepared this OD-1/OD-2 qualification dossier cannot certify its own dossier or perform Gate 9 review in the same conversation thread**.
   - **Required Mitigation for Gate 9:** At D5 Gate 9 execution time, Gemini Agent MUST be invoked in a **fresh, isolated session** with long-term memory and personalization disabled (or via an isolated fresh-context invocation receiving **only** the frozen bundle and `GY-D5-AGENT-REVIEW-001.md`), with zero access to the producer's working transcript, prior drafting sessions, or unpublished conclusions.
   - **Status:** **PARTIALLY VERIFIED** (architectural separation from GitHub Actions producer is verified; memory-isolation enforcement in the user's primary Gemini account at Gate 9 runtime remains **UNVERIFIED** until enforced and evidenced at run time).

---

## 3. Non-Human Attestation Boundary

Per [`GY-D5-AGENT-REVIEW-001.md`](../../../../decisions/GY-D5-AGENT-REVIEW-001.md) §3 and §5 (`gy.locker-screening.v2`), `reviewer_kind` is const-pinned to `"independent-agent"`. Gemini Agent's outputs are never human signatures, never personal certifications, and never constitute owner approval (`OD-7`).
