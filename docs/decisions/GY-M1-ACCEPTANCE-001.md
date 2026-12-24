# GraveYield M1 Final Owner Acceptance Record (`DR-013`)

- **Decision ID:** `DR-013` / `GY-M1-ACCEPTANCE-001`
- **Acceptance Reference:** `GY-M1-ACCEPTANCE-2026-12-24-M1-RUN-2026-12-23-06`
- **Status:** **OWNER ACCEPTED — M1 15/15 CLOSED WITH EXPLICIT WAIVERS (`PASS_WITH_OWNER_WAIVERS`)**
- **Owner / Sole Designated Authority:** `sethoshi18` (`sethoshi.eth`)
- **Accepted At (UTC):** `2026-12-24T21:28:06Z` (2026-12-25 `05:28:06` UTC+8)
- **Governing Specification:** [`../M1_EXECUTION_SPEC.md`](../M1_EXECUTION_SPEC.md) (`GY-M1-SPEC-001` v1.0.1) & [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) (Rev 2)
- **Companion Bundle Record:** [`../../evidence/m1/M1-RUN-2026-12-23-06/07-owner-acceptance/M1_ACCEPTANCE_RECORD.md`](../../evidence/m1/M1-RUN-2026-12-23-06/07-owner-acceptance/M1_ACCEPTANCE_RECORD.md)
- **Actionability Gate & Mainnet Posture:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved; **zero Mainnet deployment, key generation, fee collection, or real user-fund operation authorized**.

---

## 1. Verified Run & Evidence Provenance

| Field | Value |
|---|---|
| **Run ID** | `M1-RUN-2026-12-23-06` |
| **Source Commit SHA (Run Baseline)** | `f06c0ac` (`f06c0ac18205293c983c806e8a7e69edc5af064d`; local `agave 4.5.1` builds — see `DEV-02`) |
| **Merged Evidence PR & Commit** | PR `#191` (`main @ 528d854`), evidence directory `evidence/m1/M1-RUN-2026-12-23-06/` |
| **Environment** | `local-mainnet-fork` (`liveMainnetMutation: false`, zero real user funds) |
| **Local Fork Genesis Hash** | `c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf` |
| **Fork Anchor Slot** | `484760513` |
| **Target Pool** | Raydium AMM V4 `dreyke` (`EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS`) |
| **Active Program IDs (NS-3)** | GraveScanner `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`; GraveVault `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya` |
| **Epoch Progression** | Real-time unaccelerated `1122 → 1123 → 1124` (`169` observations, ~41h 51m / `150,655.460s`, `clockAccelerated: false`) |
| **Official Verifier Verdict** | `PASS` (`15/15` stages, `25` hashed files, `0` leaked secrets across all `32` bundle files: `31` pre-acceptance PR `#191` files + `07-owner-acceptance/M1_ACCEPTANCE_RECORD.md`) |
| **Stage 6 Independent Review** | `PASS` (`conv:395498c15912f489f2ce604ccf7420cb`, [`stage_06_independent_review_report.md`](../../evidence/m1/M1-RUN-2026-12-23-06/stages/stage_06_independent_review_report.md)) |
| **Final PR `#191` Independent Review** | `PASS_WITH_OWNER_WAIVERS_REQUIRED` (`CONDITIONAL_PASS`) — `conv:93d94eafe8adaf9b52878855f45742b1` ([`independent-review-report.md`](../../evidence/m1/M1-RUN-2026-12-23-06/06-review/independent-review-report.md) & [`sign-off.md`](../../evidence/m1/M1-RUN-2026-12-23-06/06-review/sign-off.md); Code/Tooling & Bundle Integrity `PASS`; 5 material deviations `DEV-01`..`DEV-05` explicitly surfaced for owner disposition) |
| **Infrastructure & Credential Cleanup** | Disposable Vultr VM `gy-m1-fork` destroyed (`2026-12-24`); superseded Draft PR `#190` closed; temporary M1 credentials (`M1_FORK_SSH_KEY`, and `GY_GITHUB_PAT` once no longer needed) scheduled for post-merge revocation |

### 1.1 Detached Integrity Digests (SHA-256)

