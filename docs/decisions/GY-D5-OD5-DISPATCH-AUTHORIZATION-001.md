# GY-D5-OD5-DISPATCH-AUTHORIZATION-001 — Owner Dispatch Authorization Record (DR-011)

- **Decision ID:** `DR-011`
- **Owner Decision / Precondition / Blocker:** `OD-5` / `RC-0.8` / `B-6` (`BL-01`)
- **Decision Date:** 2026-12-16 (`UTC`)
- **Owner / Sole Designated Authorizer:** `sethoshi18`
- **Disposition:** **`OWNER-AUTHORIZED (SINGLE GENUINE PRODUCER RUN ONLY)`** (`RC-0.8` / `OD-5` / `B-6` / `BL-01` satisfied for Phase 0 scheduling; canonical on `main` upon owner merge of this PR)
- **Authorized Workflow:** [`.github/workflows/claims-snapshot.yml`](../../.github/workflows/claims-snapshot.yml) (`name: grave-snapshotter-cli`)
- **Authorized Dispatch Ref:** `refs/heads/main` (`main` at post-`DR-011` merge commit)
- **Related Governing Records:**
  - `OD-1` / `RC-0.1` (`DR-009`): [`GY-D5-OD1-CLOSURE-001.md`](GY-D5-OD1-CLOSURE-001.md)
  - `OD-2` / `RC-0.2` (`DR-008`): [`GY-D5-OD2-RESOLUTION-001.md`](GY-D5-OD2-RESOLUTION-001.md)
  - `RC-0.3` (`B-3` / `BL-03`): [`rc03-owner-verification-evidence-2026-12-16.md`](../ops/d5-run-preparation/rc03-owner-verification-evidence-2026-12-16.md)
  - `OD-8` / `RC-0.4`: [`od8-effective-branch-protection-verification-2026-12-11.md`](../ops/d5-run-preparation/od8-effective-branch-protection-verification-2026-12-11.md)
  - `OD-3` / `RC-0.5` (`DR-010`): [`GY-D5-OD3-SINK-LEDGER-001.md`](GY-D5-OD3-SINK-LEDGER-001.md) · [`gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`](../ops/d5-run-preparation/track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json)
  - `OD-4` / `RC-0.6` (`DR-007`): [`GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](GY-D5-OD4-PRODUCTION-PARAMETERS-001.md)
  - `RC-0.7` / `BL-06`: [`BL-06-DISPOSITION-2026-12-16.md`](../ops/d5-run-preparation/track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md) · [`gy-rb05-fishin-wsol-2026-12-16-01.json`](../ops/d5-run-preparation/track-b/BL-06/gy-rb05-fishin-wsol-2026-12-16-01.json)
  - Run-day checklist (`RC-0.8`..`RC-4.4`): [`run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md)

---

## 1. Phase 0 Pre-Dispatch Verification (`RC-0.1`..`RC-0.7`)

All seven pre-dispatch preconditions (`RC-0.1` through `RC-0.7`) are closed on `main` prior to this authorization:
- `RC-0.1` (`OD-1` / `BL-04`): `OWNER-CLOSED` (`DR-009`, Gemini Agent; Drive archive + encrypted backup remain `UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`)
- `RC-0.2` (`OD-2` / `BL-02`): `OWNER-RESOLVED` (`DR-008`; Helius/Alchemy infrastructure independence remains `UNVERIFIED`)
- `RC-0.3` (`B-3` / `BL-03`): `SATISFIED` (cross-repo `SNAPSHOTTER_RPC_URL` parity, Mainnet-Beta `getGenesisHash`, `GY_CLAIMS_PRODUCER_TOKEN` `actions:read` scope)
- `RC-0.4` (`OD-8` / `BL-03`): `SATISFIED` (ruleset `16172420` on `main`, `protected: true`)
- `RC-0.5` (`OD-3` / `BL-05`): `OWNER-CLOSED` (`DR-010`, explicit-empty `gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`, `297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`)
- `RC-0.6` (`OD-4` / `BL-07`): `OWNER APPROVED` (`DR-007`, FISHIN/WSOL Mainnet-Beta `finalized`)
- `RC-0.7` (`BL-06` / `GY-OPS-RB-05`): `SATISFIED` (`QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY` at slot `482128980`, `manifest_sha256: 7714049b4fec9fca9e3cc26621924c4dfa0096e104e9eea697480463667aa253`, independent-agent `CONCUR`)

