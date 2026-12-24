# M1 Final Owner Acceptance Record — `M1-RUN-2026-12-23-06` (`DR-013`)

> **STATUS:** **`OWNER ACCEPTED WITH EXPLICIT WAIVERS (PATH 0A)`** — Per `GY-M1-SPEC-001` §8 and `GY-D5-AGENT-REVIEW-001` §5.2, owner acceptance is an exclusively owner-only act and is NEVER granted by any agent or automated verifier. Recorded by sole designated protocol owner `sethoshi18` (`sethoshi.eth`) on `2026-12-24T21:28:06Z` (2026-12-25 `05:28:06` UTC+8). Canonical decision record: [`docs/decisions/GY-M1-ACCEPTANCE-001.md`](../../../../docs/decisions/GY-M1-ACCEPTANCE-001.md) (`DR-013` in [`docs/DECISIONS.md`](../../../../docs/DECISIONS.md)). `GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved.

## 1. Run Identification & Provenance

| Field | Value |
|---|---|
| **Acceptance Reference** | `GY-M1-ACCEPTANCE-2026-12-24-M1-RUN-2026-12-23-06` |
| **Run ID** | `M1-RUN-2026-12-23-06` |
| **Governing Spec** | `GY-M1-SPEC-001` v1.0.1 ([`docs/M1_EXECUTION_SPEC.md`](../../../../docs/M1_EXECUTION_SPEC.md)) & [`GY-D5-AGENT-REVIEW-001.md`](../../../../docs/decisions/GY-D5-AGENT-REVIEW-001.md) (Rev 2) |
| **Merged Evidence PR & Commit** | PR `#191` (`main @ 528d854`) |
| **Source Commit SHA (Run Baseline)** | `f06c0ac` (`f06c0ac18205293c983c806e8a7e69edc5af064d`; built locally with `agave 4.5.1` — see §3.1 `DEV-02` ELF/toolchain divergence from CI-pinned `scripts/devnet/provenance.manifest.json`) |
| **Environment** | `local-mainnet-fork` (`liveMainnetMutation: false`, zero real user funds) |
| **Local Fork Genesis Hash** | `c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf` |
| **Fork Anchor Slot** | `484760513` |
| **Target Pool** | Raydium AMM V4 `dreyke` (`EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS`) |
| **Active Program IDs (NS-3)** | GraveScanner `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`; GraveVault `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya` |
| **Official Verifier Verdict** | `PASS` (`15/15` stages, `25` hashed files, `169` continuity entries across epochs `1122 → 1123 → 1124` / ~41h 51m unaccelerated, `0` leaked secrets across all `32` bundle files: `31` pre-acceptance PR `#191` files + this record) |
| **Stage 6 Independent Agent Review** | `PASS` (`conv:395498c15912f489f2ce604ccf7420cb`, [`stages/stage_06_independent_review_report.md`](../stages/stage_06_independent_review_report.md)) |
| **Final PR `#191` Independent Agent Review** | `PASS_WITH_OWNER_WAIVERS_REQUIRED` (`CONDITIONAL_PASS`) — `conv:93d94eafe8adaf9b52878855f45742b1` ([`06-review/independent-review-report.md`](../06-review/independent-review-report.md) & [`06-review/sign-off.md`](../06-review/sign-off.md); Code & Bundle Integrity `PASS`; 5 material deviations `DEV-01`..`DEV-05` dispositioned below) |

### 1.1 Detached Integrity Digests (SHA-256)

