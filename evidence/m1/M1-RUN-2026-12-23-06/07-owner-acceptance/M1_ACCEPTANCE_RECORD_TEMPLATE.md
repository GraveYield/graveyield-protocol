# M1 Final Acceptance Record (Template — PENDING OWNER SIGNATURE)

> **STATUS:** `PENDING OWNER DECISION` — Do NOT treat as signed or approved. Per `GY-M1-SPEC-001` §8 and `GY-D5-AGENT-REVIEW-001` §5.2, owner acceptance is an exclusively owner-only act and is NEVER granted by any agent or automated verifier.

## 1. Run Identification & Provenance

| Field | Value |
|---|---|
| **Run ID** | `M1-RUN-2026-12-23-06` |
| **Governing Spec** | `GY-M1-SPEC-001` v1.0.1 (`docs/M1_EXECUTION_SPEC.md`) |
| **Environment** | `local-mainnet-fork` (`liveMainnetMutation: false`, zero real user funds) |
| **Local Fork Genesis Hash** | `c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf` |
| **Fork Anchor Slot** | `484760513` |
| **Target Pool** | Raydium V4 `dreyke` (`EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS`) |
| **Active Program IDs (NS-3)** | GraveScanner `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`; GraveVault `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya` |
| **Source Commit SHA (Run Baseline)** | `f06c0ac` *(built locally with `agave 4.5.1` — see §3.1 ELF/toolchain divergence from CI-pinned `scripts/devnet/provenance.manifest.json`)* |
| **Official Verifier Verdict** | `PASS` (`15/15` stages, `25` hashed files, `169` continuity entries, `0` leaked secrets across all `31` files) |
| **Stage 6 Independent Agent Review** | `PASS` (`conv:395498c15912f489f2ce604ccf7420cb`, `stages/stage_06_independent_review_report.md`) |
| **Final PR #191 Independent Agent Review** | `PASS_WITH_OWNER_WAIVERS_REQUIRED` (`CONDITIONAL_PASS`) — `conv:93d94eafe8adaf9b52878855f45742b1` (`06-review/independent-review-report.md` & `06-review/sign-off.md`; Code & Bundle Integrity `PASS`, 5 material deviations `DEV-01`..`DEV-05` below require explicit owner disposition) |

### 1.1 Detached Integrity Digests (SHA-256)

| Artifact | Bundle Relative Path | Lowercase SHA-256 |
|---|---|---|
| Frozen Stage 1–15 Bundle Manifest | `bundle_manifest.json` | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` |
| Pre-Stage-15 Canonical Digest (`localeCompare`) | *(verified by `m1_evidence_verifier.mjs`)* | `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` |
| Stage 6 Locker Screening Artifact (`v2`) | `stages/locker_screening_v2.json` | `8440dc110ca5b32a112d83887d9d8bafb5cc80c3c022f2e17b17930406eb2e51` |
| Stage 6 Independent Review Report | `stages/stage_06_independent_review_report.md` | `5b09341932419f15194c36d30d6a25f7a267734dca42b6c4634630eae123c802` |
| Stage 8 Immutable Rust Snapshot Artifact | `stage_08_snapshot.json` | `cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` |
| Final PR #191 Independent Review Report | `06-review/independent-review-report.md` | `ead43fa78ebc91c6759f20066eb70cb489ae11184fb28f42df0f19cb8d725d14` |

## 2. Explicit Scope Boundaries (`GY-M1-SPEC-001` §8)

Signing this record accepts M1 local Mainnet-fork lifecycle completion **only**. Per `GY-M1-SPEC-001` §8, M1 completion does **NOT** mean:

- Mainnet readiness;
- production key readiness;
- universal locker detection;
- cryptographic proof of holder-level snapshot invariance;
- completion of independent security audit;
- activation of all AMM adapters;
- permission to use real user funds or conduct Mainnet production operations.

## 3. Deviations, Findings & Owner-Decision Items

Before deciding, the owner explicitly reviews `06-review/independent-review-report.md` and records disposition on each item below:

### 3.1 Critical / High Material Deviations Requiring Explicit Owner Waiver or Supplemental Run
- [ ] **Stage 14 Anchor `init` Pre-Emption (`C-2`):** Only **6 of 11** Stage 14 scenarios exercised their distinct intended rejection paths (`S14-02` Anchor `3012`, `S14-03` Scanner `6029`, `S14-08` RB-05 orchestrator gate, `S14-09` Vault `7010`, `S14-10` `claim_record` `init` `0`, `S14-11` `pool_registry` `init` `0`). The other **5 of 11** scenarios (`S14-01`, `S14-04`, `S14-05`, `S14-06`, `S14-07`) ran against already-salvaged `dreyke` and were pre-empted on-chain by Anchor's `#[account(init)]` check on `pool_registry` (`0` / `AccountAlreadyInUse`), while `stages/stage_14.json` recorded their expected family names in `actualError`. *(Code hardened in `scripts/m1_fork/m1_negative_matrix.mjs` to preserve optional `observedCustomCode` & `observedErrorMessage` going forward.)* Owner explicitly decides whether to waive (relying on Rust unit/fork coverage for `7003`/`7013`/`7018`/`7019`) or require a supplemental un-salvaged-pool negative-matrix run.
- [ ] **Deployed ELF & Toolchain Provenance Divergence (`C-3`):** Run 06 deployed local `agave 4.5.1` builds (`grave_scanner.so` `04cc634e...`, `grave_vault.so` `4a47c72c...`) rather than the CI-pinned `scripts/devnet/provenance.manifest.json` NS-3 ELFs (`e24ddc5e...`, `8c71fe9d...`, built with `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0`). These ELFs are NOT the CI-pinned NS-3 deployment artifacts. Owner explicitly decides whether to accept local `agave 4.5.1` ELFs for M1 local-fork evidence or require a re-run using CI-pinned `3.0.10`/`v0` ELFs.
- [ ] **Stage 6 -> Stage 7/8 Evidence Window Gap (`H-1`):** Stage 6 locker screening ran at `slot 484881460` (`2026-12-23T07:47:01Z`, Epoch `1122`), `35h 44m` (`689,740` slots / 2 epochs) before Stage 7 certification (`slot 485571200`, `2026-12-24T19:31:46Z`, Epoch `1124`) and Stage 8 salvage (`slot 485571712`) without re-verification inside the 1-hour cert TTL (`GY-OPS-RB-05` R9). Mitigated on the isolated local fork (zero external actors could create a lock between slots), but remains a procedural deviation from R9.
- [ ] **Stage 6 Sealed Attestation Errata (`H-2`):** Sealed `stages/locker_screening_v2.json` (`reviewer_attestation`) contains 4 transcription discrepancies relative to `stages/stage_06_independent_review_report.md`, notably citing slot `484761539` in `review_scope` instead of actual RPC query slot `484881460` (plus `reviewed_at` `07:53:45Z` vs `07:51:02Z`, `agent_identity`, and `review_procedure.name`). Sealed JSON left unmutated to preserve SHA-256 integrity.
- [ ] **Jupiter v6 Swap Leg Disabled & No Rehearsal Artifact Retained (`H-5`):** `stage_01.json` sets `jupiterDustThresholdLamports = u64::MAX` (`18446744073709551615`), intentionally skipping the Jupiter v6 CPI swap leg in Stage 8 so all `58,152,133,858,279` raw memecoin units exercised Stage 13 `sweep_dust` (D6). No live `jupiter_rehearsal.mjs` output artifact is retained in this bundle (`GY-M1-SPEC-001` §1.1 / §7 item 7).

