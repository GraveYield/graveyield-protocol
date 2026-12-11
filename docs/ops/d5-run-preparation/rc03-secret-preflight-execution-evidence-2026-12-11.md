# RC-0.3 Secret Preflight Execution Evidence Record (2026-12-11)

- **Precondition / Blocker:** `RC-0.3` / `B-3` (`BL-02`, `BL-03`)
- **Evidence Date:** 2026-12-11
- **Execution Classification:** Manual GitHub Actions secret-preflight; zero public-cluster/RPC interactions (in-memory `process.env` validation only, no secret-value disclosure or logging, zero producer/revalidation/publication side effects, zero operational authorization)
- **Preflight Component Status:** **PASSED** (automated read-only secret-preflight runs succeeded on 2026-12-11 in both repositories)
- **Overall `RC-0.3` Status:** **`NOT SATISFIED`** (preflight execution alone does not close `RC-0.3`; cross-repository `SNAPSHOTTER_RPC_URL` equality, Mainnet-Beta genesis identity, `GY_CLAIMS_PRODUCER_TOKEN` exact `actions:read` scope, and `OD-2` / `BL-02` infrastructure-independence attestations remain unresolved)
- **Related Governing Documents:**
  - Run-day checklist (`RC-0.3`): [`run-day-checklist.md`](run-day-checklist.md)
  - Protocol preflight scope & limitations: [`rc03-secret-preflight.md`](rc03-secret-preflight.md)
  - D5 blocker-closure plan (`BL-02`, `BL-03`, `B-3`): [`../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md)
  - Consolidated D5 owner decisions (`DR-006` §5.6): [`../../decisions/GY-D5-OWNER-DECISIONS-001.md`](../../decisions/GY-D5-OWNER-DECISIONS-001.md)

---

## A. Execution Identity

### A.1 Protocol Repository Run

| Field | Verified Value |
|---|---|
| Repository | `GraveYield/graveyield-protocol` |
| Workflow filename | `.github/workflows/rc03-secret-preflight.yml` |
| Workflow name | `rc03-secret-preflight` |
| Workflow run URL | https://github.com/GraveYield/graveyield-protocol/actions/runs/48757155068 |
| Numeric run ID | `48757155068` |
| Job URL | https://github.com/GraveYield/graveyield-protocol/actions/runs/48757155068/job/149887429795 |
| Numeric job ID | `149887429795` |
| Job name | `check RC-0.3 protocol secret presence and URL syntax` |
| Branch | `main` |
| Exact commit SHA | `ebecaf0fbea69ed1773afae00f64c78a293a7354` |
| Trigger event | `workflow_dispatch` |
| Run started (UTC) | `2026-12-11T09:45:45Z` |
| Run completed (UTC) | `2026-12-11T09:45:54Z` |
| Job started (UTC) | `2026-12-11T09:45:49Z` |
| Job completed (UTC) | `2026-12-11T09:45:53Z` |
| Final run status / conclusion | `completed` / `success` |
| Final job status / conclusion | `completed` / `success` |

**Completed job steps:**

1. `Set up job` — `completed` / `success`
2. `Verify SNAPSHOTTER_RPC_URL presence and http(s) URL syntax (no network)` — `completed` / `success`
3. `Complete job` — `completed` / `success`

### A.2 Indexer Repository Run

| Field | Verified Value |
|---|---|
| Repository | `GraveYield/grave-indexer` |
| Workflow filename | `.github/workflows/rc03-secret-preflight.yml` |
| Workflow name | `rc03-secret-preflight` |
| Workflow run URL | https://github.com/GraveYield/grave-indexer/actions/runs/48757581300 |
| Numeric run ID | `48757581300` |
| Job URL | https://github.com/GraveYield/grave-indexer/actions/runs/48757581300/job/149888889370 |
| Numeric job ID | `149888889370` |
| Job name | `check RC-0.3 indexer secrets, URL syntax, and hostname independence` |
| Branch | `main` |
| Exact commit SHA | `c4de7f8f6e1fab37cc134549d300d0f7de6c8259` |
| Trigger event | `workflow_dispatch` |
| Run started (UTC) | `2026-12-11T09:48:27Z` |
| Run completed (UTC) | `2026-12-11T09:48:35Z` |
| Job started (UTC) | `2026-12-11T09:48:31Z` |
| Job completed (UTC) | `2026-12-11T09:48:35Z` |
| Final run status / conclusion | `completed` / `success` |
| Final job status / conclusion | `completed` / `success` |

**Completed job steps:**

1. `Set up job` — `completed` / `success`
2. `Verify RC-0.3 indexer secrets without network or secret exposure` — `completed` / `success`
3. `Complete job` — `completed` / `success`

---

## B. Checks Performed

Verified directly against `.github/workflows/rc03-secret-preflight.yml` on each repository's `main` branch at the exact run commits above:

1. **Secret presence and non-whitespace checks:**
   - **Protocol (`GraveYield/graveyield-protocol`):** Verified `SNAPSHOTTER_RPC_URL` is present, a string, non-empty, and non-whitespace-only (`raw.trim().length > 0`).
   - **Indexer (`GraveYield/grave-indexer`):** Verified `SNAPSHOTTER_RPC_URL`, `GY_REVALIDATION_RPC_URL`, and `GY_CLAIMS_PRODUCER_TOKEN` are each present, a string, non-empty, and non-whitespace-only. (`GY_CLAIMS_GITHUB_TOKEN` is not a repository secret requirement under the current publication workflow contract, which uses the automatic `GITHUB_TOKEN` with `permissions: contents: write`.)
2. **URL syntax and hostname checks:**
   - **Protocol:** Verified `SNAPSHOTTER_RPC_URL` parses via `new URL(raw.trim())`, uses `http:` or `https:`, and has a non-empty hostname.
   - **Indexer:** Verified both `SNAPSHOTTER_RPC_URL` and `GY_REVALIDATION_RPC_URL` parse via `new URL(raw.trim())`, use `http:` or `https:`, and have non-empty normalized hostnames (`parsed.hostname.toLowerCase().replace(/\.+$/, "")`).
3. **Indexer hostname distinction check:**
   - **Indexer:** Verified the normalized hostnames of `SNAPSHOTTER_RPC_URL` and `GY_REVALIDATION_RPC_URL` are distinct (`producerHost !== revalHost`), using the same hostname-normalization principles as `revalidationEndpointIdentityKey` in `src/claimsRevalidation.ts`.

No secret values, endpoint URLs, hostnames, tokens, or credentials were printed, echoed, hashed, serialized, or included in workflow outputs or logs.

---

## C. Execution Boundary

These two runs were strictly side-effect-free preflight executions (`permissions: {}`, no repository checkout, no build, no third-party actions; their workflow code made no network or RPC requests, though `permissions: {}` on `ubuntu-latest` does not disable runner-level outbound networking). The scripts read configured values in memory from `process.env` solely to check presence, syntax, and normalized hostname distinction, without disclosing or logging any values. Specifically, they **did not**:

- Make public Devnet, Testnet, or Mainnet RPC requests.
- Verify Solana Mainnet-Beta genesis identity (`getGenesisHash` was not called).
- Verify RPC provider infrastructure independence (`OD-2` / `BL-02`).
- Compare `SNAPSHOTTER_RPC_URL` secret values byte-for-byte across `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer`.
- Verify `GY_CLAIMS_PRODUCER_TOKEN`'s actual GitHub permission scope (`actions:read` on `GraveYield/graveyield-protocol`).
- Execute producer, revalidation, publication, deployment, transaction, or lifecycle operations.
- Establish D5 operational acceptance (`0 of 9` gates remain passed) or authorize `OD-5`, `OD-6`, or `OD-7`.

---

## D. Evidence Retention and Rerun Policy

These two successful runs (`48757155068` and `48757581300`) are the retained execution evidence for this `RC-0.3` preflight cycle. They do not need to be repeated arbitrarily or on a fixed periodic schedule. A fresh preflight execution should be considered when:

1. A relevant repository secret (`SNAPSHOTTER_RPC_URL`, `GY_REVALIDATION_RPC_URL`, or `GY_CLAIMS_PRODUCER_TOKEN`) is added, changed, or rotated in either repository.
2. Either `.github/workflows/rc03-secret-preflight.yml` workflow implementation changes.
3. A later governed operational gate explicitly requires fresh preflight evidence.
4. An identified failure or integrity concern makes the previous preflight result unreliable.

---

## E. RC-0.3 Status

- **Automated preflight execution component:** **PASSED** (evidenced by protocol run [`48757155068`](https://github.com/GraveYield/graveyield-protocol/actions/runs/48757155068) and indexer run [`48757581300`](https://github.com/GraveYield/grave-indexer/actions/runs/48757581300)).
- **Overall `RC-0.3` status:** **`NOT SATISFIED`**. Owner-reported secret provisioning and passing preflight syntax/presence checks are distinct from full `RC-0.3` satisfaction. The following remain unresolved and require separate owner-side evidence or fail-closed operational demonstration:
  - Exact byte-for-byte equality of `SNAPSHOTTER_RPC_URL` across `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer`.
  - Mainnet-Beta genesis identity of the producer and revalidation endpoints.
  - Verification that `GY_CLAIMS_PRODUCER_TOKEN` is scoped solely to `actions:read` on `GraveYield/graveyield-protocol`.
  - `OD-2` / `BL-02` written provider-infrastructure independence attestations (Helius vs. Alchemy).
  - Any other `RC-0.3` / `BL-03` acceptance requirements not proven by these preflight runs.