| Artifact | Path | Lowercase SHA-256 |
|---|---|---|
| Frozen Stage 1–15 Bundle Manifest | [`bundle_manifest.json`](../../evidence/m1/M1-RUN-2026-12-23-06/bundle_manifest.json) | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` |
| Pre-Stage-15 Canonical Digest (`localeCompare`) | *(verified by `m1_evidence_verifier.mjs`)* | `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` |
| Stage 6 Locker Screening Artifact (`v2`) | [`stages/locker_screening_v2.json`](../../evidence/m1/M1-RUN-2026-12-23-06/stages/locker_screening_v2.json) | `8440dc110ca5b32a112d83887d9d8bafb5cc80c3c022f2e17b17930406eb2e51` |
| Stage 6 Independent Review Report | [`stages/stage_06_independent_review_report.md`](../../evidence/m1/M1-RUN-2026-12-23-06/stages/stage_06_independent_review_report.md) | `5b09341932419f15194c36d30d6a25f7a267734dca42b6c4634630eae123c802` |
| Stage 8 Immutable Rust Snapshot Artifact | [`stage_08_snapshot.json`](../../evidence/m1/M1-RUN-2026-12-23-06/stage_08_snapshot.json) | `cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` |
| Final PR `#191` Independent Review Report | [`06-review/independent-review-report.md`](../../evidence/m1/M1-RUN-2026-12-23-06/06-review/independent-review-report.md) | `ead43fa78ebc91c6759f20066eb70cb489ae11184fb28f42df0f19cb8d725d14` |

---

## 2. Explicit Owner Disposition — `OD-1` (Path 0A Waivers)

Owner `sethoshi18` explicitly selects **Path 0A** (`ACCEPT WITH EXPLICIT WAIVERS`) for `M1-RUN-2026-12-23-06` and proceeds directly into **Roadmap v2.0 Phase 1** (pre-audit on-chain security hardening), subject to the binding condition that **Phase 4 (Final Pre-Mainnet Fork Rehearsal)** executes with zero deviations prior to any Mainnet deployment. Per `GY-M1-SPEC-001` §10, these waivers apply **strictly to local-fork run `M1-RUN-2026-12-23-06`** and do **not** amend `GY-M1-SPEC-001` v1.0.1 or `GY-OPS-RB-05` v1.1.0.

1. **`DEV-01` (Critical — Stage 14 Anchor `init` Pre-Emption on 5/11 Scenarios & `S14-06` Double Pre-Emption): WAIVED FOR M1.** Owner acknowledges that `S14-01`, `S14-04`, `S14-05`, `S14-06`, and `S14-07` ran against already-salvaged `dreyke` and hit Anchor's `pool_registry` `init` (`0` / `AccountAlreadyInUse`) — with `S14-06` additionally pre-empted by `jupiterDustThresholdLamports = u64::MAX` (which skips Jupiter vetting/CPI in `salvage_pool.rs` even on an unsalvaged pool) — while `stages/stage_14.json` recorded expected family strings in `actualError`. Waived for M1 closeout on the basis of Rust unit/fork test coverage plus PR `#191` hardening of `scripts/m1_fork/m1_negative_matrix.mjs`; **mandatory closure in Phase 4** on unsalvaged + salvaged pool states (with a realistic dust threshold for `S14-06`) recording real on-chain `observedCustomCode` values (`7002`, `7003`, `7010`, `7013`, `7015`/`7016`, `7018`, `7019`, `6029`, `3012`, `0`).
2. **`DEV-02` (Critical — Deployed ELF & Toolchain Provenance Divergence): WAIVED FOR M1.** Owner acknowledges Run 06 deployed local `agave 4.5.1` builds built from run baseline `f06c0ac` (`04cc634e...`, `4a47c72c...`, with the compiled `.so` binaries not retained on disk or in the bundle for independent byte re-hashing) rather than the CI-pinned `scripts/devnet/provenance.manifest.json` NS-3 digests (`e24ddc5e...`, `8c71fe9d...`, `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0`). Because Phase 1 modifies on-chain program security code before audit freeze, re-running solely for old ELF parity is waived; **mandatory closure in Phases 1 & 4** using deterministic CI-pinned `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` ELFs.
3. **`DEV-03` (High — Stage 6 → Stage 7/8 Evidence Window Gap): WAIVED FOR M1.** Owner acknowledges the `35h 44m 44s` (`689,740`-slot / 2-epoch) gap between Stage 6 locker screening (`slot 484881460`) and Stage 7 certification (`slot 485571200`, where `stages/stage_07.json` recorded `screeningWithinEvidenceWindow: true`) — extending to `690,252` slots at Stage 8 salvage (`slot 485571712`) — without `GY-OPS-RB-05` R9 re-verification inside the 1-hour cert TTL. Mitigated on the isolated single-node local fork plus a fresh UNCX-only RPC read at `slot 485571708` (Streamflow R3 and generic SPL custody R4 were not re-evidenced inside the TTL). **In-TTL `GY-OPS-RB-05` R9 re-verification remains mandatory for Phase 4 and Mainnet operations.**
4. **`DEV-04` (High — Stage 6 Sealed Attestation Errata): ACKNOWLEDGED & WAIVED FOR M1.** Owner acknowledges the 4 transcription discrepancies in sealed `stages/locker_screening_v2.json` vs `stages/stage_06_independent_review_report.md` (erroneous slot `484761539` vs actual `484881460`, `reviewed_at` `07:53:45Z` vs `07:51:02Z`, `agent_identity`, and `review_procedure.name`), preserving the sealed JSON unmutated so manifest digests remain verifiable. **Zero-errata Stage 6 attestation parity is required in Phase 4.**
5. **`DEV-05` (High — Jupiter v6 Swap Leg Disabled via `u64::MAX` & No Rehearsal Artifact): WAIVED FOR M1.** Owner accepts D6 Stage 13 `sweep_dust` exercise (`58,152,133,858,279` raw memecoin units) plus unit-tested `scripts/m1_fork/jupiter_rehearsal.mjs` for M1 closeout; **mandatory live fork-only Jupiter v6 swap CPI (realistic dust threshold) & retained `jupiter_rehearsal.mjs --execute` artifact required in Phase 4** before Mainnet authorization.

