# GY-TN-READINESS-001 — D5-to-Testnet Execution Path & Source-Backed Readiness Matrix

- **Document ID:** `GY-TN-READINESS-001`
- **Version:** `1.0.0`
- **Date:** 2026-12-08 (UTC+8)
- **Status:** **READINESS & SEQUENCING RECONCILIATION (Category A Only — Not Execution Authorization)**
- **Locked Sequence (`TN-D-6 = Option 2`):**
  `Devnet (recorded smoke test) → D5 Operational Acceptance → Testnet Scope A → Testnet Scope B → Scope C Reassessment → Local Mainnet-Fork M1 Validation`
- **Companion Records:** [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) (`DR-005` / `DR-006`), [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md), [`GY-TN-PYTH-001.md`](GY-TN-PYTH-001.md), [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md), [`../M1_EXECUTION_SPEC.md`](../M1_EXECUTION_SPEC.md)
- **Reconciliation Note (2026-12-10, `DR-006`):** The 2026-12-08 five-repository baseline in §1 is preserved unchanged as historical context. The D5 rows in §4 (`OD-1`, `OD-2 / BL-02`, `OD-3`, `OD-4`, `RC-0`, `OD-8`) are updated to reflect the 2026-12-10 owner-approved decisions in [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5 (`DR-006`). D5 operational acceptance remains **`0 of 9` gates fully passed**; no operational authorization is granted.

---

## 1. Source & Governance Verification (Live Five-Repository Baseline, 2026-12-08)

| Repository | Live `main` HEAD SHA | Latest Merged PR / Baseline Note |
|---|---|---|
| `GraveYield/graveyield-protocol` | `997db398cb6f0c9edcf3b743c3512c74f291c840` | PR #140 (`fix/security-ws-8-23-0`, 2026-12-07). Classic branch protection API returns `Branch not protected`; active GitHub Repository Rulesets exist on `main` (`#16172420`, `#29012093`), but `OD-8` remains **UNVERIFIED** pending owner confirmation that effective ruleset controls satisfy D5 run-day governance. |
| `GraveYield/grave-indexer` | `0154b2f053f45378a55825363d07d11f562e009d` | PR #22 merged (`feat/d1-fishin-ro-verification-harness`, head `9b59e1f`, 2026-12-08); PR #21 merged (`d9965ce`, Devnet smoke-test evidence, 2026-12-08). Zero open PRs. |
| `GraveYield/salvor-bots` | `a76ddb26844f01e5ef5f20e924cb6705243d2610` | PR #18 (`fix/security-alerts-2026-12-07`, 2026-12-07). PR #15 (`GY-D6-ODR-001 v1.5`) remains open. |
| `GraveYield/graveyield-console` | `6bc437328e67dc3d1448f575d693f27efafe2617` | PR #24 (`fix/security-audit-2026-12-07`, 2026-12-07). Zero open PRs. |
| `GraveYield/graveyield-site` | `90c10f84f4dd24f30e9fbd75301ae76b6701eb08` | PR #3 (`fix/security-audit-2026-12-07`, 2026-12-07). Zero open PRs. |

### 1.1 Governance & Source-Hierarchy Findings (No Silent Reconciliation)
1. **Roadmap v1.5.1 & `TN-D-0` Ratification Discrepancy (Repo Hygiene Still Pending):**
   - Only the historical Roadmap v1.4 is currently committed in `graveyield-protocol` at [`../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md) (preserved untouched).
   - `GraveYield_Engineering_and_M1_Execution_Roadmap_v1_5_1.md` is **not yet committed** in `graveyield-protocol`. In the owner-supplied handoff materials (Rev 1.1 / `GY-TN-PROP-006` Rev 6.1), `TN-D-0` records owner ratification of Roadmap v1.5.1 on 2026-12-06, while the supplied v1.5.1 file itself still carries a `CORRECTIVE DRAFT` header/footer. Because no canonical v1.5.1 file is committed in the repository yet, this PR does **not** fabricate one and does **not** rewrite v1.4; committing the owner-ratified v1.5.1 file with an updated ratification header/footer remains a pending Category A repository-hygiene action.
2. **Testnet Proposal (`GY-TN-PROP-006`) Repository Absence:**
   - Neither Revision 5 nor Revision 6.1 of `GY-TN-PROP-006` is currently committed in `graveyield-protocol`. This document reconciles the readiness state against committed repository sources and records the Rev 6.1 / `TN-D-0`..`TN-D-6` governance state from the owner's handoff while flagging that the canonical `GY-TN-PROP-006` Rev 6.1 file should be committed under owner sign-off.
3. **Record-ID Collision (`GY-D5-TRACK-B-002`) & Proposed Correction:**
   - `docs/ops/pyth-oracle-integration.md:3` (PR #134) and `docs/ops/d5-run-preparation/provider-independence-attestation-DRAFT.md:3` (PR #135) both carry `GY-D5-TRACK-B-002`. Historical commits are preserved untouched; [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md) explicitly proposes retaining `GY-D5-TRACK-B-002` for the C2/Pyth oracle decision and re-assigning the BL-02 provider-independence draft to **`GY-D5-TRACK-B-003`** upon owner sign-off.
4. **Completed Devnet & PR #22 Boundaries:**
   - The 2026-12-08 Devnet smoke test (`grave-indexer` PR #21, merge `d9965ce`, 0 transactions submitted) establishes the recorded Devnet verifier/simulation result only — not D5 acceptance, Testnet deployment, genuine salvage lifecycle execution, or Mainnet readiness.
   - `grave-indexer` PR #22 (merge `0154b2f`, head `9b59e1f`) is merged completed work for the read-only FISHIN/WSOL harness; `D-1-FISHIN-RO-001` remains **pending** and unauthorized.

---

## 2. Execution Categories & Non-Interchangeable Authorization Ladder

| Category | Scope | Public-Cluster Interaction | CI Permitted? | Authorization Required |
|---|---|---|---|---|
| **Category A** | Strictly local source inspection, docs, unit/local-validator tests, builds, typechecks | **None** (zero public RPC, zero deploy, zero tx) | **Only** if workflow makes zero public-cluster RPC calls | No `TN-D-1`; owner merge approval for PRs; `TN-D-2` design gate and `TN-D-6` ceiling still apply |
| **Category B-RO** | Read-only public Testnet RPC observation (address checks, post-deploy verify, Pyth feed reads) | **Read-only** | Only under `TN-D-1` | `TN-D-1` boundary exception (+ `TN-D-5` where named endpoints are used) |
| **Category B-SC** | Public Testnet program deployment, initialization, oracle registration, transactions, lifecycle execution | **State-changing** | **No** (unless explicitly authorized for a specific run) | `TN-D-1` **plus** separate explicit owner authorization for each specific action |

**Non-Interchangeable Authorizations:** `TN-D-1` is **not** blanket authorization. Separate explicit owner authorizations are required for: (1) Testnet deployment, (2) program initialization/configuration, (3) Testnet lifecycle execution / transactions, (4) D5 producer dispatch (`OD-5`), (5) D5 exact-byte publication (`OD-6`), (6) D5 final operational acceptance (`OD-7`), and (7) any Mainnet / `D-1-FISHIN-RO-001` execution.

---

## 3. Testnet Scope Reconciliation (Under `TN-D-6 = Option 2`)

- **Scope A — Testnet Program Deployment & Initialization (`CONDITIONAL / HELD post-D5`):**
  - Target: `GraveScanner` and `GraveVault` in `graveyield-protocol`.
  - Prerequisites: Testnet genesis-pinned cluster-identity guard (existing scripts under `scripts/devnet/` are Devnet-pinned), Testnet deployment path, fresh dedicated Testnet program IDs & key custody (`TN-D-4`), Testnet RPC selection (`TN-D-5`), `TN-D-1`, and separate `B-SC` deploy/init authorizations. Held until D5 `OD-7` closes.
- **Scope B — Fixture-Based Integration & Rejection Testing (`CONDITIONAL / Local-Only`):**
  - Re-verified directly in source (`graveyield-protocol @ 997db39`):
    - `snapshotter/src/bin/grave-snapshotter-cli.rs:74,166,279` confirms the Rust CLI has **no fixture-input flags** (`--url`, `--pool`, `--amm`, `--lp-mint`, `--out`, `--commitment`, `--lock-evidence rpc`, optional `--sink-ledger` only; `custody_owner_overrides` hardcoded empty).
    - `snapshotter/src/source.rs:76-126` provides `InMemorySource` at library level only. Feeding synthetic state to the genuine CLI binary requires a local test validator RPC (`--url`).
    - Fixture-AMM salvage rehearsal remains **BLOCKED** behind design gate `TN-D-2` (not approved for implementation).
    - Operational demonstration of all 10 fail-closed classes remains incomplete (`0` operational demonstrations). Test claims must strictly distinguish `DESIGNED` / `IDENTIFIED` / `EXECUTED AND PASSED`.
    - Passing Scope B fixture tests satisfies **0 of 9** D5 gates and does not establish a genuine eligible-pool lifecycle.
- **Scope C — Genuine Eligible-Pool & Salvage Lifecycle (`BLOCKED / HELD post-D5`):**
  - At the recorded 2026-12-05 check, pinned Testnet addresses for Raydium AMM V4 and Jupiter v6 were empty, non-executable System-Program-owned accounts, and the specified UNCX locker address was not found (scoped strictly to those addresses on 2026-12-05).
  - Additional open boundary: LP custody / whole-pool redemption (`salvage_pool` burns LP from the salvor's own token account; see [`../technical-documentation.md`](../technical-documentation.md) §10).
  - Successful Scope A or Scope B does **not** unblock Scope C.

---

## 4. Source-Backed Readiness Matrix

| Gate ID | Requirement | Current Status | Evidence | Remaining Work | Owner Action | Scope | Execution Category |
|---|---|---|---|---|---|---|---|
| `D5-GATES-1..9` | All 9 D5 operational acceptance gates evidenced by one genuine validated `grave-snapshotter` run + independent revalidation + publication + independent agent review | **BLOCKED** (`0/9` passed: `0` Verified, `6` Partially verified, `2` Not verified, `1` Not verified/Blocked) | [`../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) §0, §3; `0` runs of `claims-snapshot.yml`; `0` releases/tags in `grave-indexer` | Close Track B (`OD-1`–`OD-8`, `BL-02`), Track C (`RC-0`), execute genuine run, revalidation, fail-closed demos, publication, and independent agent review | `OD-1`–`OD-8` | D5 | Cat A (prep) / Ops Run (`OD-5`–`OD-7`) |
| `OD-1` | Appoint qualified independent agent reviewer (`GY-D5-AGENT-REVIEW-001` rev 2) & evidence-bundle retention | **PARTIALLY VERIFIED** (appointment & retention policy **OWNER APPROVED** / **SELECTED**; qualification, independence & archive setup **UNVERIFIED**) | [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5 (`DR-006`, 2026-12-10): **Gemini Agent** supersedes Neon 4 (2026-12-09 appointment preserved); retention set to `certification lifetime + >=2 years` (`GraveYield / D5 / Evidence Archive`, SHA-256 manifest, dated run folders, separate encrypted backup) | Document Gemini Agent qualification & independence evidence; configure & verify archive/encrypted backup; execute independent review (reviewer cannot approve D5 on owner's behalf) | Qualification/independence evidence & archive verification | D5 | Category A |
| `OD-2` / `BL-02` | Written provider-infrastructure independence attestation (Helius `SNAPSHOTTER_RPC_URL` vs. Alchemy `GY_REVALIDATION_RPC_URL`) | **PARTIALLY VERIFIED** (allocation **OWNER APPROVED** / **SELECTED**; infrastructure independence **UNVERIFIED**) | [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5 (`DR-006`, 2026-12-10); [`../ops/d5-run-preparation/rpc-provider-allocation.md`](../ops/d5-run-preparation/rpc-provider-allocation.md) (`GY-D5-TRACK-B-001`); [`../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md`](../ops/d5-run-preparation/provider-independence-attestation-DRAFT.md) — Helius/Alchemy retained; competing providers do not prove infrastructure independence and shared upstream is not ruled out | Owner completes `OWNER-REQUIRED` fields & independent review verifies attestation (unknowns remain explicitly **UNVERIFIED**) | Owner written attestation | D5 | Category A |
| `OD-3` | Governed per-pool `gy.sink-ledger.v1` exclusion ledger + custody reconciliation (`D-04-D`) | **UNVERIFIED** (FISHIN/WSOL candidate **OWNER APPROVED** / **SELECTED**; LP-holder inventory, custody & ledger **UNVERIFIED**) | [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.4 (`DR-006`, 2026-12-10); blocker plan §4 (`BL-05`), §5 (`OD-3`) | Reconcile every LP-token holding account, raw balance, authority/program, custody & exclusions into an independently reviewable `gy.sink-ledger.v1` (or explicit-empty ledger with evidence); Mainnet RPC investigation remains **BLOCKED** pending separate authorization | Separate read-only auth (if Mainnet RPC) + owner ledger approval (`D-04-D`) | D5 | Category A (ledger/review) / Mainnet RO (**BLOCKED**) |
| `OD-4` | Production run parameters (`pool`, `amm`, `lp_mint`, token program, `confirmed`/`finalized` commitment) | **PARTIALLY VERIFIED** (`finalized` commitment **OWNER APPROVED** / **SELECTED**; exact pool/AMM/LP-mint/token-program parameters **UNVERIFIED**) | [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.5 (`DR-006`, 2026-12-10); blocker plan §4 (`BL-07`), §5 (`OD-4`) | Verify & document exact pool, AMM program, LP mint, token program, and remaining run parameters before any dispatch (commitment approval does not authorize `OD-5`) | Owner parameter confirmation | D5 | Category A |
| `RC-0` | Reconcile & verify Actions secrets (`SNAPSHOTTER_RPC_URL` on both repos, `GY_REVALIDATION_RPC_URL`, `GY_CLAIMS_PRODUCER_TOKEN`; `GY_CLAIMS_GITHUB_TOKEN` discrepancy preserved pending reconciliation) | **UNVERIFIED** (preparation direction **OWNER APPROVED**; reconciliation & presence gates **UNVERIFIED**) | [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.6 (`DR-006`, 2026-12-10); [`../ops/d5-run-preparation/run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md) (rev 3 amendment noting `GY_CLAIMS_GITHUB_TOKEN` is unreferenced by live workflows) | Reconcile actual secret requirements against live workflows before provisioning (do not provision unnecessary secret from outdated checklist); verify via fail-closed presence checks only (never read back, display, log, or commit values) | Live-workflow reconciliation & owner/operator provisioning | D5 | Category A / Ops |
| `OD-8` | Confirm effective `main` branch protection / repository rulesets satisfy D5 run-day controls (`P125-01` / `BL-03`) | **UNVERIFIED** (verification direction **OWNER APPROVED**; effective posture **UNVERIFIED**) | [`../decisions/GY-D5-OWNER-DECISIONS-001.md`](../decisions/GY-D5-OWNER-DECISIONS-001.md) §5.6 (`DR-006`, 2026-12-10); live GitHub API 2026-12-08 (`/rules/branches/main` shows active rulesets `#16172420`, `#29012093`) | Verify effective GitHub ruleset & branch-protection posture; do **not** modify repository rulesets without separate owner authorization | Owner verification & confirmation (no unauthorized ruleset changes) | D5 | Ops / Repo Admin |
| `OD-5` | Explicit authorization to dispatch genuine `claims-snapshot.yml` producer run | **BLOCKED** | Blocker plan §4 (`BL-01`), §5 (`OD-5`) | Close `OD-1`–`OD-4`, `OD-8`, `RC-0`, and RB-05 screening first | Separate owner dispatch authorization | D5 | Ops Run (non-Cat A) |
| `OD-6` | Explicit authorization to publish exact-byte immutable artifact (`publish-claims-artifact.yml`) | **BLOCKED** | Blocker plan §4 (`BL-08`), §5 (`OD-6`) | Complete D5 Gates 1–5 evidence first | Separate owner publication authorization | D5 | Ops Run (non-Cat A) |
| `OD-7` | Final D5 operational acceptance & `GY_D6_D5_ACCEPTANCE_REF` | **BLOCKED** | Blocker plan §4 (`BL-13`), §5 (`OD-7`) | Complete Gates 1–9 + independent agent reviewer sign-off | Separate owner acceptance record | D5 | Governance |
| `GY-D5-TRACK-B-002` | C2 oracle methodology & Pyth integration decision | **PARTIALLY VERIFIED** (C2 direction **VERIFIED / APPROVED**; Pyth Testnet technical role **PROPOSED / OPEN**) | [`../decisions/GY-D5-TRACK-B-002.md`](../decisions/GY-D5-TRACK-B-002.md) (`DR-004`); [`GY-TN-PYTH-001.md`](GY-TN-PYTH-001.md) | Complete Testnet Pyth design evaluation & resolve `PYTH-OD-1`–`PYTH-OD-4` before any Pyth code changes | Future owner decisions `PYTH-OD-1`–`PYTH-OD-4` (held post-D5 for Testnet) | Scope B / Testnet | Category A (design) / B-RO / B-SC |
| `TN-D-0` | Ratify Roadmap v1.5.1 as controlling roadmap (retiring v1.4) | **PARTIALLY VERIFIED** (owner ratified 2026-12-06 per handoff; repo copy **UNVERIFIED / ABSENT**) | `graveyield-protocol/docs/` contains only `v1_4.md` at `997db39`; handoff Rev 1.1 records 2026-12-06 ratification | Commit ratified Roadmap v1.5.1 with updated header/footer while preserving `v1_4.md` as historical | Owner confirmation & PR merge approval | Governance | Category A |
| `TN-D-6` | Sequencing of Testnet work relative to D5 Operational Acceptance | **VERIFIED** (`Option 2` locked 2026-12-06) | Owner briefing & handoff Rev 1.1; referenced in `grave-indexer/test/ciWorkflowTriggers.test.ts:19` | Maintain D5-first hold on all public Testnet work until `OD-7` closes | None (locked) | Scope A/B/C | Category A |
| `TN-D-1` | Owner boundary exception permitting selected public Testnet scopes (`B-RO` and/or `B-SC`) | **HELD** (post-D5) | Handoff Rev 1.1 §7 (`TN-D-1`); `TN-D-6 = Option 2` | Define exact scoped exception after `OD-7` closes | Owner boundary-exception approval | Scope A/B/C | Category B-RO / B-SC |
| `TN-D-2` | Fixture-AMM strategy (design-review gate only) | **HELD** (post-D5) | Handoff Rev 1.1 §4.2, §7 (`TN-D-2`) | Design review only if synthetic AMM CPI rehearsal is pursued post-D5 | Owner design-gate approval | Scope B | Category A (local-only if approved) |
| `TN-D-3` | Fixture policy & non-production labeling rules | **HELD** (post-D5) | Handoff Rev 1.1 §6, §7 (`TN-D-3`) | Draft & ratify fixture labeling policy post-D5 | Owner policy approval | Scope B | Category A |
| `TN-D-4` | Dedicated Testnet program IDs & deployer/governance/oracle key custody | **HELD** (post-D5) | Handoff Rev 1.1 §4.1, §7 (`TN-D-4`); never reuse Devnet or Mainnet keys | Establish Testnet key custody & generate dedicated program IDs post-D5 | Owner custody decision | Scope A | Category B-SC |
| `TN-D-5` | Testnet RPC provider selection & secret names | **HELD** (post-D5) | Handoff Rev 1.1 §7 (`TN-D-5`) | Select Testnet RPC endpoint(s) & verify provider availability post-D5 | Owner infrastructure decision | Scope A/B/C | Category B-RO / B-SC |
| `TN-BSC-GATES` | Separate explicit authorizations for Testnet deploy, init/config, and lifecycle transactions | **HELD** (post-D5) | Handoff Rev 1.1 §3.1, §7 | Build Testnet genesis-pinned cluster guard & deploy scripts (Cat A) post-D5, then request per-action auth | Separate per-action owner authorizations | Scope A/C | Category B-SC |
| `SCOPE-A` | Deploy & initialize `GraveScanner` and `GraveVault` on Solana Testnet | **HELD** (`CONDITIONAL` post-D5) | No external-program blocker; gated by `OD-7`, Testnet cluster-identity guard, `TN-D-1`, `TN-D-4`, `TN-D-5`, and `TN-BSC-GATES` | Build Testnet cluster guard & scripts post-D5; execute deploy/init & B-RO verification | `OD-7`, `TN-D-1`, `TN-D-4`, `TN-D-5`, deploy & init auth | Scope A | Cat A → B-SC → B-RO |
| `SCOPE-B` | Fixture-based integration & fail-closed rejection testing | **HELD** (`CONDITIONAL`, local-only) | `grave-snapshotter-cli.rs:74,166,279` (no CLI fixture flags); `source.rs:76` (`InMemorySource` lib-only); `TN-D-2` frozen | Local test-validator CLI path if needed; map & execute remaining fail-closed classes; Pyth local tests (`PYTH-T01`–`T10`) | `TN-D-2` (if fixture-AMM), `TN-D-3`, `PYTH-OD-1..4` | Scope B | Category A (optional B-RO) |
| `SCOPE-C` | Genuine eligible-pool & end-to-end salvage lifecycle on Testnet | **BLOCKED** & **HELD** (post-D5) | 2026-12-05 check: pinned Raydium V4 & Jupiter v6 non-executable, UNCX absent; LP-custody model open (`docs/technical-documentation.md` §10) | Re-verify Testnet external programs under post-D5 `B-RO` check; resolve LP-custody whole-pool specification | `OD-7`, `TN-D-1`, LP-custody spec approval, separate `B-SC` lifecycle auth | Scope C | Category B-RO → B-SC |
| `M1-STAGES-1..15` | 15-stage local Solana Mainnet-fork lifecycle validation | **BLOCKED** (Stage 8+ gated on D5 `OD-7`) | [`../M1_EXECUTION_SPEC.md`](../M1_EXECUTION_SPEC.md) §4, §7, §8 | Complete D5 (`OD-7`) + Testnet sequence (`TN-D-6`), then execute M1 Stages 1–15 with actual `>= 7,776,000` s & `>= 2` epochs | `OD-7` + M1 stage gates & final acceptance | M1 | Category A (local Mainnet fork) |
| `D-1-FISHIN-RO-001` | Read-only Mainnet verification of FISHIN/WSOL candidate | **HELD** (pending; outside this PR) | `grave-indexer` PR #22 (`0154b2f`, head `9b59e1f`) merged harness only; no Mainnet execution authorized | Await separate owner authorization outside this assignment | Separate owner authorization | D5 / OD-4 | Mainnet Read-Only (outside Cat A) |

---

## 5. Explicit Non-Authorization Statement

This readiness reconciliation is strictly **Category A** documentation. It does
**not** close any D5 gate, does **not** authorize `OD-5`/`OD-6`/`OD-7`, does
**not** grant `TN-D-1` or any `B-RO`/`B-SC` Testnet permission, does **not**
authorize `D-1-FISHIN-RO-001`, and does **not** imply Mainnet or Testnet
shipping authorization.