## 2. Exact Authorized Dispatch Parameters (`DR-007` / `DR-010`)

Protocol owner `sethoshi18` explicitly authorizes **exactly ONE (1)** genuine read-only dispatch of `claims-snapshot.yml` (`grave-snapshotter-cli`) on `refs/heads/main` with the following immutable inputs:

| Parameter | Exact Authorized Value |
|---|---|
| `workflow` | `.github/workflows/claims-snapshot.yml` (`grave-snapshotter-cli`) |
| `ref` | `refs/heads/main` (post-`DR-011` merge commit) |
| `pool` | `B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP` |
| `amm` | `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8` |
| `lp_mint` | `CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB` |
| `commitment` | `finalized` |
| `sink_ledger` | Exact UTF-8 bytes of `docs/ops/d5-run-preparation/track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json` (`297` bytes with trailing LF, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`) |

- **Exact-Byte `sink_ledger` Transport Rule:** Because `claims-snapshot.yml` stages the ledger via `printf '%s\n' "$SNAP_SINK_LEDGER" > sink-ledger.json` while GitHub's web `workflow_dispatch` UI strips newlines from `type: string` inputs, the operator must dispatch via the GitHub Actions REST API passing the exact `296`-byte body (without trailing LF) so `printf '%s\n'` reproduces the exact `297`-byte `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603` SHA-256.

## 3. Authorized Scope & Non-Authorization Boundaries

- **Authorized Scope:**
  1. Dispatching this single read-only `claims-snapshot.yml` producer run on `main` (`RC-3.1`).
  2. Immediate copy-out and local digest verification of `claims-artifact.json`, `claims-artifact-provenance`, `sink-ledger.json`, and secret-redacted `ci-log.txt` (`RC-3.2`–`RC-3.4`).
  3. Standalone independent revalidation via `claimsRevalidationCli` using `GY_REVALIDATION_RPC_URL` (Alchemy) against the copied-out bytes (`RC-4.1`–`RC-4.3`).
- **Explicitly NOT Authorized (Preserved Boundaries):**
  - Does **not** authorize `OD-6` (`RC-0.9` / `BL-08` `publish-claims-artifact.yml` publication), `OD-7` final D5 operational acceptance, any on-chain transaction, any Devnet/Testnet/Mainnet deployment, or activating `GY_CLAIMS_ACTIONABILITY_GATE` (remains **`OFF`**).
  - Does **not** mark any D5 gate `PASS`; D5 operational acceptance remains **`0 of 9` gates passed (`NOT READY`)** until Phase 3–6 evidence and independent review complete.
  - `OD-2` infrastructure independence remains **`UNVERIFIED`** (`DR-008`); `OD-1` Drive archive + separate encrypted backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`** (`DR-009`).

## 4. Amendment 1 (2026-12-16) — Replacement Producer Dispatch Authorization (Run #2)

- **Prior Attempt Disposition:** Producer Run #1 (`run_id: 49766052737`, `head_sha: 866c02706a165e0ae9d65f3583576305e035ea60`) failed in Step 9 (`final_supply` `UiAccount` base64 deserialization); no claims artifact was sealed.
- **Remediation Merged:** Fixed in PR #171 (`2d722543e7190ce0918c914b1e4e87905503f497`, 19/19 active CI checks passed).
- **Replacement Authorization:** Protocol owner `sethoshi18` explicitly authorizes **exactly ONE (1) replacement genuine read-only dispatch (Run #2)** of `.github/workflows/claims-snapshot.yml` (`grave-snapshotter-cli`) on `refs/heads/main` (post-Amendment-1 merge commit) using the identical immutable `DR-007` / `DR-010` parameters in Section 2 and the exact-byte `sink_ledger` transport rule.
- **Unchanged Boundaries:** All Section 3 authorized scope (`RC-3.1`–`RC-3.4`, `RC-4.1`–`RC-4.3`) and non-authorization boundaries (`OD-6`, `OD-7`, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, `OD-2` `UNVERIFIED`, `OD-1` Drive archive `UNVERIFIED`, D5 `0 of 9`) remain strictly in force.
