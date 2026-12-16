# Track B BL-06 / RC-0.7 Disposition Record (2026-12-16)

- **Precondition / Blocker:** `RC-0.7` / `C-1` / `D-2` (`BL-06`)
- **Governing Procedure & Inventory:** [`GY-OPS-RB-05.md`](../../../GY-OPS-RB-05.md) (`v1.1.0`, SHA-256 `da6da326e4c923ca5a4565b4df60b814a6bfa6f0ee5438bde6161b9d90b5783f`) · [`locker-inventory.json`](../../../locker-inventory.json) (`v1.0.0`, SHA-256 `3cf6e6a386cd5c9f91270f475b3b617033d7b9f028973626a4c295727d0a832a`)
- **Screening Artifact (`gy.locker-screening.v2`):** [`gy-rb05-fishin-wsol-2026-12-16-01.json`](gy-rb05-fishin-wsol-2026-12-16-01.json)
  - `run_id`: `gy-rb05-fishin-wsol-2026-12-16-01`
  - `manifest_sha256` (RFC 8785): `7714049b4fec9fca9e3cc26621924c4dfa0096e104e9eea697480463667aa253`
  - Frozen pre-review screening digest (§6.2): `2d93678ee5c26a040d3c1a3e0f306c01793317397d137f5e16aebcceb6ce8029` (`6938` bytes)
  - `evidence_bundle_digest_sha256` (`graveyield.d5-evidence-bundle-digest.v1`): `3f4df2bd72d94ffa55f73726e295677da19cdac6fb59843af2162885a6163041`
- **Independent-Agent R8 Review Report:** [`independent-review-report.md`](independent-review-report.md)
  - Reviewer: **Gemini Agent** (`Gemini Neon 4`, fresh memory-isolated invocation per `DR-009`)
  - Exact Byte Length / `attestation_record_digest_sha256`: `6070` bytes · `5c6a8033ae834c1244f007f653a84eb2a40fe6885851f42244df12e04e6317ee`
  - Verdict: **`CONCUR`** with **`QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY`**
- **Disposition:** **`SATISFIED` (`QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY`)** (recorded 2026-12-16; canonical on `main` upon PR merge)

## Execution Summary (`DR-007` FISHIN/WSOL Pool)

Operator `sethoshi18` executed all 6 finalized read-only `GY-OPS-RB-05` R2–R4 RPC queries via `mainnet.helius-rpc.com` (`2026-12-16T07:52:42.936Z`–`07:52:44.264Z`, finalized slots `482128977`–`482128980`; local raw capture archive `~/rb05-evidence/2026-12-16-fishin-wsol/`):

| Step | Query / Check | Slot | Result | Raw Response SHA-256 |
|------|---------------|------|--------|----------------------|
| R2 | UNCX `GlobalLpMintMarker` PDA (`EegFmospkEF9ETBrcYa99oXCLpcybuVfxKxZJ6EzNgRQ`, bump `254`) | `482128977` | `marker_present: false` | `d712fca8a3aa9980f9351d86b221796a4d46d46051647cecaf467c335185e8cf` |
| R3 | UNCX `TokenLock` (`GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo`, `dataSize: 146`, offset `41`) | `482128977` | `0` accounts | `334a4c8a55b988fc175c8574c3153f02593a2e0855f89017105ac6e4f96936c8` |
| R4 (mint) | LP mint `getAccountInfo` (`CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB`) | `482128978` | Owner `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA` (`token2022_extensions: null`) | `8dda9ef821445801779bb28640237aa10cbed8672142432055bac1ce8d3d9405` |
| R4 (SPL) | Classic SPL `getProgramAccounts` (`dataSize: 165`, offset `0`) | `482128978` | `7` valid `Initialized` accounts (`5812953404769` raw LP) | `ec2a140b7c48654663d137503fd8b65e449f274cd30f89c8177e991ec2c3e3ef` |
| R4 (cross) | Token-2022 cross-program `getProgramAccounts` (offset `0`) | `482128979` | `0` accounts | `980b56d678d120715bf44a2ad8c42b1c37ce11aa6d4ef09335d2a0ee5bf9558b` |
| R4 (owners) | `getMultipleAccounts` on all `7` unique owners | `482128980` | `7/7` System Program (`11111111111111111111111111111111`) EOAs (`executable: false`, `data_len: 0`, `known_holder_wallet`; `0` PDAs, `0` unknown custodians) | `6686a48e133993964d8cceca6553989685f9a535aa705660e2ecdc1216d65a73` |

## Mandatory Determination Wording & Scope Limits (`R6` / `R10`)

> No lock was found within the queried program inventory and generic custody enumeration at slot 482128980. Best-effort screening against a ratified inventory — not universal detection.

- **Inventory Boundary (`v1.0.0`):** UNCX (`GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo`) is the sole `query_authoritative` locker in `docs/ops/locker-inventory.json` `v1.0.0`. Streamflow, Team Finance, and PinkSale are `candidate_unverified` (`program_id: null`) and were not queried; expanding `locker-inventory.json` to `v1.1.0` for protocol-wide coverage (`DR-003` / `Q-04`) is tracked as a post-D5 follow-up.
- **Canonical Path Note:** The committed `gy-rb05-fishin-wsol-2026-12-16-01.json` uses the canonical `GY-D5-AGENT-REVIEW-001` §6.2 bundle path `03-reconciliation/gy-locker-screening-gy-rb05-fishin-wsol-2026-12-16-01.json` (`evidence_bundle_digest_sha256: 3f4df2bd72d94ffa55f73726e295677da19cdac6fb59843af2162885a6163041`). The verbatim pre-canonicalization R8 review report (`independent-review-report.md`, `CONCUR` by **Gemini Neon 4**) cited the earlier draft path `03-locker-screening/locker-screening.json` over the identical 6 finalized R2–R4 RPC captures and 7/7 EOA owners; protocol owner `sethoshi18` accepted the existing R8 `CONCUR` report without re-invocation.

## Non-Authorization Boundary

`OD-5` dispatch authorization (`RC-0.8` / `BL-01`), `OD-6` publication authorization (`RC-0.9`), and `OD-7` acceptance remain open. `OD-2` infrastructure independence remains **`UNVERIFIED`**, `OD-1` Drive archive + backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, and D5 remains **`0 of 9` gates passed (`NOT READY`)**.