| Artifact | Bundle Relative Path | Lowercase SHA-256 |
|---|---|---|
| Frozen Stage 1–15 Bundle Manifest | [`bundle_manifest.json`](../bundle_manifest.json) | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` |
| Pre-Stage-15 Canonical Digest (`localeCompare`) | *(verified by `m1_evidence_verifier.mjs`)* | `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` |
| Stage 6 Locker Screening Artifact (`v2`) | [`stages/locker_screening_v2.json`](../stages/locker_screening_v2.json) | `8440dc110ca5b32a112d83887d9d8bafb5cc80c3c022f2e17b17930406eb2e51` |
| Stage 6 Independent Review Report | [`stages/stage_06_independent_review_report.md`](../stages/stage_06_independent_review_report.md) | `5b09341932419f15194c36d30d6a25f7a267734dca42b6c4634630eae123c802` |
| Stage 8 Immutable Rust Snapshot Artifact | [`stage_08_snapshot.json`](../stage_08_snapshot.json) | `cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` |
| Final PR `#191` Independent Review Report | [`06-review/independent-review-report.md`](../06-review/independent-review-report.md) | `ead43fa78ebc91c6759f20066eb70cb489ae11184fb28f42df0f19cb8d725d14` |

## 2. Explicit Scope Boundaries (`GY-M1-SPEC-001` §8)

Signing this record accepts M1 local Mainnet-fork lifecycle completion **only**. Per `GY-M1-SPEC-001` §8, M1 completion does **NOT** mean:

- Mainnet readiness;
- production key readiness;
- universal locker detection;
- cryptographic proof of holder-level snapshot invariance;
- completion of independent security audit;
- activation of all AMM adapters;
- permission to use real user funds or conduct Mainnet production operations.

## 3. Deviations, Findings & Owner-Decision Items (`OD-1`)

Per `GY-M1-SPEC-001` §10, these Path 0A waivers apply **strictly to local-fork run `M1-RUN-2026-12-23-06`** and do **not** amend `GY-M1-SPEC-001` v1.0.1 or `GY-OPS-RB-05` v1.1.0.

### 3.1 Critical / High Material Deviations — Explicitly Waived for M1 (Path 0A, Gated on Phase 4)