### 3.2 Operational & Recording Observations
- [ ] **`protocol_treasury` Rent-Exempt Seed (`NB-3`):** Governance transferred `890,880` lamports (`3baFYjCn...`) to `protocol_treasury` before `salvage_pool` because the `20%` protocol leg (`14,885` lamports) was below Solana's 0-byte rent-exempt minimum. Production bootstrap runbooks should pre-seed `protocol_treasury`.
- [ ] **Orchestrator & Verifier Hardening Included in PR #191 (`C-1`, `M-6`, `M-7`, `L-3`):** Stage 9 aligned to exact normative D7 `split_proceeds` 40/40/20 floor math (closing the 1-lamport skim and skewed-ratio gaps); Stage 1 share-BPS validation added; `m1_evidence_verifier.mjs` hardened with directory-wide secret scanning and cross-file artifact hash checks; `.prettierignore` narrowed to `evidence/**/*.json` and `evidence/**/*.jsonl`.
- [ ] **Evidence Recording Notes (`M-2`, `M-3`, `M-4`, `NB-5`, `NB-6`):** `stage_04.evaluatedUnixTs` (`1797980000`) predated validator boot by `2h 37m` (genuine C1 inactivity `> 79.59M s` unaffected); `m1_run_state.json` is a Stage-15 consolidated replay snapshot; raw 168B C2 / 112B C1 oracle message bytes, OWN-14 custodian ceremony details, and a separate D-04-C register are not retained in the bundle; Stage 8 revalidation ran against the single local-fork RPC; `m1_evidence_verifier.mjs` retains v1 `localeCompare` sort.

## 4. Open Items Not Silently Resolved (`GY-M1-SPEC-001` §9)

Per `GY-M1-SPEC-001` §9, none of the following are silently resolved by this M1 run:

1. `D-16` and `G-18b` remain unavailable identifiers with no operative M1 effect until original definitions are recovered.
2. `G-18` / `ORACLE-003` remains a separate oracle-service operational gate.
3. `OWN-13` console O7 and PR #13/#14 dispositions remain open.
4. `OWN-14` operational oracle custodian, rotation, and funded payer remain to be recorded before live oracle stages.
5. Mainnet program-level threshold floors and multisig/timelock activation remain pre-Mainnet requirements.
6. Independent security audit and other pre-Mainnet gates remain separate from M1.

## 5. Owner Decision (Owner-Only — Fill & Sign Externally)

- **Decision:** `[ ] ACCEPT M1` / `[ ] ACCEPT WITH CONDITIONS / WAIVERS` / `[ ] REJECT (REQUIRE SUPPLEMENTAL RUN)`
- **Owner Identity:** `___________________________`
- **Date (UTC):** `___________________________`
- **Owner Notes / Conditions / Waivers:** `___________________________`
