# RC-0.3 Owner Verification & Closure Evidence Record (2026-12-16)

- **Precondition / Blocker:** `RC-0.3` / `B-3` (`BL-03` remainder)
- **Verification Date:** 2026-12-16 (`UTC`)
- **Owner / Sole Designated Operator:** `sethoshi18`
- **Base `main` HEAD Verified Against:**
  - `GraveYield/graveyield-protocol`: `6a7a5641ac9a5de6baa3623e76c27a115884e708`
  - `GraveYield/grave-indexer`: `3bf0b7f942ff8d9728ba2e4d9efd827fd69647f0`
- **Execution Classification:** Category A documentation-only governance record documenting owner-executed read-only verification (zero secret values disclosed, logged, echoed, hashed, or committed; zero assistant Mainnet RPC calls; zero operational dispatch or publication authorization)
- **Status:** **`SATISFIED`** (all three remaining `RC-0.3` items verified by owner on 2026-12-16, complementing the retained 2026-12-11 automated read-only preflight runs `48757155068` and `48757581300`; canonical `RC-0.3` / `BL-03` closure on `main` takes effect upon owner merge of this PR)
- **Related Governing Documents:**
  - Retained automated preflight evidence: [`rc03-secret-preflight-execution-evidence-2026-12-11.md`](rc03-secret-preflight-execution-evidence-2026-12-11.md)
  - Protocol preflight scope & limitations: [`rc03-secret-preflight.md`](rc03-secret-preflight.md)
  - Run-day checklist (`RC-0.3`, rev 7): [`run-day-checklist.md`](run-day-checklist.md)
  - D5 blocker-closure plan (`BL-03`, `B-3`): [`../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md)
  - Fixed production parameters (`DR-007` / `OD-4`): [`../../decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](../../decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md)
  - `OD-2` residual-risk resolution (`DR-008`): [`../../decisions/GY-D5-OD2-RESOLUTION-001.md`](../../decisions/GY-D5-OD2-RESOLUTION-001.md)
  - `OD-8` branch-protection verification (`RC-0.4`): [`od8-effective-branch-protection-verification-2026-12-11.md`](od8-effective-branch-protection-verification-2026-12-11.md)

---

## 1. Retained Automated Preflight Baseline (2026-12-11)

The retained read-only GitHub Actions secret preflight runs remain on record:

| Repository | Workflow | Run ID | Run Timestamp (UTC) | Run Commit SHA | Conclusion |
|---|---|---|---|---|---|
| `GraveYield/graveyield-protocol` | `.github/workflows/rc03-secret-preflight.yml` | [`48757155068`](https://github.com/GraveYield/graveyield-protocol/actions/runs/48757155068) | `2026-12-11T09:45:45Z` | `ebecaf0fbea69ed1773afae00f64c78a293a7354` | `success` |
| `GraveYield/grave-indexer` | `.github/workflows/rc03-secret-preflight.yml` | [`48757581300`](https://github.com/GraveYield/grave-indexer/actions/runs/48757581300) | `2026-12-11T09:48:27Z` | `c4de7f8f6e1fab37cc134549d300d0f7de6c8259` | `success` |

**Workflow revision note (per `rc03-secret-preflight-execution-evidence-2026-12-11.md` §D):** `GraveYield/graveyield-protocol/.github/workflows/rc03-secret-preflight.yml` was subsequently updated on 2026-12-11 (`e56f405cd4e5`, `34520938bf3f`) to emit only the lowercase hostname (`SNAPSHOTTER_RPC_URL_HOSTNAME`) after validation passes. If any repository secret is rotated prior to Phase 3 dispatch, a fresh read-only `rc03-secret-preflight` run on `main` should be executed per §D.

---

## 2. Owner Verification of the Three Remaining `RC-0.3` Items (2026-12-16)

### 2.1 Cross-Repository Byte-for-Byte Equality of `SNAPSHOTTER_RPC_URL`

- **Requirement:** `SNAPSHOTTER_RPC_URL` in `GraveYield/graveyield-protocol` and `SNAPSHOTTER_RPC_URL` in `GraveYield/grave-indexer` must hold the exact same Helius producer RPC endpoint value (required by `grave-indexer`'s publication/revalidation endpoint-independence guard).
- **Verification Method:** Because GitHub Actions repository secrets are write-only and secret values must never be echoed, logged, or hashed into evidence, parity is established by direct owner configuration verification.
- **Owner Confirmation (2026-12-16):** Protocol owner `sethoshi18` confirmed that the identical Helius Mainnet-Beta RPC URL is saved as `SNAPSHOTTER_RPC_URL` in both `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer`.
- **Result:** **VERIFIED (Owner-Attested)**.

### 2.2 Mainnet-Beta Genesis Identity of Both RPC Endpoints

- **Requirement:** Both `SNAPSHOTTER_RPC_URL` (Helius producer endpoint) and `GY_REVALIDATION_RPC_URL` (Alchemy independent revalidation endpoint) must serve Solana Mainnet-Beta (`5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d`, per `DR-007`) and resolve to distinct normalized hostnames.
- **Execution Environment:** Executed solely by owner `sethoshi18` from the owner-controlled Android ARM64 Termux workspace (`~/grave-indexer`, `node v26.14.0`) using silent `read -rsp` input, single read-only `getGenesisHash` JSON-RPC calls, and immediate `unset` of input variables with zero secret disclosure.
- **Observed Non-Secret Output (`2026-12-16T04:44:51.373Z`):**

| Role | Secret Name | Normalized Hostname | HTTP Status | Observed `getGenesisHash` | Matches `DR-007` Mainnet-Beta? |
|---|---|---|---|---|---|
| Producer RPC | `SNAPSHOTTER_RPC_URL` | `mainnet.helius-rpc.com` | `200` | `5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d` | `true` |
| Independent Revalidation RPC | `GY_REVALIDATION_RPC_URL` | `solana-mainnet.g.alchemy.com` | `200` | `5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d` | `true` |

- **Aggregate Checks:** `hostnames_distinct: true`, `all_passed: true`.
- **Result:** **VERIFIED (Owner-Executed Read-Only `getGenesisHash`)**.

### 2.3 `GY_CLAIMS_PRODUCER_TOKEN` Exact `actions:read` Scope on `GraveYield/graveyield-protocol`

- **Requirement:** `GY_CLAIMS_PRODUCER_TOKEN` stored on `GraveYield/grave-indexer` must be a fine-grained GitHub personal access token scoped solely to `actions:read` (plus GitHub's mandatory `Metadata: Read-only`) on `GraveYield/graveyield-protocol` only, with zero write or cross-repository permissions. (`GY_CLAIMS_GITHUB_TOKEN` is not a required secret under the live publication workflow contract.)
- **Observed Token Identity & Scope Verification (GitHub Fine-Grained PAT UI, 2026-12-16):**
  - **Token name:** `graveyield`
  - **Created:** `2026-11-23` (`Mon, Nov 23 2026`)
  - **Expires:** `2027-01-22` (`Fri, Jan 22 2027`) — active through the D5 execution window
  - **Resource owner:** `GraveYield` organization
  - **Repository access:** `Only select repositories` → `1` repository selected: `GraveYield/graveyield-protocol`
  - **Organization permissions:** `0` (`No access`)
  - **Remediation performed during verification:** Initial UI inspection identified `33` configured repository permissions on the token (`Actions: Read-only` plus additional repository permissions). Prior to closing `RC-0.3`, the owner removed all excess repository permissions, leaving **solely `Actions: Read-only`** (`actions:read`) and GitHub's mandatory **`Metadata: Read-only`** (`Repositories: 2`), and saved the updated token scope.
- **Result:** **VERIFIED (Owner UI Inspection & Least-Privilege Remediation Confirmed)**.

---

## 3. Closure Disposition & Preserved Boundaries

- **`RC-0.3` (`B-3` / `BL-03` remainder):** **`SATISFIED`** (canonical closure on `main` upon owner merge of this PR). Combined with `RC-0.4` / `OD-8` (active repository ruleset `16172420`, verified 2026-12-11), all `BL-03` configuration and verification prerequisites are now satisfied.
- **Preserved Non-Claims & Boundaries (Unchanged):**
  - **`OD-2` / `BL-02` Infrastructure Independence:** Remains **`UNVERIFIED`** (`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED` per `DR-008`). Distinct hostnames (`mainnet.helius-rpc.com` vs. `solana-mainnet.g.alchemy.com`) do not prove underlying provider infrastructure independence.
  - **`OD-1` Gate 9 Archive:** `GraveYield / D5 / Evidence Archive` and its separate encrypted backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`** (`DR-009`).
  - **`GY_CLAIMS_ACTIONABILITY_GATE`:** Remains **`OFF`** (untouched).
  - **D5 Operational Acceptance:** Remains **`OPEN`** at **`0 of 9` gates passed (`NOT READY`)**. No D5 gate is marked `PASS` by this record.
  - **Operational Authorizations:** Zero operational dispatch (`OD-5`), publication (`OD-6`), or final acceptance (`OD-7`) authorization is granted. Remaining Phase 0 preconditions before dispatch: `RC-0.5` (`OD-3` / `BL-05` sink ledger), `RC-0.7` (`BL-06` `GY-OPS-RB-05` locker screening), and `RC-0.8` (`OD-5` / `BL-01` dispatch authorization).
