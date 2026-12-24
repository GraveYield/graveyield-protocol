# GraveYield Protocol — documentation

This directory is the **living source of truth** for GraveYield's specifications.
Every spec change lands here as a markdown PR alongside the corresponding code
change. Spec drift is treated as a bug.

## Governing specification

[`PROTOCOL_SPEC.md`](PROTOCOL_SPEC.md) is the frozen Phase 0 specification
(what makes a pool derelict, who proves it, what the protocol guarantees —
including the enforcement matrix and resolved terminology decisions). When
any document below disagrees with it, `PROTOCOL_SPEC.md` wins until a spec
PR revises both.

## Canonical spec set (locked, May 2026)

The spec set is exactly six documents. Anything claiming to be GraveYield
canon outside this list is either superseded or unrelated to the project.

| Document | Living source | Published snapshot |
|----------|---------------|--------------------|
| Whitepaper v4.0 | [`whitepaper.md`](whitepaper.md) | `published/GraveYield_Whitepaper_v4_0.docx` |
| Technical Documentation v4.0 | [`technical-documentation.md`](technical-documentation.md) | [`published/GraveYield_TechnicalDocumentation_v4_0.pdf`](published/GraveYield_TechnicalDocumentation_v4_0.pdf) |
| GraveScanner × GraveVault Combined Tech Doc v3.0 | [`grave-scanner-grave-vault-combined.md`](grave-scanner-grave-vault-combined.md) | `published/GraveScanner_GraveVault_CombinedTechnicalDocumentation_v3_0.docx` |
| Legal Documentation v4.0 | [`legal-documentation.md`](legal-documentation.md) | `published/GraveYield_LegalDocumentation_v4_0.docx` |
| Liquidity Salvage Visual Deck | — | `published/GraveYield_Liquidity_Salvage.pdf` |
| GhostPools Research WP-2026-001r4 | [`ghostpools-research.md`](ghostpools-research.md) | [`published/GhostPools_Research_Paper_WP-2026-001r4.pdf`](published/GhostPools_Research_Paper_WP-2026-001r4.pdf) |

## Execution roadmap

| Topic | Document |
|-------|----------|
| **Engineering & Mainnet Path Roadmap v2.0 (2026-12-25; active post-M1 execution guide anchored at `main @ 528d854` / PR `#191`, `DR-012` D5 9/9 acceptance & `DR-013` M1 15/15 owner acceptance; supersedes historical v1.4 and uncommitted v1.5.1 draft while preserving `DECISIONS.md` and `M1_EXECUTION_SPEC.md`)** | [`GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md`](GraveYield_Roadmap_v2_0_Post_M1_to_Mainnet.md) |
| Revised Engineering and M1 Execution Roadmap v1.4 (2026-11-30; committed historical baseline — superseded as controlling roadmap by **Roadmap v1.5.1** per owner decision `TN-D-0` on `2026-12-06` and now by **Roadmap v2.0**; canonical `v1_5_1.md` file is not committed in `docs/`; governance wording yields to `M1_EXECUTION_SPEC.md` and owner-approved decisions, including [`decisions/GY-D5-OD2-RESOLUTION-001.md`](decisions/GY-D5-OD2-RESOLUTION-001.md) / `DR-008` and [`decisions/GY-D5-OD7-ACCEPTANCE-001.md`](decisions/GY-D5-OD7-ACCEPTANCE-001.md) / `DR-012`) | [`GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md`](GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md) |

## Decision records

