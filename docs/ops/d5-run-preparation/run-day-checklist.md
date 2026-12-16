# D5 run-day checklist (blocker-closure plan Track A-2)

- **Version:** 1.0.3 (preparation checklist; nothing operational is executed by this document).
- **Amendment note (2026-12-16, revision 10):** per [`../../decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md`](../../decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md) (`DR-011`), with `RC-0.1`–`RC-0.7` closed on `main`, protocol owner `sethoshi18` explicitly authorized **one (1)** genuine read-only dispatch of `claims-snapshot.yml` (`grave-snapshotter-cli`) on `refs/heads/main` with the `DR-007` FISHIN/WSOL parameters (`finalized`) and the exact `297`-byte `DR-010` governed sink ledger (`14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`), plus immediate copy-out (`RC-3.2`–`RC-3.4`) and standalone Alchemy revalidation (`RC-4.1`–`RC-4.3`). Accordingly, **`RC-0.8` (`OD-5` / `B-6` / `BL-01`)** is **`OWNER-AUTHORIZED (SINGLE GENUINE PRODUCER RUN ONLY)`** (canonical on `main` upon PR merge). `RC-0.9` (`OD-6` publication), `OD-7` acceptance, `OD-2` `UNVERIFIED` infrastructure independence, `OD-1` `UNVERIFIED` Drive archive, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, and D5 **`0 of 9`** gate status remain unchanged.
- **Amendment note (2026-12-16, revision 11):** per [`../../decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md`](../../decisions/GY-D5-OD5-DISPATCH-AUTHORIZATION-001.md) (`DR-011` Amendment 1), following failed Producer Run #1 (`49766052737` @ `866c027`) and fix PR #171 (`2d72254`), owner `sethoshi18` explicitly authorized **one (1) replacement genuine read-only dispatch (Run #2)** of `claims-snapshot.yml` on `refs/heads/main` with identical `DR-007`/`DR-010` inputs and unchanged Section 3 boundaries (`OD-6`, `OD-7`, `OD-2` `UNVERIFIED`, `OD-1` Drive archive `UNVERIFIED`, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, D5 `0 of 9`).
- **Amendment note (2026-12-16, revision 9):** per [`track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md`](track-b/BL-06/BL-06-DISPOSITION-2026-12-16.md), [`track-b/BL-06/gy-rb05-fishin-wsol-2026-12-16-01.json`](track-b/BL-06/gy-rb05-fishin-wsol-2026-12-16-01.json) (`gy.locker-screening.v2`, `run_id: gy-rb05-fishin-wsol-2026-12-16-01`, `manifest_sha256: 7714049b4fec9fca9e3cc26621924c4dfa0096e104e9eea697480463667aa253`), and [`track-b/BL-06/independent-review-report.md`](track-b/BL-06/independent-review-report.md) (`attestation_record_digest_sha256: 5c6a8033ae834c1244f007f653a84eb2a40fe6885851f42244df12e04e6317ee`, `CONCUR` by **Gemini Agent / Gemini Neon 4**), operator `sethoshi18` executed `GY-OPS-RB-05` `v1.1.0` R2–R4 against the `DR-007` FISHIN/WSOL pool via `mainnet.helius-rpc.com` (`finalized` slots `482128977`–`482128980`), confirming UNCX marker absent, `0` UNCX `TokenLock` accounts, `0` Token-2022 cross-program accounts, and `7/7` Classic SPL holders as System Program EOAs (`0` PDAs, `0` unknown custodians). Determination: **`QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY`** (*"No lock was found within the queried program inventory and generic custody enumeration at slot 482128980. Best-effort screening against a ratified inventory — not universal detection."*). Accordingly, **`RC-0.7` (`BL-06` / `C-1` / `D-2`)** is **`SATISFIED`** (canonical on `main` upon PR merge). `RC-0.8` (`OD-5`), `RC-0.9` (`OD-6`), `OD-7`, `OD-2` `UNVERIFIED` infrastructure independence, `OD-1` `UNVERIFIED` Drive archive, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, and D5 **`0 of 9`** gate status remain unchanged.
- **Amendment note (2026-12-16, revision 8):** per [`../../decisions/GY-D5-OD3-SINK-LEDGER-001.md`](../../decisions/GY-D5-OD3-SINK-LEDGER-001.md) (`DR-010`) and [`track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md`](track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md), protocol owner `sethoshi18` approved the explicit-empty governed `gy.sink-ledger.v1` ledger [`track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`](track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json) (`297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`, `entries: []`) under `D-04-D` after reconciling all `7` FISHIN/WSOL LP holder ATAs (`5812953404769` raw LP tokens, finalized slot `482034599`) to System Program EOAs (finalized slot `482097268`) with zero GraveYield affiliation, accompanied by a fresh-context independent-agent `CONCUR` attestation (**Gemini Agent**). Accordingly, **`RC-0.5` (`OD-3` / `B-4` / `BL-05`)** is **`OWNER-CLOSED`** (canonical on `main` upon PR merge). `RC-0.7` (`BL-06` `GY-OPS-RB-05` locker screening), `RC-0.8` (`OD-5`), `RC-0.9` (`OD-6`), `OD-7`, `OD-2` `UNVERIFIED` infrastructure independence, `OD-1` `UNVERIFIED` Drive archive, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, and D5 **`0 of 9`** gate status remain unchanged.
- **Amendment note (2026-12-16, revision 7):** per [`rc03-owner-verification-evidence-2026-12-16.md`](rc03-owner-verification-evidence-2026-12-16.md) (complementing the retained 2026-12-11 read-only preflight runs [`48757155068`](https://github.com/GraveYield/graveyield-protocol/actions/runs/48757155068) and [`48757581300`](https://github.com/GraveYield/grave-indexer/actions/runs/48757581300) recorded in [`rc03-secret-preflight-execution-evidence-2026-12-11.md`](rc03-secret-preflight-execution-evidence-2026-12-11.md)), the protocol owner verified the three remaining `RC-0.3` items on 2026-12-16 with zero secret disclosure: (1) cross-repository byte-for-byte parity of `SNAPSHOTTER_RPC_URL` (Helius) across `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer` (owner-confirmed), (2) Solana Mainnet-Beta genesis identity (`5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d`, per `DR-007`) and distinct normalized hostnames (`mainnet.helius-rpc.com` vs. `solana-mainnet.g.alchemy.com`, HTTP `200`, `all_passed: true`) via owner-executed read-only Termux `getGenesisHash` at `2026-12-16T04:44:51.373Z`, and (3) `GY_CLAIMS_PRODUCER_TOKEN` (`graveyield`, expires `2027-01-22`, repository access solely `GraveYield/graveyield-protocol`, `Organizations: 0`) trimmed from `Repositories: 33` down to strictly `Actions: Read-only` (`actions:read`) plus mandatory `Metadata: Read-only` (`Repositories: 2`). Accordingly, **`RC-0.3` (`B-3` / `BL-03` remainder)** is **`SATISFIED`** (canonical on `main` upon PR merge). `OD-2` provider infrastructure independence remains **`UNVERIFIED`** (`OWNER-ACCEPTED RESIDUAL RISK`, `DR-008`), `OD-1` Drive archive + backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`** (`DR-009`), `RC-0.5` (`OD-3`), `RC-0.7` (`BL-06`), `RC-0.8` (`OD-5`), `RC-0.9` (`OD-6`), `OD-7`, `GY_CLAIMS_ACTIONABILITY_GATE=OFF`, and D5 **`0 of 9`** gate status remain unchanged.
- **Amendment note (2026-12-16, revision 6):** per [`../../decisions/GY-D5-OD1-CLOSURE-001.md`](../../decisions/GY-D5-OD1-CLOSURE-001.md) (`DR-009`), the protocol owner evaluated the committed Track B `OD-1` qualification dossier (`GY-D5-TRACK-B-OD1-2026-12-10`) and formally closed **`OD-1` (`B-1` / `BL-04` / `RC-0.1`)** for **Gemini Agent** on 2026-12-16, binding the four Gate 9 operating controls (external `agent_model_version` recording, fresh memory-isolated invocation, pre-Gate-9 verification of `GraveYield / D5 / Evidence Archive` + separate encrypted backup + post-review digest immutability check, and normative `GY-D5-AGENT-REVIEW-001` rev 2 §5 attestation). `GraveYield / D5 / Evidence Archive` and its separate encrypted backup remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**; Gate 9 remains **`NOT DEMONSTRATED`**; `RC-0.3` remainder, `RC-0.5` (`OD-3`), `RC-0.7` (`BL-06`), `RC-0.8` (`OD-5`), `RC-0.9` (`OD-6`), `OD-7`, and D5 **`0 of 9`** gate status remain unchanged.
- **Amendment note (2026-12-11, revision 5):** per [`../../decisions/GY-D5-OD2-RESOLUTION-001.md`](../../decisions/GY-D5-OD2-RESOLUTION-001.md) (`DR-008`), the protocol owner explicitly resolved **`OD-2`** on 2026-12-11 by accepting the residual risk that **Helius** (`SNAPSHOTTER_RPC_URL`) and **Alchemy** (`GY_REVALIDATION_RPC_URL`) may share underlying infrastructure or upstream dependencies, with no provider replacement, plan upgrade, endpoint change, or credential rotation authorized. Written provider-infrastructure attestations and an independent infrastructure-independence assessment are **waived as prerequisites for `OD-2` acceptance** under the current D5 profile. **`OD-2`** (`RC-0.2`) is **`OWNER-RESOLVED`** (residual risk accepted), **`BL-02`** is **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**, and provider infrastructure independence remains **`UNVERIFIED`**. `RC-0.3` remains **`NOT SATISFIED`** for its remaining unresolved items (cross-repository `SNAPSHOTTER_RPC_URL` equality, Mainnet-Beta genesis identity, and `GY_CLAIMS_PRODUCER_TOKEN` exact `actions:read` scope); `OD-1`, `OD-3`, `OD-4`, `OD-5`–`OD-8`, and D5 **`0 of 9`** gate status remain unchanged.
- **Amendment note (2026-12-11, revision 4):** live OD-8 branch-protection
  verification of `GraveYield/graveyield-protocol` `main` (recorded in
  [`od8-effective-branch-protection-verification-2026-12-11.md`](od8-effective-branch-protection-verification-2026-12-11.md)):
  the Branches API reports `protected: true`, while the legacy
  `protection.enabled` field is `false` — the active repository ruleset
  (`16172420`, name `main`, target `branch`, enforcement `active`, include
  `~DEFAULT_BRANCH`, no exclusions, no bypass actors) is the effective
  protection mechanism (classic branch protection is not enabled). On
  2026-12-11, the protocol owner explicitly reviewed and accepted this
  effective ruleset, including its `0` required approving reviews setting,
  with no ruleset modifications requested or authorized. Accordingly,
  `RC-0.4` is marked **SATISFIED** (configuration verification only; canonical
  closure on `main` upon PR merge). **`RC-0.3` is NOT satisfied**: secret
  provisioning and fail-closed presence checks remain separate and
  outstanding, `BL-02` and `BL-03` remain open *(historical status as of
  revision 4: `BL-02` was subsequently superseded by revision 5 / `DR-008`;
  `BL-03` remains open)*, D5 remains `0 of 9` gates
  passed, and `OD-5`/`OD-6`/`OD-7` remain blocked.
- **Amendment note (2026-12-05, revision 3):** live secret-binding reconciliation
  of RC-0.3 against the merged workflows (verified at `graveyield-protocol`
  `main` `9ba1a53` / `grave-indexer` `main` `a2cbca8`): (a)
  `GY_CLAIMS_PRODUCER_TOKEN` is consumed by `grave-indexer`
  `publish-claims-artifact.yml` (`secrets.GY_CLAIMS_PRODUCER_TOKEN`) and must
  be provisioned on **grave-indexer** — a fine-grained token with ONLY
  `actions:read` on `GraveYield/graveyield-protocol` — not on
  `graveyield-protocol` itself; (b) `SNAPSHOTTER_RPC_URL` is additionally
  required on **grave-indexer** (same secret name, same producer endpoint
  value) so the publication CLI's endpoint-independence guard
  (`assertRevalidationEndpointIndependence`) is live in production — absent
  there, publication fails closed at the CLI's required-environment gate
  (PR #13 wiring); (c) NO workflow references a repository secret literally
  named `GY_CLAIMS_GITHUB_TOKEN`: the publication CLI reads env
  `GY_CLAIMS_GITHUB_TOKEN` with fallback to the automatic `GITHUB_TOKEN`,
  and `publish-claims-artifact.yml` declares `permissions: contents: write`,
  so the indexer publication write path is satisfied by the automatic token
  — provisioning a secret of that name would be inert; if the owner intends
  a dedicated token instead (cf. R-7 `GY_RELEASE_PAT`), the workflow contract
  must be reconciled first. RC-0.3's intent (fail-closed token provisioning,
  least privilege, values never read) is unchanged; the repository names
  above govern where each secret is created. Historical rows are not
  rewritten; this note governs interpretation from its date.
- **Amendment note (2026-12-04, revision 2):** per the owner's reviewer-independence amendment (`docs/decisions/GY-D5-AGENT-REVIEW-001.md`, §5; revision 2), screening artifacts use schema `gy.locker-screening.v2` with a structured `reviewer_attestation` that REQUIRES an independent-agent reviewer (a human reviewer identity or countersignature is not a permitted v2 attestation and satisfies only the historical runbook v1.0.0 / `gy.locker-screening.v1` contract); the "independent reviewer" role referenced throughout this checklist (RC-0.1, RC-0.5, RC-0.7, RC-6.2 and the **[REVIEWER]** items) may be filled only by an independent agent reviewer satisfying that record's requirements (separate agent identity, separate invocation with fresh context, read-only evidence, independent verification, reproducible attestation). Agent review is never represented as a human signature, and owner approvals (RC-0.5, RC-0.8, acceptance) are unchanged. Historical rows below are not rewritten; the amendment notes govern interpretation from the amendment date.
- **Purpose:** make a future owner-authorized genuine producer run executable
  and auditable in one pass: every fail-closed gate of
  `claims-snapshot.yml` is checked BEFORE dispatch so a mis-input cannot
  waste the authorized attempt (one-attempt discipline, owner decision
  D-06/P6), and every artifact is captured before GitHub retention expires.
- **Status boundary:** items marked **[AUTH]** require a recorded owner
  authorization and must not be performed on the strength of this checklist
  alone. Items marked **[PREP]** are preparation steps with no operational
  effect and can be completed now. Items marked **[REVIEWER]** belong to the
  independent reviewer once appointed (OD-1/B-1). Dispatching, revalidating,
  and publishing remain owner-authorized operator actions (Track C-3/C-4/C-5
  of the blocker-closure plan) — this checklist plans them; it does not
  perform them.

---

## Phase 0 — Standing preconditions (owner-gated; see individual status below)

Every item below is a hard precondition from the blocker-closure plan
scheduling checkpoint (§6). Verify each against its decision record, never
against verbal confirmation.

| ID | Precondition | Role | Decision / blocker | Verified by |
|---|---|---|---|---|
| RC-0.1 | **OWNER-CLOSED** (2026-12-16, `DR-009`). Independent agent reviewer (**Gemini Agent**) appointed (`DR-006`) and qualification dossier (`GY-D5-TRACK-B-OD1-2026-12-10`) evaluated and closed by owner (`GY-D5-OD1-CLOSURE-001.md`); bundle retention policy fixed (`GraveYield / D5 / Evidence Archive` + separate encrypted backup, certification lifetime + ≥ 2 years; operational provisioning & Viewer-only sharing remain **`UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM`**). Four Gate 9 operating controls binding; Gate 9 remains `NOT DEMONSTRATED` | Owner | OD-1 / B-1 (BL-04) | [`GY-D5-OD1-CLOSURE-001.md`](../../decisions/GY-D5-OD1-CLOSURE-001.md) (`DR-009`); [`OD-1-DISPOSITION-2026-12-16.md`](track-b/OD-1/OD-1-DISPOSITION-2026-12-16.md) |
| RC-0.2 | **OWNER-RESOLVED** (residual infrastructure-dependency risk accepted 2026-12-11; `BL-02`: **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**). Helius (`SNAPSHOTTER_RPC_URL`) / Alchemy (`GY_REVALIDATION_RPC_URL`) allocation reaffirmed unchanged; provider infrastructure independence remains **`UNVERIFIED`**; written provider attestations and independent infrastructure assessment are **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`** under the current D5 profile (hostname-level independence enforcement and mandatory Alchemy revalidation remain required) | Owner | OD-2 / B-2 (BL-02) | [`GY-D5-OD2-RESOLUTION-001.md`](../../decisions/GY-D5-OD2-RESOLUTION-001.md) (`DR-008`); [`OD-2-DISPOSITION-2026-12-11.md`](track-b/OD-2/OD-2-DISPOSITION-2026-12-11.md) |
| RC-0.3 | **SATISFIED** (2026-12-16; canonical on `main` upon PR merge). Automated read-only preflight **PASSED** 2026-12-11 (protocol run [`48757155068`](https://github.com/GraveYield/graveyield-protocol/actions/runs/48757155068) and indexer run [`48757581300`](https://github.com/GraveYield/grave-indexer/actions/runs/48757581300), zero secret disclosure / zero RPC), and all three remaining owner-verification items verified 2026-12-16: (1) identical Helius `SNAPSHOTTER_RPC_URL` saved on both `graveyield-protocol` and `grave-indexer` (owner-confirmed); (2) Mainnet-Beta genesis hash `5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d` and distinct hostnames (`mainnet.helius-rpc.com` vs. `solana-mainnet.g.alchemy.com`, HTTP `200`, `all_passed: true`) verified via owner-executed read-only Termux `getGenesisHash` at `2026-12-16T04:44:51.373Z`; and (3) `GY_CLAIMS_PRODUCER_TOKEN` (`graveyield`, expires `2027-01-22`, `GraveYield/graveyield-protocol` only) remediated from `Repositories: 33` down to strictly `Actions: Read-only` + mandatory `Metadata: Read-only` (`Repositories: 2`, `Organizations: 0`). `GY_CLAIMS_GITHUB_TOKEN` is **not** a required secret (automatic `GITHUB_TOKEN` with `contents: write` satisfies publication). `OD-2` / `BL-02` infrastructure independence remains **`UNVERIFIED`** (`DR-008`). Secret values must never be read, printed, echoed, logged, or included in evidence | Owner / ops | B-3 (BL-03) | [`rc03-secret-preflight-execution-evidence-2026-12-11.md`](rc03-secret-preflight-execution-evidence-2026-12-11.md); [`rc03-owner-verification-evidence-2026-12-16.md`](rc03-owner-verification-evidence-2026-12-16.md) |
| RC-0.4 | `graveyield-protocol` `main` branch-protected (branches API `protected: true`). **SATISFIED** (active repository ruleset `16172420` verified live 2026-12-11 with `protected: true` and legacy `protection.enabled: false`; effective ruleset including `0` required approving reviews explicitly accepted by owner on 2026-12-11; configuration verification only; `RC-0.3` / `BL-03` remainder subsequently satisfied on 2026-12-16 per `rc03-owner-verification-evidence-2026-12-16.md`) | Owner | OD-8 (BL-03) | [`od8-effective-branch-protection-verification-2026-12-11.md`](od8-effective-branch-protection-verification-2026-12-11.md) |
| RC-0.5 | **OWNER-CLOSED** (2026-12-16, `DR-010`; canonical on `main` upon PR merge). Explicit-empty governed `gy.sink-ledger.v1` (`gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`, `297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`, `entries: []`) approved by owner `sethoshi18` under `D-04-D` (`5812953404769 + 0 == 5812953404769`, all `7/7` LP holder ATAs reconciled to System Program EOAs with zero GraveYield affiliation) and independently reviewed (`CONCUR`, **Gemini Agent**, fresh memory-isolated invocation) | Owner + reviewer | OD-3 / B-4, D-1 (BL-05) | [`GY-D5-OD3-SINK-LEDGER-001.md`](../../decisions/GY-D5-OD3-SINK-LEDGER-001.md) (`DR-010`); [`gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`](track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json) |
| RC-0.6 | Production parameters fixed by owner record: pool, AMM program, LP mint, token program; commitment chosen (`confirmed` \| `finalized`). **OWNER APPROVED** (governed inputs fixed in [`../../decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](../../decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md) / `DR-007`, citing `DR-006` §5.5 for `finalized` commitment; owner approval of parameter values is NOT independent verification of live pool state, and dispatch remains BLOCKED behind `OD-5` and all other Phase 0 preconditions) | Owner | OD-4 / B-5 (BL-07) | [`GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](../../decisions/GY-D5-OD4-PRODUCTION-PARAMETERS-001.md) |
| RC-0.7 | GY-OPS-RB-05 locker screening executed and independently reviewed (reviewer attestation per schema `gy.locker-screening.v2`: the required independent-agent attestation per `GY-D5-AGENT-REVIEW-001` §5 — a human countersignature satisfies only the historical v1.0.0 contract and is rejected by the v2 schema); determination recorded with limits stated (best-effort within the ratified inventory; UNCX is the only query-authoritative locker; not universal detection) | Operator + reviewer | C-1 / D-2 (BL-06) | `gy.locker-screening.v2` artifact with `manifest_sha256` + complete `reviewer_attestation` |
| RC-0.8 | Explicit owner authorization for THIS genuine producer run (dispatch authorization record naming the authorized run and its governed inputs) | Owner | OD-5 / B-6 (BL-01) | Owner decision record |
| RC-0.9 | Publication authorization deliberately NOT required yet — separate decision (OD-6 / B-7), needed only after gates 1-5 have evidence | Owner | OD-6 / B-7 (BL-08) | Owner decision record (later) |

**If any RC-0.x is missing, do not proceed.** A dispatch today fails closed
at the input gate (secrets absent — verified live 2026-12-03) and, worse,
would waste the one authorized attempt.

## Phase 1 — Preparation (no authorization required; completable now)

| ID | Step | Evidence produced |
|---|---|---|
| RC-1.1 | Initialize the evidence-bundle skeleton from [`evidence-bundle-template.md`](evidence-bundle-template.md) (`d5-acceptance-evidence-<run-date>/` with `MANIFEST.json` from [`MANIFEST.template.json`](MANIFEST.template.json), all placeholders intact) | Empty bundle directory tree |
| RC-1.2 | Prepare the copy-out tooling (Phase 3): a script or documented procedure that downloads the three Actions artifacts of a given run id, computes `sha256sum` + `wc -c` for each, and exports the secret-redacted workflow log | Copy-out script / procedure, dry-run-verified against a harmless public repo or documented step-by-step |
| RC-1.3 | Verify identity lock-step read-only: producer workflow top-level `name:` is exactly `grave-snapshotter-cli`; upload artifact names `claims-artifact.json` / `claims-artifact-provenance` / `sink-ledger.json`; indexer pins `GY_CLAIMS_PRODUCER_WORKFLOW: grave-snapshotter-cli`, `GY_CLAIMS_ARTIFACT_NAME: claims-artifact.json` (`publish-claims-artifact.yml`) | Lock-step check note in the run package |
| RC-1.4 | Record the dispatch-time baseline: re-fetch the five-repo HEAD table (README §Baseline) and the blob SHAs of the roadmap and the governing assessments at the dispatch commit | `governing` block of MANIFEST filled with real SHAs (the only pre-dispatch fields that may be filled) |
| RC-1.5 | Assemble the run package: owner-recorded parameters (RC-0.6), the exact governed sink-ledger bytes + their SHA-256 (RC-0.5), the checklist itself, and the dispatch-authorization reference (RC-0.8) | Run package ready for the operator |

## Phase 2 — Dispatch-input validation (operator, immediately before the authorized dispatch)

Every value below crosses into `claims-snapshot.yml` only via
`workflow_dispatch` inputs; every gate is fail-closed BEFORE checkout, build,
or any network call (branch gate at `claims-snapshot.yml:97`, input gate at
`:116`, both verified at HEAD `3f6400d`).

| ID | Input | Check | Fail-closed behavior if wrong |
|---|---|---|---|
| RC-2.1 | `pool`, `amm`, `lp_mint` | Base58; MUST byte-equal the owner record (RC-0.6) — copy-paste from the record, never retyped from memory | Workflow aborts at the input gate |
| RC-2.2 | `commitment` | Exactly `confirmed` or `finalized` (choice input; never defaulted; `processed` is rejected by the producer itself, `snapshotter/src/rpc.rs:80-107`) | Workflow aborts at the input gate |
| RC-2.3 | `sink_ledger` | The FULL governed ledger text (never a path, never truncated); whitespace-only is refused; schema/malformed/duplicate/ambiguous/pool-mismatched ledgers abort inside the CLI | Workflow aborts at the input gate; CLI aborts on malformed input |
| RC-2.4 | `SNAPSHOTTER_RPC_URL` secret | Presence ONLY (never print, never echo; the CLI's logging path is structurally unable to log the URL, D1-01) | Run aborts at step 1 before checkout/build/network |
| RC-2.5 | Dispatch ref | The run must be dispatched on `refs/heads/main` (branch gate; any other ref is an explicit failure so it can never masquerade as a trusted run) | Run fails explicitly |
| RC-2.6 | Pre-dispatch digests | Compute and record SHA-256 of the exact sink-ledger bytes being submitted (the workflow re-derives it into `sink_ledger_input_sha256`) | Mismatch found at capture time = stop, re-approve ledger |

Checklist sign-off: the operator records that RC-2.1..RC-2.6 passed BEFORE
pressing dispatch (one-attempt discipline; a mis-input wastes the authorized
attempt).

## Phase 3 — Run execution and immediate capture (operator, under RC-0.8 authorization)

| ID | Step | Evidence captured |
|---|---|---|
| RC-3.1 | Dispatch `claims-snapshot.yml` on `main` with the validated inputs; record run URL, numeric run id, run attempt, head SHA | `workflow-metadata.json` fields |
| RC-3.2 | IMMEDIATELY on success, copy out the three run artifacts — `claims-artifact.json`, `claims-artifact-provenance` (contains `claims-artifact.sha256`, `claims-artifact.bytes`, `claims-artifact-provenance.json`), `sink-ledger.json` — into `01-producer-run/`. Actions retention is 30 days (`claims-snapshot.yml:253,263,280`); the log window is also limited — copy-out is not optional (R-2) | Exact bytes + sidecars in the bundle |
| RC-3.3 | Export the full workflow log; redact any secret-adjacent material; store as `ci-log.txt` (the workflow never logs the RPC URL; redaction is still mandatory before the bundle leaves owner control) | `01-producer-run/ci-log.txt` |
| RC-3.4 | Verify the binding chain locally: `sha256sum claims-artifact.json` == provenance `artifact_sha256`; `wc -c` == `artifact_byte_length`; `sha256sum sink-ledger.json` == provenance `sink_ledger_input_sha256`; run id/attempt == provenance | Binding-verification note |
| RC-3.5 | Re-bank the secret-gate negative demonstration if not already in the bundle (R-6: the historical demonstration run record is not in current Actions history) — one controlled dispatch WITHOUT the RPC secret aborting at the secret gate, logged as evidence (a negative-path dispatch; performed only within the authorized run window) | `04-fail-closed-demonstrations/operational-cases.md` entry: rpc-failure/missing-secret |

## Phase 4 — Independent revalidation (operator, after RC-3)

| ID | Step | Evidence captured |
|---|---|---|
| RC-4.1 | Run `claimsRevalidationCli` (`claims:revalidate`, `GY_REVALIDATION_RPC_URL`, fail-closed absent; URL never logged) against the EXACT `claims-artifact.json` bytes copied in RC-3.2 — standalone, or via the publication sequence's required `revalidate-independent` gate | `02-revalidation/claims-artifact-revalidation.json` (the CLI writes it; never hand-transcribe) |
| RC-4.2 | Verify in the record: `anchor_slot >= artifact_snapshot_slot` (gate 4; `anchor-behind-snapshot` otherwise); supply reads ×2 with served slots; enumeration totals; `merkle.root` equality; `sink_ledger.verified` + digest; `endpoint_kind` recorded, URL absent | Verification note + the record itself |
| RC-4.3 | Store the secret-redacted CLI log as `revalidation-cli-log.txt` | `02-revalidation/revalidation-cli-log.txt` |
| RC-4.4 | Complete `03-reconciliation/`: holder/balance/supply/Merkle cross-check report with enumeration-completeness evidence (account counts, GPA context slots, pagination limitations per `GY-OPS-RB-05.md:67`) and the custody/locker report; attach the reviewer-attested screening artifact | `03-reconciliation/` files |

## Phase 5 — Publication and readback (operator, only under separate OD-6/B-7 authorization)

| ID | Step | Evidence captured |
|---|---|---|
| RC-5.1 | Dispatch `publish-claims-artifact.yml` (serialized; `--handoff-only` pre-flight then full publish). The revalidation gate runs BEFORE any publication side effect | Publication workflow log (secret-redacted) |
| RC-5.2 | Record release id, versioned tag `claims-artifact-prod-<stamp>-<commit12>`, per-asset digests/byte lengths/CRC32, and the `claims-artifact-manifest.json` (carries `trustedProducer`) | `05-publication-readback/release-evidence.json` + manifest asset copy |
| RC-5.3 | Record the `claims-artifact-prod` pointer object and verify digest equality across producer → handoff → release → pointer | `05-publication-readback/stable-pointer.json` |
| RC-5.4 | Clean-client readback: resolve the stable pointer, fetch from the pointer's versioned release, verify digest + byte length + `verifyDistributionIntegrity`; record console posture (`GY_CLAIMS_ACTIONABILITY_GATE` OFF; `GY_D6_D5_ACCEPTANCE_REF` unset until OD-7) | `05-publication-readback/readback-report.md` |

## Phase 6 — Bundle completeness, review, acceptance

| ID | Step | Role |
|---|---|---|
| RC-6.1 | Assemble the bundle; fill MANIFEST from real captured values; compute per-file digests; compute the final MANIFEST self-digest for the sign-off record | Operator |
| RC-6.2 | Verify every claim in the bundle is checkable from bundle contents alone; record per-gate verdicts and the explicit "what was NOT witnessed" statement; sign | Independent reviewer (D-3) |
| RC-6.3 | Only after RC-6.2: owner records the D5 acceptance decision; its reference value becomes `GY_D6_D5_ACCEPTANCE_REF`; the actionability gate itself stays OFF and its activation remains blocked behind D6-OD-13 | Owner (OD-7 / B-8) |

---

## Retention requirements and gap analysis

| Item | Required | Current workflow reality | Gap / action |
|---|---|---|---|
| Producer run artifacts | Certification lifetime + ≥2 years (`docs/ops/GY-OPS-RB-05.md:153`; parent audit §5) | `retention-days: 30` on all three uploads (`claims-snapshot.yml:253,263,280`) | **Gap.** Copy-out within RC-3.2 is mandatory and must be rehearsed (RC-1.2) before dispatch day. |
| Workflow logs | Same retention rule | GitHub retains logs for a limited window (90 days by default unless the owner configures otherwise) | **Gap.** Export + redact in RC-3.3 immediately. |
| Publication release assets | Same retention rule | Versioned release assets persist while the release exists; no deletion policy is committed | Partial coverage. The bundle must remain independently complete regardless of GitHub-side state (the audit's bundle rule). |
| Locker-screening artifact | Same retention rule + `retention_date` recorded in the artifact (RB-05 R7) | Produced outside Actions (manual runbook execution) | Recorded at creation; bundle copy required. |
| Bundle retention location/duration | Owner decision (OD-1/B-1) | Not yet decided | **Outstanding owner decision**; echoed in MANIFEST `constraints.retention_*`. |

## Negative guarantees (apply to every phase above)

- No dispatch, revalidation, publication, readback, deployment, or on-chain
  action is performed or authorized by this checklist.
- No secret value is read, printed, stored, or transmitted; secret presence
  is verified only through the workflows' own fail-closed gates.
- No gate is marked PASS by executing or planning this checklist; the D5
  verdict remains NOT READY until the genuine run and independent review
  complete.
- `GY_CLAIMS_ACTIONABILITY_GATE`: the expected posture is OFF (a documented
  configuration, not an observed fact); the deployed runtime value remains
  UNVERIFIED pending owner-side read-back, which remains an owner-side action
  on the D6 track.