- [x] **`DEV-01` / `C-2` — Stage 14 Anchor `init` Pre-Emption (5/11 Scenarios) & `S14-06` Double Pre-Emption (WAIVED FOR M1):** Only **6 of 11** Stage 14 scenarios exercised distinct intended rejection paths (`S14-02` Anchor `3012`, `S14-03` Scanner `6029`, `S14-08` RB-05 orchestrator gate, `S14-09` Vault `7010`, `S14-10` `claim_record` `init` `0`, `S14-11` `pool_registry` `init` `0`). The other **5 of 11** (`S14-01`, `S14-04`, `S14-05`, `S14-06`, `S14-07`) ran against already-salvaged `dreyke` and hit Anchor's `pool_registry` `init` (`0` / `AccountAlreadyInUse`) — with `S14-06` additionally pre-empted by `jupiterDustThresholdLamports = u64::MAX` — while `stages/stage_14.json` recorded expected family strings in `actualError`. Waived for M1 closeout (relying on Rust unit/fork coverage + PR `#191` `m1_negative_matrix.mjs` hardening); **mandatory zero-deviation closure in Phase 4** on unsalvaged + salvaged pool states (realistic dust threshold for `S14-06`) recording real `observedCustomCode` values (`7002`, `7003`, `7010`, `7013`, `7015`/`7016`, `7018`, `7019`, `6029`, `3012`, `0`).
- [x] **`DEV-02` / `C-3` — Deployed ELF & Toolchain Provenance Divergence (WAIVED FOR M1):** Run 06 deployed local `agave 4.5.1` builds from `f06c0ac` (`grave_scanner.so` `04cc634e...`, `grave_vault.so` `4a47c72c...`; `.so` binaries not retained on disk or in the bundle) rather than CI-pinned `scripts/devnet/provenance.manifest.json` NS-3 ELFs (`e24ddc5e...`, `8c71fe9d...`, `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0`). Waived for M1 closeout because Phase 1 modifies program ELFs pre-audit; **mandatory deterministic `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` ELF re-pinning in Phase 1 and rehearsal in Phase 4**.
- [x] **`DEV-03` / `H-1` — Stage 6 → Stage 7/8 Evidence Window Gap (WAIVED FOR M1):** Stage 6 locker screening ran at `slot 484881460` (`2026-12-23T07:47:01Z`, Epoch `1122`), `35h 44m 44s` (`689,740` slots / 2 epochs) before Stage 7 certification (`slot 485571200`, `2026-12-24T19:31:46Z`, Epoch `1124`, where `stages/stage_07.json` recorded `screeningWithinEvidenceWindow: true`) and `690,252` slots before Stage 8 salvage (`slot 485571712`), without `GY-OPS-RB-05` R9 re-verification inside the 1-hour cert TTL. Mitigated on the isolated single-node fork plus fresh UNCX-only RPC read at `slot 485571708` (Streamflow R3 and generic SPL custody R4 not re-evidenced inside TTL). **In-TTL `GY-OPS-RB-05` R9 re-verification remains mandatory for Phase 4 and Mainnet.**
- [x] **`DEV-04` / `H-2` — Stage 6 Sealed Attestation Errata (ACKNOWLEDGED & WAIVED FOR M1):** Sealed `stages/locker_screening_v2.json` (`reviewer_attestation`) contains 4 transcription discrepancies relative to `stages/stage_06_independent_review_report.md`: erroneous slot `484761539` vs actual RPC query slot `484881460`, `reviewed_at` `07:53:45Z` vs `07:51:02Z`, `agent_identity`, and `review_procedure.name`. Sealed JSON preserved unmutated to protect SHA-256 integrity; **zero-errata Stage 6 attestation parity required in Phase 4**.
- [x] **`DEV-05` / `H-5` — Jupiter v6 Swap Leg Disabled & No Rehearsal Artifact Retained (WAIVED FOR M1):** `stage_01.json` set `jupiterDustThresholdLamports = u64::MAX` (`18446744073709551615`), intentionally skipping Jupiter v6 CPI swap in Stage 8 so all `58,152,133,858,279` raw memecoin units exercised Stage 13 `sweep_dust` (D6), with no live `jupiter_rehearsal.mjs` artifact retained (`GY-M1-SPEC-001` §1.1 / §7 item 7). **Mandatory live fork-only Jupiter v6 swap CPI (realistic dust threshold) & retained `jupiter_rehearsal.mjs --execute` artifact required in Phase 4.**

### 3.2 Operational & Recording Observations — Acknowledged (`OBS-01`–`OBS-08`)

- [x] **`OBS-04` / `NB-3` — `protocol_treasury` Rent-Exempt Seed:** Governance transferred `890,880` lamports (`3baFYjCn...`) to `protocol_treasury` before `salvage_pool` because the `20%` protocol leg (`14,885` lamports) was below Solana's 0-byte rent-exempt minimum; permanent fix scheduled in Roadmap v2.0 Phase 1 `P1.7` (`vault::initialize` rent-exempt pre-seed).
- [x] **`OBS-01` (`d947e9e`) & PR `#191` Orchestrator/Verifier Hardening (`C-1`, `M-6`, `M-7`, `L-3` in `ef4f728`/`9b69021`) Verified:** Pre-merge `OBS-01` closed by regenerating `06-review/sign-off.md` (with detached report digest `ead43fa7...`) and populating `<PENDING_REFRESHED_REVIEW_SHA256>` in `M1_ACCEPTANCE_RECORD_TEMPLATE.md`; Stage 9 aligned to exact normative D7 `split_proceeds` 40/40/20 floor math, Stage 1 share-BPS validation added, `m1_evidence_verifier.mjs` hardened with directory-wide secret scanning and cross-file hash checks, and `.prettierignore` narrowed to `evidence/**/*.json` and `evidence/**/*.jsonl` (audited `PASS` in report §6).
- [x] **`OBS-02`, `OBS-03`, `OBS-05`–`OBS-08` / `M-2`, `M-3`, `M-4`, `NB-5`, `NB-6` — Evidence Recording Notes Acknowledged:** `stage_04.evaluatedUnixTs` (`1797980000`) predated validator boot by `2h 37m 39s` (genuine C1 inactivity `> 79.59M s` unaffected); `m1_run_state.json` is a Stage-15 consolidated replay snapshot; raw 168B C2 / 112B C1 oracle message bytes, standalone `OWN-14` custodian ceremony details, and a standalone `D-04-C` register are not retained in the bundle; Stage 8 `P2` revalidation ran against the single local-fork RPC; `m1_evidence_verifier.mjs` retains v1 `localeCompare` sort.