| Topic | Document |
|-------|----------|
| Binding decisions gating baseline next steps (NS-1/NS-2/NS-3, M1 `DR-003` & `DR-013`, C2 oracle `DR-004`, D5 owner decisions `DR-005`–`DR-012`) — append-only register | [`DECISIONS.md`](DECISIONS.md) |
| Approved C2 oracle decision (`ORACLE-001` current, zero Pyth dependency today, Pyth planned as Testnet workstream; 2026-12-08) | [`decisions/GY-D5-TRACK-B-002.md`](decisions/GY-D5-TRACK-B-002.md) |
| Consolidated D5 owner-settled decisions (`DR-005` 2026-12-09 & `DR-006` 2026-12-10 addendum: OD-1 Gemini Agent superseding Neon 4 & certification-lifetime + >=2y retention, OD-2 Helius/Alchemy, OD-3 FISHIN/WSOL candidate, OD-4 `finalized` commitment, OD-8/RC-0 prep direction, C2 `ORACLE-001`/Pyth Testnet, D5-first Testnet sequencing) | [`decisions/GY-D5-OWNER-DECISIONS-001.md`](decisions/GY-D5-OWNER-DECISIONS-001.md) |
| D5 OD-4 production parameters fixed (`DR-007`, 2026-12-11: Mainnet-Beta FISHIN/WSOL pool, Raydium AMM V4, base/quote/LP mints, Classic SPL Token program, Helius and Alchemy allocation, `main` dispatch branch, `finalized` commitment per `DR-006` §5.5; `OD-5` remains BLOCKED) | [`decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md) |
| D5 OD-2 owner acceptance of provider infrastructure residual risk (`DR-008`, 2026-12-11 + 2026-12-17 post-D5 Infura addendum: `OD-2` `OWNER-RESOLVED`, `BL-02` `OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`, infrastructure independence `UNVERIFIED` preserved after D5 Infura switch) | [`decisions/GY-D5-OD2-RESOLUTION-001.md`](decisions/GY-D5-OD2-RESOLUTION-001.md) |
| D5 OD-1 owner evaluation & closure of independent agent reviewer qualification (`DR-009`, 2026-12-16: `OD-1` / `BL-04` / `RC-0.1` `OWNER-CLOSED` for **Gemini Agent**, four Gate 9 operating controls binding; `GraveYield / D5 / Evidence Archive` + encrypted backup `UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`; Gate 9 `NOT DEMONSTRATED`; D5 remains `0/9` gates) | [`decisions/GY-D5-OD1-CLOSURE-001.md`](decisions/GY-D5-OD1-CLOSURE-001.md) |
| D5 OD-3 governed per-pool sink ledger approval (`DR-010`, 2026-12-16: owner approved explicit-empty `297`-byte `gy.sink-ledger.v1` for FISHIN/WSOL, SHA-256 `14c63baf...`, paired with independent-agent `CONCUR` attestation) | [`decisions/GY-D5-OD3-SINK-LEDGER-001.md`](decisions/GY-D5-OD3-SINK-LEDGER-001.md) |
| D5 OD-5 owner dispatch authorization (`DR-011`, 2026-12-16: authorizes **one** genuine read-only `claims-snapshot.yml` run on `refs/heads/main` with `DR-007` FISHIN/WSOL parameters and `DR-010` `297`-byte sink ledger + copy-out + standalone Alchemy revalidation; `OD-6`/`OD-7` remain NOT authorized, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, D5 remains `0/9` gates) | [`decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md`](decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md) |
| D5 OD-7 operational acceptance record (`DR-012`, 2026-12-16, PR #173 `3cbdf0a`: **9/9 CLOSED — `PASS_WITH_QUALIFICATIONS`**, `GY_D6_D5_ACCEPTANCE_REF=GY-D5-ACCEPTANCE-2026-12-16-49812064947`; `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and `OD-2` `UNVERIFIED` preserved) | [`decisions/GY-D5-OD7-ACCEPTANCE-001.md`](decisions/GY-D5-OD7-ACCEPTANCE-001.md) |
| M1 final owner acceptance record (`DR-013`, 2026-12-24, `M1-RUN-2026-12-23-06` / run baseline `f06c0ac` / PR `#191` `528d854`: **15/15 CLOSED — `PASS_WITH_OWNER_WAIVERS`**, Path 0A waivers on `DEV-01`..`DEV-05` gated on Phase 4 zero-deviation rehearsal; `D-16`/`G-18b` `UNAVAILABLE`; `OWN-13` PR `#13`/`#14` `CLOSED UNMERGED / RETIRED` & `O7` carried to Phase 2 `P2.3`; `GY_CLAIMS_ACTIONABILITY_GATE=OFF` & §8 non-claims preserved) | [`decisions/GY-M1-ACCEPTANCE-001.md`](decisions/GY-M1-ACCEPTANCE-001.md) |
| Pyth Network Testnet integration design & validation plan (Category A design/test matrix; technical role open; 2026-12-08) | [`testnet/GY-TN-PYTH-001.md`](testnet/GY-TN-PYTH-001.md) |
| D5-to-Testnet execution path & source-backed readiness matrix (`TN-D-6 = Option 2`; Category A reconciliation; 2026-12-08) | [`testnet/GY-TN-READINESS-001.md`](testnet/GY-TN-READINESS-001.md) |


## Architecture deep-dives

| Topic | Document |
|-------|----------|
| Eligibility anchors and the two-phase model | [`architecture/eligibility-anchors.md`](architecture/eligibility-anchors.md) |
| Charter invariants (the things governance cannot change) | [`architecture/charter-invariants.md`](architecture/charter-invariants.md) |
| Priority-fee policy (Charter ceiling + operator margin) | [`architecture/priority-fee-policy.md`](architecture/priority-fee-policy.md) |

## Reference

