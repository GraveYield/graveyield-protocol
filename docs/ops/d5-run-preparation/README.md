# D5 run-day preparation materials

- **Date:** 2026-12-04 (UTC+8); live GitHub API baseline retrieval 2026-12-04T03:49Z.
- **Type:** documentation-only preparation package (blocker-closure plan Track A, steps A-1 / A-2 / A-3, plus the A-4 documentation index row).
- **Status:** PREPARATION ONLY. Nothing in this directory executes, schedules, authorizes, or simulates any operational step, and no D5 gate status is changed by these files.

## Non-authorization banner (read first)

This directory contains templates, checklists, and plans for a **future,
owner-authorized** D5 operational acceptance run. It does **not** constitute:

- an authorization to dispatch `claims-snapshot.yml` or
  `publish-claims-artifact.yml` (owner decisions OD-5 / OD-6 of the
  blocker-closure plan are outstanding and untouched);
- operational acceptance evidence of any kind. Per the owner decision record
  (ODR §6): merged PRs, green CI, mocked workflows, and synthetic runs are
  explicitly not acceptance evidence — and that rule applies to these
  preparation documents as well;
- any change to `GY_CLAIMS_ACTIONABILITY_GATE` (the expected posture is OFF /
  fail-closed, which is a documented configuration, not an observed fact; the
  deployed runtime value remains UNVERIFIED pending an owner-side read-back
  and is untouched by this work);
- any secret handling. Secret **names** are referenced only where the
  governing records already name them; no secret value is requested, read,
  recorded, or transmitted anywhere in these materials.

**D5 remains NOT READY** until every Roadmap v1.4 §5.2 gate is demonstrated by
a single genuine validated producer run with independently reviewable
evidence (blocker-closure plan §0, preserved verdict). No field in these
templates may be pre-filled with a value that does not yet exist; unfilled
fields carry explicit placeholder tokens instead of invented values.

## What is in this directory

| File | Blocker-closure plan step | Purpose |
|---|---|---|
| [`evidence-bundle-template.md`](evidence-bundle-template.md) | A-1 | Evidence-bundle directory specification, MANIFEST field-by-field specification, digest recipes, and alignment mapping to the producer provenance sidecar (`.github/workflows/claims-snapshot.yml`, provenance step) and the `graveyield.claims-revalidation.v1` evidence record (`grave-indexer` `src/claimsRevalidation.ts:733-755`), plus the unresolved-fields register. |
| [`MANIFEST.template.json`](MANIFEST.template.json) | A-1 | Machine-readable MANIFEST skeleton with explicit `TO-BE-CAPTURED-AT-RUN-TIME` / `OWNER-DECISION-REQUIRED` / `OWNER-READBACK-REQUIRED` placeholders. |
| [`run-day-checklist.md`](run-day-checklist.md) | A-2 | Ordered run-day checklist separating preparation steps from owner-authorized actions; dispatch-input validation with digest capture; artifact copy-out procedure; retention gap analysis. |
| [`fail-closed-demonstration-matrix.md`](fail-closed-demonstration-matrix.md) | A-3 | The ten §5.2 gate-8 failure classes mapped to test conditions, expected fail-closed behavior, implementation/test locations, evidence to capture, existing automated coverage, and the operational demonstrations still required. |

The blocker-closure plan's Track A-4 (documentation sync) is satisfied by the
single index row added under "Operations" in [`../../README.md`](../../README.md)
—the minimal discoverability change; no other index entries are altered.

## Governing documents (unchanged by this package)

- Roadmap v1.4, committed canonical copy:
  [`../../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](../../GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md)
  (§5.2 "D5 — required operational acceptance gates", items 1-9; "Preserved
  trust boundary"; §6 cross-cutting requirements).
- D5 Operational Acceptance Readiness Audit:
  [`../../assessments/D5_Operational_Acceptance_Readiness_Audit.md`](../../assessments/D5_Operational_Acceptance_Readiness_Audit.md)
  (§5 evidence-bundle structure — adopted verbatim as the bundle layout here).
- Correction Addendum v1.1:
  [`../../assessments/D5_Readiness_Audit_Correction_Addendum_v1.1.md`](../../assessments/D5_Readiness_Audit_Correction_Addendum_v1.1.md)
  (§4 gate-4 settlement: anchor slot ≥ artifact snapshot slot; no on-chain
  anchor transaction required or implemented).
- Blocker-closure plan (PR #132, merged 2026-12-04):
  [`../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](../../assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md)
  (Track A steps, owner-decision register OD-1..OD-8, scheduling checkpoint).
- Locker-screening runbook: [`../GY-OPS-RB-05.md`](../GY-OPS-RB-05.md)
  (§3 required inputs; R7 RFC 8785 manifest recipe; R8 independent review;
  R10 limitations; retention rule, line 153).
- Producer workflow spec: [`../../claims-snapshot-workflow.md`](../../claims-snapshot-workflow.md)
  (status: **prepared, not operational** — preserved verbatim by this package).

## Baseline this package was written against

Live default-branch HEADs fetched via the GitHub API at 2026-12-04T03:49Z
(and re-verified by shallow clone at the same time):

| Repository | Branch | HEAD SHA |
|---|---|---|
| GraveYield/graveyield-protocol | `main` | `3f6400dff567651abc4084ffa56141efe9078432` (merge of PR #132) |
| GraveYield/grave-indexer | `main` | `690c47a5ea2339db5ccfbaad19d0d9e4a76bd805` (merge of PR #12) |
| GraveYield/salvor-bots | `main` | `01a222a064698ecc2bf33c87522aff1fa5e20cb9` (merge of PR #14) |
| GraveYield/graveyield-console | `main` | `17b40451e99d9f2bc8f7e8fb0b4f9a39a1ebe7ad` (merge of PR #23) |
| GraveYield/graveyield-site | `main` | `fd9eb69a1711bc0764e82c627750964a38d2daf0` (merge of PR #2) |

PR #132 ("D5 operational acceptance blocker-closure plan") is confirmed
MERGED at 2026-12-04T02:49:34Z; its merge commit is the `graveyield-protocol`
`main` HEAD above. Later commits supersede file/line citations (line numbers
in this package were verified at the HEADs above).

## Boundaries honored by this package

- No producer dispatch (positive or negative), no deployment, no artifact
  publication, no on-chain transaction, no configuration change.
- Documentation-only files; no code, workflow, governing specification, or
  owner-approved decision is modified.
- No gate is marked PASS anywhere; the D5 NOT READY verdict is preserved.
- No credentials, tokens, or credential-bearing URLs appear in these files;
  RPC endpoints are referenced by secret name only (`SNAPSHOTTER_RPC_URL`,
  `GY_REVALIDATION_RPC_URL`), never by value or URL.
