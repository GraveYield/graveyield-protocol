# OD-8 Effective Branch-Protection Verification Record (2026-12-11)

- **Decision / Precondition:** `OD-8` / `RC-0.4` (branch-protection component of `BL-03` / `B-3`)
- **Verification Date:** 2026-12-11
- **Repository:** `GraveYield/graveyield-protocol`
- **Branch:** `main`
- **Verified Base HEAD:** `a9156c12b4e999aa347bf8f72181926bb44d5733`
- **Execution Classification:** Category A only (documentation-only verification record — zero ruleset modifications, zero secret handling, zero public RPC calls, zero operational authorization)
- **Status:** **OWNER APPROVED & TECHNICALLY SATISFIED** (effective ruleset verified live and explicitly accepted by the protocol owner on 2026-12-11; canonical `OD-8` closure on `main` takes effect upon owner merge and verification of this PR)
- **Related Governing Documents:**
  - Run-day checklist (`RC-0.4`): [`run-day-checklist.md`](run-day-checklist.md)
  - D5 blocker-closure plan (`OD-8`, `BL-03`, `B-3`): [`../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md)
  - Consolidated D5 owner decisions (`DR-006` §5.6 `OD-8` verification direction): [`../../decisions/GY-D5-OWNER-DECISIONS-001.md`](../../decisions/GY-D5-OWNER-DECISIONS-001.md)
  - Producer workflow specification: [`../../claims-snapshot-workflow.md`](../../claims-snapshot-workflow.md)

---

## 1. Live GitHub Branch & Ruleset Verification (2026-12-11)

Live read-only inspection of `GraveYield/graveyield-protocol` branch `main` on **2026-12-11** established the following facts:

### 1.1 Branch API Summary vs. Classic Branch Protection Distinction

| Field | Observed Value |
|---|---|
| Repository | `GraveYield/graveyield-protocol` |
| Branch | `main` |
| Branch API summary (`protected`) | `true` |
| Legacy classic branch protection (`protection.enabled`) | `false` |
| Active repository rulesets | `1` (one) |

**Important distinction:** The GitHub Branches API summary reports `protected: true`, while the legacy `protection.enabled` field is `false`. The **active repository ruleset** (`16172420`) is the effective protection mechanism on `main` — classic branch protection is **not** enabled and must not be represented as enabled.

### 1.2 Active Repository Ruleset Details

| Property | Observed Value |
|---|---|
| Ruleset ID | `16172420` |
| Ruleset name | `main` |
| Target | `branch` |
| Source | `GraveYield/graveyield-protocol` |
| Enforcement | `active` |
| Include condition | `~DEFAULT_BRANCH` |
| Exclusions | `none` |
| Bypass actors | `none` |

### 1.3 Enabled Rules

The active repository ruleset `16172420` enforces three rules on `~DEFAULT_BRANCH` (`main`) with no exclusions and no bypass actors:

1. **Deletion restriction** (prevents branch deletion).
2. **Force-push (`non_fast_forward`) restriction** (prevents non-fast-forward history rewrites).
3. **Pull-request rule** (requires changes to enter via pull request under the parameters below).

### 1.4 Pull-Request Rule Parameters

| Parameter | Observed Value |
|---|---|
| Required approving reviews | `0` |
| Dismiss stale reviews on push | `true` |
| Required reviewers | `none` |
| Code-owner review required | `false` |
| Dismissal restriction | `disabled` |
| Last-push approval required | `false` |
| Required review-thread resolution | `true` |
| Extra approval for unattributed changes | `true` |
| Allowed merge methods | `merge`, `squash`, `rebase` |

---

## 2. Independent Producer-Workflow Ref Gate

Independently of GitHub repository rulesets, the producer workflow [`.github/workflows/claims-snapshot.yml`](../../../.github/workflows/claims-snapshot.yml) (lines 97–106, `P125-01`) enforces a fail-closed branch gate before checkout, build, or any network call:

- It compares `github.ref` against `refs/heads/main`.
- Any dispatch whose `github.ref` is not **exactly** `refs/heads/main` (including feature branches, tags, or PR refs) fails closed immediately.

---

## 3. Explicit Owner Review and Acceptance (2026-12-11)

On **2026-12-11**, the protocol owner explicitly reviewed and accepted the current effective repository ruleset (`16172420`, enforcement `active`, `~DEFAULT_BRANCH`, no exclusions, no bypass actors) — **including its zero-required-approvals setting (`0`)** — as the governing protection posture for `GraveYield/graveyield-protocol` `main`.

- No ruleset modification was requested or authorized.
- No change to the required approving-review count (`0`) was requested or authorized.

---

## 4. Conclusion

**OD-8 effective branch-protection verification is owner-approved and technically satisfied:**

- The GitHub Branches API reports `protected: true` on `GraveYield/graveyield-protocol` `main` via active repository ruleset `16172420` (with no bypass actors and no exclusions).
- `.github/workflows/claims-snapshot.yml` independently pins producer execution to `refs/heads/main` fail-closed.
- The protocol owner has explicitly reviewed and accepted the effective ruleset posture, including `0` required approving reviews.
- This satisfies `RC-0.4` and the branch-protection component of `BL-03`. Canonical closure of `OD-8` on `main` takes effect once the owner merges this PR and verifies the merged contents.

---

## 5. Scope Limitations and Explicit Non-Authorization

This record is strictly **documentation-only** and concerns **configuration verification only**:

- **Does NOT close `BL-02`:** Helius / Alchemy provider-infrastructure independence remains `OPEN / UNVERIFIED`.
- **Does NOT complete `BL-03` or `B-3`:** `BL-03` remains **OPEN** for its remaining cross-repository and publication token requirements; `B-3` is not complete until its separate secret requirements are satisfied.
- **Does NOT satisfy `RC-0.3`:** Secret provisioning, live workflow secret reconciliation, and fail-closed secret-presence checks remain separate and outstanding.
- **Does NOT change D5 operational acceptance status:** D5 remains at **`0 of 9` gates fully passed** (`NOT READY` to schedule the genuine producer run).
- **Explicit non-authorization:** This record grants **zero** operational authorization and does **not** authorize:
  1. Modifying repository rulesets, branch settings, or required approval counts;
  2. Provisioning, inspecting, printing, or modifying secrets;
  3. Dispatching any workflow (including `claims-snapshot.yml` — `OD-5` remains `BLOCKED`);
  4. Making public RPC requests on any Solana cluster;
  5. Running the producer or independent revalidator;
  6. Publishing artifacts (`OD-6` remains `BLOCKED`) or recording final D5 acceptance (`OD-7` remains `BLOCKED`);
  7. Deploying, initializing, transacting, or performing salvage.