### 2.1 Acknowledged Non-Blocking Observations (`OBS-01`–`OBS-08`)

- **`OBS-01`:** Closed pre-merge in PR `#191` (`d947e9e` — regenerated terminal `06-review/sign-off.md` with detached report digest `ead43fa7...` and populated `<PENDING_REFRESHED_REVIEW_SHA256>` in `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md`); PR `#191` code/verifier hardening (`ef4f728` / `9b69021` — exact normative D7 `split_proceeds` 40/40/20 floor math, Stage 1 share-BPS validation, verifier cross-file/secret hardening, narrowed `.prettierignore`) was independently audited `PASS` in §6 of the review report.
- **`OBS-02`:** `stage_04.evaluatedUnixTs` (`1797980000`) predated validator boot by `2h 37m 39s` (genuine C1 inactivity `> 79.59M s` unaffected).
- **`OBS-03`:** Four bundle-retention / single-node limitations acknowledged (`GY-M1-SPEC-001` §4/§15 & `DR-003`): raw 168B C2 / 112B C1 oracle message bytes are not retained as separate files, no standalone `OWN-14` custodian ceremony record or `D-04-C` register is retained in the bundle, and Stage 8 `P2` revalidation ran against the single local-fork RPC endpoint.
- **`OBS-04`:** Governance transferred `890,880` lamports (`3baFYjCn...`) to `protocol_treasury` before `salvage_pool` because the `20%` protocol leg (`14,885` lamports) was below Solana's 0-byte rent-exempt minimum; permanent fix scheduled in Roadmap v2.0 Phase 1 `P1.7` (`vault::initialize` rent-exempt pre-seed).
- **`OBS-05`–`OBS-08`:** `m1_run_state.json` Stage-15 consolidated replay snapshot, verifier v1 `localeCompare` sort compatibility, and remaining operational recording observations in [`independent-review-report.md`](../../evidence/m1/M1-RUN-2026-12-23-06/06-review/independent-review-report.md) acknowledged.

---

## 3. Explicit Owner Disposition — `OD-2` (`GY-M1-SPEC-001` §9 Open Items)

1. **`D-16` and `G-18b`:** Confirmed **`UNAVAILABLE`** — original definitions remain absent from repository and owner records; zero operative M1 or post-M1 effect until original definitions are recovered and explicitly adopted.
2. **`OWN-13`:** `GraveYield/graveyield-console` PR `#13` and PR `#14` are verified **`CLOSED UNMERGED / RETIRED`** (never merged; remaining console parity items folded into **Roadmap v2.0 Phase 2 `P2.3`**). Console **`O7`** (Jupiter dust threshold spec-vs-live reference in `protocol.tsx`: `10,000` vs canonical `666,666` lamports / post-`P1.5` value) is carried forward into **Roadmap v2.0 Phase 2 (`P2.3`)**, strictly separate from `GY_CLAIMS_ACTIONABILITY_GATE` (which remains `OFF` until Phase 5 `OD-6`).
3. **Carried Forward Open to Roadmap v2.0 Phases 1–5:**
   - `G-18` / `ORACLE-003` hosted oracle service & operational runbook (Phase 3)
   - `OWN-14` operational oracle custodian, rotation drill, and funded payer record (Phase 3)
   - Mainnet program-level threshold floors & Squads multisig / 72h timelock activation (Phases 1 & 5)
   - Independent external security audit (Phase 4) & pre-Mainnet gates (Phases 1–5)
   - Post-merge temporary M1 credential cleanup (`M1_FORK_SSH_KEY`, and `GY_GITHUB_PAT` once no longer needed)

---

## 4. Explicit Scope Boundaries (`GY-M1-SPEC-001` §8 — Preserved Verbatim)

This owner acceptance closes **M1 local Mainnet-fork lifecycle validation only**. Per `GY-M1-SPEC-001` §8, M1 completion does **NOT** mean:

- Mainnet readiness;
- production key readiness;
- universal locker detection;
- cryptographic proof of holder-level snapshot invariance;
- completion of independent security audit;
- activation of all AMM adapters;
- permission to use real user funds or conduct Mainnet production operations.