## 4. Open Items Not Silently Resolved (`GY-M1-SPEC-001` §9 / `OD-2`)

Per `GY-M1-SPEC-001` §9, none of the following are silently resolved by this M1 run; owner dispositions are explicitly recorded under `DR-013`:

1. **`D-16` and `G-18b`:** Confirmed **`UNAVAILABLE`** identifiers with zero operative M1 or post-M1 effect until original definitions are recovered and explicitly adopted.
2. **`G-18` / `ORACLE-003`:** Remains a separate oracle-service operational gate (carried forward to Roadmap v2.0 Phase 3 `P3.2`).
3. **`OWN-13`:** `GraveYield/graveyield-console` PR `#13` and PR `#14` recorded **`CLOSED UNMERGED / RETIRED`** (remaining parity items folded into Roadmap v2.0 Phase 2 `P2.3`); Console **`O7`** (Jupiter dust threshold spec-vs-live reference in `protocol.tsx`: `10,000` vs canonical `666,666` lamports / post-`P1.5` value) carried forward to **Phase 2 (`P2.3`)**, strictly separate from `GY_CLAIMS_ACTIONABILITY_GATE=OFF` (Phase 5 `OD-6`).
4. **`OWN-14`:** Operational oracle custodian, rotation drill, and funded payer remain to be recorded before live oracle stages (Roadmap v2.0 Phase 3 `P3.2`).
5. **Mainnet Governance & Threshold Floors:** Mainnet program-level threshold floors and Squads multisig / 72h timelock activation remain pre-Mainnet requirements (Roadmap v2.0 Phases 1 & 5).
6. **External Security Audit & Pre-Mainnet Gates:** Independent external security audit (Phase 4) and pre-Mainnet gates (Phases 1–5) remain separate from M1.

## 5. Owner Decision (Recorded — Owner-Only)

- **Decision:** `[ ] ACCEPT M1` / `[x] ACCEPT WITH CONDITIONS / WAIVERS` *(Roadmap v2.0 Path 0A)* / `[ ] REJECT (REQUIRE SUPPLEMENTAL RUN)`
- **Owner Identity:** `sethoshi18` (`sethoshi.eth`)
- **Date (UTC):** `2026-12-24T21:28:06Z` (2026-12-25 `05:28:06` UTC+8)
- **Owner Notes / Conditions / Waivers:** Path 0A selected (`DR-013`). `DEV-01`..`DEV-05` explicitly waived strictly for local-fork M1 Run `M1-RUN-2026-12-23-06`, conditioned on zero-deviation closure in Roadmap v2.0 Phase 4 (audited CI-pinned `solana 3.0.10`/`v0` ELFs, unsalvaged + salvaged negative-matrix `observedCustomCode` capture with realistic dust threshold, in-TTL `GY-OPS-RB-05` R9 screening + zero-errata Stage 6 attestation parity, and live fork-only Jupiter v6 swap CPI + `jupiter_rehearsal.mjs --execute` artifact). `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and all `GY-M1-SPEC-001` §8 non-claims preserved; temporary Vultr VM `gy-m1-fork` destroyed; Draft PR `#190` closed; post-merge M1 credential revocation (`M1_FORK_SSH_KEY`, and `GY_GITHUB_PAT` once no longer needed) tracked to close Phase 0 housekeeping.
