# GraveYield M1 Final Owner Acceptance Record (`DR-013`)

- **Decision ID:** `DR-013` / `GY-M1-ACCEPTANCE-001`
- **Acceptance Reference:** `GY-M1-ACCEPTANCE-2026-12-24-M1-RUN-2026-12-23-06`
- **Status:** **OWNER ACCEPTED — M1 15/15 CLOSED WITH EXPLICIT WAIVERS (`PASS_WITH_OWNER_WAIVERS`)**
- **Owner / Sole Designated Authority:** `sethoshi18` (`sethoshi.eth`)
- **Accepted At (UTC):** `2026-12-24T21:28:06Z` (2026-12-25 `05:28:06` UTC+8)
- **Governing Specification:** [`../M1_EXECUTION_SPEC.md`](../M1_EXECUTION_SPEC.md) (`GY-M1-SPEC-001` v1.0.1) & [`GY-D5-AGENT-REVIEW-001.md`](GY-D5-AGENT-REVIEW-001.md) (Rev 2)
- **Actionability Gate & Mainnet Posture:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` preserved; **zero Mainnet deployment, key generation, fee collection, or real user-fund operation authorized**.

---

## 1. Verified Run & Evidence Provenance

| Field | Value |
|---|---|
| **Run ID** | `M1-RUN-2026-12-23-06` |
| **Merged PR & Commit** | PR `#191` (`main @ 528d854`), evidence directory `evidence/m1/M1-RUN-2026-12-23-06/` |
| **Environment** | `local-mainnet-fork` (`liveMainnetMutation: false`, zero real user funds) |
| **Local Fork Genesis Hash** | `c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf` |
| **Fork Anchor Slot** | `484760513` |
| **Target Pool** | Raydium AMM V4 `dreyke` (`EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS`) |
| **Active Program IDs (NS-3)** | GraveScanner `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`; GraveVault `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya` |
| **Epoch Progression** | Real-time unaccelerated `1122 → 1123 → 1124` (`169` observations, ~41h 51m, `clockAccelerated: false`) |
| **Official Verifier Verdict** | `PASS` (`15/15` stages, `25` hashed files, `0` leaked secrets across all `31` bundle files) |
| **Stage 6 Independent Review** | `PASS` (`conv:395498c15912f489f2ce604ccf7420cb`) |
| **Final PR `#191` Independent Review** | `PASS_WITH_OWNER_WAIVERS_REQUIRED` (`CONDITIONAL_PASS`) — `conv:93d94eafe8adaf9b52878855f45742b1` (Code/Tooling & Bundle Integrity `PASS`; 5 material deviations `DEV-01`..`DEV-05` explicitly surfaced for owner disposition) |
| **Disposable Fork VM Cleanup** | Vultr VM `gy-m1-fork` destroyed (`2026-12-24`); superseded Draft PR `#190` closed |

### 1.1 Detached Integrity Digests (SHA-256)

| Artifact | Path | Lowercase SHA-256 |
|---|---|---|
| Frozen Stage 1–15 Bundle Manifest | `evidence/m1/M1-RUN-2026-12-23-06/bundle_manifest.json` | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` |
| Pre-Stage-15 Canonical Digest (`localeCompare`) | *(verified by `m1_evidence_verifier.mjs`)* | `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` |
| Stage 6 Locker Screening Artifact (`v2`) | `evidence/m1/M1-RUN-2026-12-23-06/stages/locker_screening_v2.json` | `8440dc110ca5b32a112d83887d9d8bafb5cc80c3c022f2e17b17930406eb2e51` |
| Stage 6 Independent Review Report | `evidence/m1/M1-RUN-2026-12-23-06/stages/stage_06_independent_review_report.md` | `5b09341932419f15194c36d30d6a25f7a267734dca42b6c4634630eae123c802` |
| Stage 8 Immutable Rust Snapshot Artifact | `evidence/m1/M1-RUN-2026-12-23-06/stage_08_snapshot.json` | `cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` |
| Final PR `#191` Independent Review Report | `evidence/m1/M1-RUN-2026-12-23-06/06-review/independent-review-report.md` | `ead43fa78ebc91c6759f20066eb70cb489ae11184fb28f42df0f19cb8d725d14` |

---

## 2. Explicit Owner Disposition — `OD-1` (Path 0A Waivers)

Owner `sethoshi18` explicitly selects **Path 0A** (`ACCEPT WITH EXPLICIT WAIVERS`) for `M1-RUN-2026-12-23-06` and proceeds directly into **Roadmap v2.0 Phase 1** (pre-audit on-chain security hardening), subject to the binding condition that **Phase 4 (Final Pre-Mainnet Fork Rehearsal)** executes with zero deviations prior to any Mainnet deployment:

1. **`DEV-01` (Critical — Stage 14 Anchor `init` Pre-Emption on 5/11 Scenarios): WAIVED FOR M1.** Owner acknowledges that `S14-01`, `S14-04`, `S14-05`, `S14-06`, and `S14-07` hit Anchor's `pool_registry` `init` (`0` / `AccountAlreadyInUse`) on already-salvaged `dreyke` while `stages/stage_14.json` recorded expected family strings in `actualError`. Waived for M1 closeout on the basis of Rust unit/fork test coverage plus PR `#191` hardening of `scripts/m1_fork/m1_negative_matrix.mjs`; **mandatory closure in Phase 4** on unsalvaged + salvaged pool states recording real on-chain `observedCustomCode` values (`7003`, `7013`, `7018`, `7019`, `3012`, `6029`, `7010`, `0`).
2. **`DEV-02` (Critical — Deployed ELF & Toolchain Provenance Divergence): WAIVED FOR M1.** Owner acknowledges Run 06 deployed local `agave 4.5.1` builds (`04cc634e...`, `4a47c72c...`) rather than the CI-pinned `scripts/devnet/provenance.manifest.json` NS-3 digests (`e24ddc5e...`, `8c71fe9d...`, `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0`). Because Phase 1 modifies on-chain program security code before audit freeze, re-running solely for old ELF parity is waived; **mandatory closure in Phases 1 & 4** using deterministic CI-pinned `solana 3.0.10` / `platform-tools 1.54` / `sbpf v0` ELFs.
3. **`DEV-03` (High — Stage 6 → Stage 7/8 Evidence Window Gap): WAIVED FOR M1.** Owner acknowledges the `35h 44m` (`689,740`-slot / 2-epoch) gap between Stage 6 locker screening (`slot 484881460`) and Stage 7/8 (`slot 485571200`/`485571712`) without `GY-OPS-RB-05` R9 re-verification inside the 1-hour cert TTL, mitigated by isolated single-node local-fork execution and fresh UNCX RPC read at `slot 485571708`. **R9 in-TTL re-verification remains mandatory for Phase 4 and Mainnet operations.**
4. **`DEV-04` (High — Stage 6 Sealed Attestation Errata): ACKNOWLEDGED & WAIVED FOR M1.** Owner acknowledges the 4 transcription discrepancies in sealed `stages/locker_screening_v2.json` vs `stages/stage_06_independent_review_report.md` (including erroneous slot `484761539` vs actual `484881460`, `reviewed_at`, `agent_identity`, and `review_procedure.name`), preserving the sealed JSON unmutated so manifest digests remain verifiable.
5. **`DEV-05` (High — Jupiter v6 Swap Leg Disabled via `u64::MAX` & No Rehearsal Artifact): WAIVED FOR M1.** Owner accepts D6 Stage 13 `sweep_dust` exercise plus unit-tested `scripts/m1_fork/jupiter_rehearsal.mjs` for M1 closeout; **mandatory live fork-only Jupiter v6 swap CPI & `jupiter_rehearsal.mjs --execute` artifact required in Phase 4** before Mainnet authorization.

Owner also acknowledges non-blocking operational observations `OBS-02`..`OBS-08` (including `OBS-04` `protocol_treasury` `890,880`-lamport rent-exempt pre-seed — scheduled for permanent fix in Phase 1 `P1.7`).

---

## 3. Explicit Owner Disposition — `OD-2` (`GY-M1-SPEC-001` §9 Open Items)

1. **`D-16` and `G-18b`:** Confirmed **`UNAVAILABLE`** — original definitions remain absent from repository and owner records; zero operative M1 or post-M1 effect until original definitions are recovered and explicitly adopted.
2. **`OWN-13`:** `GraveYield/graveyield-console` PR `#13` and PR `#14` are verified **`CLOSED / SUPERSEDED`** (never merged) and formally retired as open M1 dispositions; Console **O7** (claims actionability / operational console hardening) is carried forward into **Roadmap v2.0 Phase 2**.
3. **Carried Forward Open to Roadmap v2.0 Phases 1–5:**
   - `G-18` / `ORACLE-003` hosted oracle service & operational runbook (Phase 3)
   - `OWN-14` operational oracle custodian, rotation drill, and funded payer record (Phase 3)
   - Mainnet program-level threshold floors & Squads multisig / 72h timelock activation (Phases 1 & 5)
   - Independent external security audit & pre-Mainnet gates (Phases 1–4)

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