| Topic | Document |
|-------|----------|
| Error codes (Scanner 6000-6019, Vault 7000-7014) | [`error_codes.md`](error_codes.md) |
| **Authoritative NS-3 project baseline** (2026-11-17 — the current-state reference: deployment, provenance, cross-repo status, deferred work, gap register, owner decisions) | [`BASELINE_REPORT_NS3.md`](BASELINE_REPORT_NS3.md) |
| Phase 0 baseline (verified on-chain + repo state, 2026-10-24; blocker register, devnet usability decision, next steps) — **historical record of the NS-1/NS-2 era, superseded as the current-state reference by [`BASELINE_REPORT_NS3.md`](BASELINE_REPORT_NS3.md)** | [`BASELINE_REPORT.md`](BASELINE_REPORT.md) |
| W2 NS-3 Devnet deployment acceptance (owner-executed 2026-11-12; recorded 29/29 + 27/27 verifier results, tx signatures, scope limits) | [`w2-ns3-acceptance/W2_NS3_POST_DEPLOYMENT_ACCEPTANCE.md`](w2-ns3-acceptance/W2_NS3_POST_DEPLOYMENT_ACCEPTANCE.md) |
| Independent read-only NS-3 Devnet re-verification (2026-11-15; 14/14 checks at finalized slot 522363929, epoch 1209; recorded from the merged PR #110 description) | [`w2-ns3-acceptance/INDEPENDENT_READONLY_VERIFICATION_2026-11-15.md`](w2-ns3-acceptance/INDEPENDENT_READONLY_VERIFICATION_2026-11-15.md) |
| W1 NS-3 lifecycle-rehearsal inspection (pre-modification harness inspection: works / NS-2-specific / NS-3-ready / adapt / missing / mocked / owner-gated) | [`W1_NS3_REHEARSAL_INSPECTION.md`](W1_NS3_REHEARSAL_INSPECTION.md) |

## Session assessments and handoff volumes

Working session records — the historical engineering record, not canon. When
anything below disagrees with the canonical spec set, the canonical set wins.

| Topic | Document |
|-------|----------|
| Phase 3 readiness assessment (independent repo/CI/test verification before the P3-A pass) | [`assessments/phase3-assessment.md`](assessments/phase3-assessment.md) |
| Next-milestone assessment, post-Phase 3 (state re-verification, on-chain account census, blocker register, W1 recommendation; 2026-10-27) | [`assessments/phase4-assessment.md`](assessments/phase4-assessment.md) |
| D5 operational acceptance readiness audit (read-only, source-backed; nine-gate acceptance matrix, prerequisites, dependency-ordered execution plan, evidence-bundle structure; 2026-12-03; verdict: **NOT READY** to schedule the genuine producer run) | [`assessments/D5_Operational_Acceptance_Readiness_Audit.md`](assessments/D5_Operational_Acceptance_Readiness_Audit.md) |
| Correction addendum v1.1 to the D5 readiness audit (2026-12-03; corrects the D6-4/D6-5 implementation-record status, narrows the actionability-gate statement to repository evidence, and resolves the gate-4 interpretation per Roadmap v1.4 §5.2 — anchor ≥ snapshot slot, no on-chain anchor transaction required; D5 verdict preserved) | [`assessments/D5_Readiness_Audit_Correction_Addendum_v1.1.md`](assessments/D5_Readiness_Audit_Correction_Addendum_v1.1.md) |
| D5 operational acceptance blocker-closure plan (2026-12-04; re-baselined against live five-repo HEADs after PR #131; nine-gate status matrix, blocker register, owner-decision register, dependency-ordered closure plan across five responsibility tracks, scheduling checklist; verdict preserved: **NOT READY**; documentation/planning only) | [`assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md`](assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md) |
| Phase 2 engineering handoff volume (indexer pipeline architecture, oracle interface, live evidence; 2026-10-26, docx) | [`handoffs/GraveYield_Engineering_Handoff_Phase2_2026-10-26.docx`](handoffs/GraveYield_Engineering_Handoff_Phase2_2026-10-26.docx) |

## Operations

| Topic | Document |
|-------|----------|
| Devnet launch runbook (deploy, initialize, emergency-control drill) | [`DEVNET.md`](DEVNET.md) |
| Ops runbook (Phase 11 services: indexer, vault observer, Merkle service, alerting, scenarios) | [`OPS.md`](OPS.md) |
| Adversary battery (Phase 12: 15 threat classes, refusal proofs, findings ledger) | [`ADVERSARY.md`](ADVERSARY.md) |
| D5 run-day preparation materials (blocker-closure plan Track A-1/A-2/A-3; evidence-bundle + MANIFEST template aligned with the producer provenance sidecar and `graveyield.claims-revalidation.v1`, run-day checklist with copy-out procedure and retention gap analysis, fail-closed demonstration matrix for the §5.2 gate-8 classes; 2026-12-04; preparation only — no operational execution performed, no gate status changed, D5 verdict preserved) | [`ops/d5-run-preparation/README.md`](ops/d5-run-preparation/README.md) |
| D5 OD-8 effective branch-protection verification record (2026-12-11; live ruleset `16172420` on `main`, `protected: true` with legacy `protection.enabled: false`, owner acceptance of `0` required approvals; satisfies `RC-0.4` and the branch-protection component of `BL-03` only — `RC-0.3`, `BL-02`, `BL-03` remaining items, and `OD-5`–`OD-7` remain open) | [`ops/d5-run-preparation/od8-effective-branch-protection-verification-2026-12-11.md`](ops/d5-run-preparation/od8-effective-branch-protection-verification-2026-12-11.md) |
| D5 RC-0.3 secret-preflight execution evidence record (2026-12-11; protocol run `48757155068` and indexer run `48757581300` passed read-only presence, URL-syntax, and hostname-distinction checks with zero RPC and no secret-value disclosure or logging; `RC-0.3` remains `NOT SATISFIED` pending cross-repo `SNAPSHOTTER_RPC_URL` equality, Mainnet-Beta genesis identity, and `GY_CLAIMS_PRODUCER_TOKEN` scope) | [`ops/d5-run-preparation/rc03-secret-preflight-execution-evidence-2026-12-11.md`](ops/d5-run-preparation/rc03-secret-preflight-execution-evidence-2026-12-11.md) |
| D5 OD-2 Track B disposition record (2026-12-11; links to `GY-D5-OD2-RESOLUTION-001.md` / `DR-008`; preserves historical `MANIFEST.json` and Helius/Alchemy attestation requests untouched; records `OD-2` `OWNER-RESOLVED`, `BL-02` `OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`, infrastructure independence `UNVERIFIED`) | [`ops/d5-run-preparation/track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md`](ops/d5-run-preparation/track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md) |
| D5 OD-1 Track B disposition record (2026-12-16; links to `GY-D5-OD1-CLOSURE-001.md` / `DR-009`; preserves all historical `OD-1` qualification dossier files untouched; records `OD-1` / `BL-04` / `RC-0.1` `OWNER-CLOSED`, production archive `UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`, Gate 9 `NOT DEMONSTRATED`) | [`ops/d5-run-preparation/track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md`](ops/d5-run-preparation/track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md) |
| D5 RC-0.3 owner verification & closure evidence record (2026-12-16; complements 2026-12-11 preflight runs `48757155068` / `48757581300`; records owner-confirmed cross-repo `SNAPSHOTTER_RPC_URL` parity, Mainnet-Beta `getGenesisHash` for `mainnet.helius-rpc.com` and `solana-mainnet.g.alchemy.com`, and `GY_CLAIMS_PRODUCER_TOKEN` remediated to `Actions: Read-only` + `Metadata: Read-only` on `GraveYield/graveyield-protocol` only; satisfies `RC-0.3` / `BL-03` remainder — `OD-2` infrastructure independence remains `UNVERIFIED`, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, D5 `0 of 9`) | [`ops/d5-run-preparation/rc03-owner-verification-evidence-2026-12-16.md`](ops/d5-run-preparation/rc03-owner-verification-evidence-2026-12-16.md) |
| D5 OD-3 Track B disposition & governed `gy.sink-ledger.v1` record (2026-12-16; links to `GY-D5-OD3-SINK-LEDGER-001.md` / `DR-010` and `gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`; closes `OD-3` / `RC-0.5` / `BL-05` via owner `D-04-D` approval + fresh-context independent-agent `CONCUR` attestation; D5 remains `0 of 9`) | [`ops/d5-run-preparation/track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md`](ops/d5-run-preparation/track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md) |
| D5 RC-0.7 / BL-06 Track B disposition & `GY-OPS-RB-05` `v1.1.0` locker-screening record (2026-12-16; links to `gy-rb05-fishin-wsol-2026-12-16-01.json`, `manifest_sha256: 7714049b4fec9fca9e3cc26621924c4dfa0096e104e9eea697480463667aa253`, and `independent-review-report.md` `CONCUR` by **Gemini Neon 4**; closes `RC-0.7` / `BL-06` as `QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY` at slot `482128980`; D5 remains `0 of 9`) | [`ops/d5-run-preparation/track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md`](ops/d5-run-preparation/track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md) |

## Glossary

[`glossary.md`](glossary.md) defines the canonical v4.0 vocabulary. It is the
authoritative reference for the terminology lint enforced by CI.

## Updating spec

1. Open a PR that changes both the markdown and the code in the same commit.
2. The terminology lint will fail any PR introducing forbidden words.
3. After review and merge, the next quarterly release re-renders the
   `published/` `.docx` snapshots from these markdown files. Until then,
   the markdown is the source — the docx is a frozen reference.

## What goes in `published/`

`published/` is a **snapshot directory**. Files there are versioned by name
(`v4_0.docx`, `v3_0.docx`, `WP-2026-001r3.docx`) and never edited in place.
A new minor revision lands as a new file (`v4_1.docx`, `WP-2026-001r4.docx`).
