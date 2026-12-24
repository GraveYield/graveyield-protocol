# Independent Agent Review Report — GraveYield M1 Run `M1-RUN-2026-12-23-06` & PR #191

## 1. Structured Reviewer Attestation Metadata (`GY-D5-AGENT-REVIEW-001` Rev 2 §5)

| Field | Value |
|---|---|
| **`reviewer_kind`** | `independent-agent` |
| **`reviewed_at`** | `2026-12-24T20:33:00Z` |
| **`agent_identity`** | `antigravity-independent-review-subagent` |
| **`agent_model_version`** | `google/gemini-pro-antigravity (research read-only subagent, fresh context)` |
| **`reviewer_invocation_identity`** | `conv:93d94eafe8adaf9b52878855f45742b1` *(separate, fresh-context, read-only invocation; strictly distinct from producer invocation `conv:2b10f3f6-4b38-405c-a867-2e91330b001c` and Stage 6 reviewer invocation `conv:395498c15912f489f2ce604ccf7420cb`)* |
| **Run ID** | `M1-RUN-2026-12-23-06` |
| **Pull Request / Branch Reviewed** | PR #191 — `m1/run-2026-12-23-06-complete` @ HEAD `7d2930af8b615ed49dae88de12e5b275ca83fa37` vs `main` @ `f06c0ac18205293c983c806e8a7e69edc5af064d` (clean working tree) |
| **Target Environment & Pool** | `local-mainnet-fork` (`liveMainnetMutation: false`, genesis `c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf`, fork slot `484760513`); Raydium AMM V4 (`675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`) pool `EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS` (`coin_mint` `6CAtDdqiY8QmB7NBneT9fNoG2mYQPWrAhTo6A5X1Gxws`, `pc_mint` WSOL `So11111111111111111111111111111111111111112`, `lp_mint` `DPYCSBmFzHgkVKKCDU3KZvkWpPzctWEajiKCPzUC3sNY`) |
| **Access Posture** | Strictly read-only inspection of repository disk state and read-only command execution; zero files created, modified, or deleted; zero RPC mutations or operational actions executed |
| **`attestation_record_digest_sha256`** | *Intentionally omitted from this document per `GY-D5-AGENT-REVIEW-001` §6.3 (non-circular detached-digest rule). Must be computed externally over the exact committed UTF-8 bytes of `06-review/independent-review-report.md` and stored only in detached locations (`06-review/sign-off.md`, `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md`).* |

### 1.1 `review_procedure`

| Document / Procedure | Version | Repository Path | Lowercase SHA-256 |
|---|---|---|---|
| Independent Agent-Review Policy (`GY-D5-AGENT-REVIEW-001`) | Revision 2 (2026-12-04) | `docs/decisions/GY-D5-AGENT-REVIEW-001.md` | `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4` |
| GraveYield M1 Execution Specification (`GY-M1-SPEC-001`) | 1.0.1 | `docs/M1_EXECUTION_SPEC.md` | `f5e2b2433b134bc7afb44430945d3b0665fb5b66a34c6b0afe4d9f10db237f62` |
| GraveYield M1 Owner Decision Record (`GY-M1-OWNER-DECISIONS-001`) | DR-003 (2026-11-19) | `docs/decisions/GY-M1-OWNER-DECISIONS-001.md` | `0047880f05c5648d1bca5f7ee66c6df1e173f78c866c16767eb8e2440c97cb9e` |
| Manual Locker Screening Runbook (`GY-OPS-RB-05`) | 1.1.0 | `docs/ops/GY-OPS-RB-05.md` | `da6da326e4c923ca5a4565b4df60b814a6bfa6f0ee5438bde6161b9d90b5783f` |
| Ratified Locker Inventory (`gy.locker-inventory.v1`) | 1.1.0 | `docs/ops/locker-inventory.json` | `38f0ab862019aa6b99b4d0d391974f8fc5d8fea0758d0f0ad0230bef3f21ee01` |
| Locker Screening Schema (`gy.locker-screening.v2`) | v2 (Rev 2) | `docs/ops/locker-screening-v2.schema.json` | `21ed5fe5792a84713ba4668b86ae6c91da13afb6ceefa0637ef1e149f64a993f` |
| NS-3 ELF Provenance Manifest (`graveyield.provenance/1`) | 1 | `scripts/devnet/provenance.manifest.json` | `20424b4316bbbbbbaed9e4b1d5de829c2862c14fc992123fdabc961136dbe81c` |

### 1.2 `evidence_bundle_digest_sha256` (Explicit M1 Manifest & Canonical Digest Mapping)

Because M1 uses the Stage 1–15 bundle layout (`gy-m1-evidence-bundle-manifest-v1`) rather than the D5-only 5-directory layout (`01-producer-run/`..`05-publication-readback/`), the frozen pre-review bundle is bound non-circularly by three complementary, independently recomputed SHA-256 digests:

| Digest Role | Recipe / Scope | Lowercase SHA-256 |
|---|---|---|
| **M1 Frozen Bundle Manifest Self-Digest** (`bundle_manifest.json`) | Raw SHA-256 of `evidence/m1/M1-RUN-2026-12-23-06/bundle_manifest.json` (4,428 bytes; hash-pins all 25 frozen Stage 1–15 files including `stages/stage_15.json`; excludes `06-review/*`, `07-owner-acceptance/*`, `m1_run_state.json`, and `stages/locker_screening_v2.frozen.json`) | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` |
| **M1 Pre-Stage-15 Canonical Files Digest** (`stage_15.bundleManifestSha256` / `m1_evidence_verifier.mjs`) | SHA-256 of `\n`-joined `relPath:sha256` over the 24 manifested files prior to `stages/stage_15.json`, sorted via JS `localeCompare` *(verified identical under `LC_ALL=C` and `LC_ALL=en_US.UTF-8` in Node ICU; UTF-8 byte-sorted cross-reference digest is `bc7e35325d9bd81ede4f8aa5afe39d16cdef0869660dc5309a6386160fffbf32` — see `OBS-06`)* | `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` |
| **Stage 6 D5 §6.2 Frozen Screening Bundle Digest** (`graveyield.d5-evidence-bundle-digest.v1`) | RFC 8785 JCS SHA-256 over `03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json` in frozen form (`manifest_sha256` and `reviewer_attestation` excluded: `3,902` bytes, SHA-256 `317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28`; invariant under D-5 post-freeze completion) | `9a20c55f56140ef7f92a32051bf49d377679a0cf859f0eef6fe47f5615f2eb7a` |

---

## 2. Executive Verdict

### Overall Verdict: **`PASS_WITH_OWNER_WAIVERS_REQUIRED` (`CONDITIONAL_PASS`)**

This verdict is strictly separated into two independent determinations. Per `GY-D5-AGENT-REVIEW-001` §5.2 and `GY-M1-SPEC-001` §§8–10, an agent verdict never grants owner approval and never waives a specification requirement.

| Review Track | Verdict | Summary Basis |
|---|---|---|
| **1. PR #191 Code/Tooling Diff & Frozen Bundle Integrity** | **`PASS`** *(with 1 pre-merge hygiene/finalization prerequisite: `OBS-01`)* | All 25 manifested files and `bundle_manifest.json` verify byte-for-byte; `m1_evidence_verifier.mjs` (`PASS`, 15/15 stages), `node --test scripts/m1_fork/*.test.mjs` (`16/16`), `prettier --check .`, `terminology-lint.sh`, and `doc-links-lint.sh` (`593` links) all pass; zero leaked secrets, zero retired legacy program IDs, zero filesystem path leaks across all 30 bundle files; all 13 PDAs/ATAs, 7 Ed25519 curve checks, Merkle leaves/root/proofs, C1/C2/D7/claim/dust math, Stage 5 continuity, and Stage 6 dual Python+Node RFC 8785 JCS digests re-derive cleanly. The 5 modified code/config files are sound and directly enforce exact normative D7 `split_proceeds` math. Before PR merge, stale `06-review/sign-off.md` must be regenerated as the terminal §6.1 step 8 record and `<PENDING_REFRESHED_REVIEW_SHA256>` in `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md` must be populated (`OBS-01`). |
| **2. M1 Specification Conformance (`GY-M1-SPEC-001` v1.0.1 / `GY-OPS-RB-05` v1.1.0 / NS-3 Provenance)** | **`CONDITIONAL_PASS — 5 MATERIAL DEVIATIONS REQUIRE EXPLICIT OWNER DISPOSITION`** | Independent audit confirms **five (5) material deviations** in the frozen Run `M1-RUN-2026-12-23-06` evidence bundle that cannot be silently waived: **`DEV-01`** (Critical: 5/11 Stage 14 negative scenarios pre-empted on-chain by Anchor `pool_registry` `init` `AccountAlreadyInUse` while `actualError` recorded expected error-family strings), **`DEV-02`** (Critical: deployed local `agave 4.5.1` ELFs diverge from CI-pinned `scripts/devnet/provenance.manifest.json` `solana 3.0.10`/`v0` NS-3 digests and `.so` binaries are not retained), **`DEV-03`** (High: `35h 44m 44s` / `689,740`-slot / 2-epoch gap between Stage 6 locker screening and Stage 7/8 without `GY-OPS-RB-05` R9 re-verification inside the 1h cert TTL), **`DEV-04`** (High: 4 transcription discrepancies in sealed `stages/locker_screening_v2.json` `reviewer_attestation` vs `stages/stage_06_independent_review_report.md`, including wrong slot `484761539`), and **`DEV-05`** (High: `jupiterDustThresholdLamports = u64::MAX` intentionally skipped the Stage 8 Jupiter v6 swap CPI and no live `jupiter_rehearsal.mjs` output artifact is retained). Owner must explicitly waive each deviation or require supplemental run(s) before signing M1 acceptance. |

---

## 3. `review_scope` — What Was Independently Re-Checked vs What Was NOT Witnessed

### 3.1 What Was Independently Re-Checked

1. **Repository state & full PR #191 diff audit:** Verified branch `m1/run-2026-12-23-06-complete` @ `7d2930af8b615ed49dae88de12e5b275ca83fa37` vs `main` @ `f06c0ac18205293c983c806e8a7e69edc5af064d` (3 commits: `83890bb`, `ef4f728`, `7d2930a`; 30 added files in `evidence/m1/M1-RUN-2026-12-23-06/`, 5 modified non-evidence files). Audited every changed line in `.prettierignore`, `scripts/m1_fork/m1_lifecycle_orchestrator.mjs`, `scripts/m1_fork/m1_lifecycle_orchestrator.test.mjs`, `scripts/m1_fork/m1_negative_matrix.mjs`, and `scripts/m1_fork/m1_evidence_verifier.mjs` directly against `programs/grave-vault/src/instructions/salvage_pool.rs`, `claim_lp_proceeds.rs`, `sweep_dust.rs`, `constants.rs`, `errors.rs`, `merkle.rs`, `programs/grave-scanner/src/*`, and `GY-M1-SPEC-001`.
2. **Read-only CLI verification suite:** Directly executed:
   - `node scripts/m1_fork/m1_evidence_verifier.mjs --bundle-dir evidence/m1/M1-RUN-2026-12-23-06` (default locale, `LC_ALL=C`, and `LC_ALL=en_US.UTF-8`) -> `PASS`
   - `node --test scripts/m1_fork/*.test.mjs` -> `16/16` pass
   - `npx prettier --check .` -> `PASS`
   - `bash scripts/terminology-lint.sh` -> `PASS`
   - `bash scripts/doc-links-lint.sh` -> `PASS` (`593` relative link targets)
   - `bash scripts/check-toolchain.sh` -> confirmed host toolchain mismatch vs `3.0.x` pin (`node 22.23.5` vs `24.x`, `rust 1.91.1`, `pnpm 9.12.0`; note `python3 scripts/validate-locker-docs-schemas.py` could not run directly because Python `jsonschema` is not installed in the host environment, so every schema rule of `docs/ops/locker-screening-v2.schema.json` was verified programmatically in Python directly from the committed schema file).
3. **Bundle integrity, strict JSON parsing, containment & hygiene scan:** Re-computed raw SHA-256 and byte lengths of `bundle_manifest.json` and all 25 manifested files plus all 4 unmanifested companion files on disk (30 files total); verified zero path traversals and zero duplicate manifest paths; verified strict duplicate-key-free JSON parsing on all 27 `.json`/`.jsonl` files; scanned all 30 files for private keys, PATs, RPC query secrets, Bearer tokens, 64-byte Solana keypair arrays, retired NS-1/NS-2 program IDs (`5JiCVxES6RYcrFGnFkqKyDmr7fc3EkYaSCbfgJq7zvNF`, `HUyoG5vUmYZJDjdBCxRLLAfm98vEXh63WL3pLARox3v6`, `CuQZesHk8eHvaoNTFiTr1hUjfVKGCqDZHTTe8HkJAo54`, `Bd5smhQgMrvcRw9j659MNTKySpBJsKZLBKtinCAGs7rg`), host filesystem paths, and internal runtime-harness strings.
4. **Independent cryptographic & mathematical re-derivations (Python + Node.js):**
   - Pure Ed25519 curve-membership verification (`is_on_curve = true`) for all 6 role pubkeys and all 3 `generic_custody.owners[]` addresses.
   - Pure SHA-256 PDA/ATA re-derivation (all 13 recorded PDAs/ATAs + `protocol_treasury` PDA `62PtDEQWpyi9rHSyAu43FLny19AJL9A9fSzqrYkYchAN` bump `255`).
   - Full Merkle leaf (`SHA256(pubkey || lp_balance_le_u64)`), sorted-pair root (`SHA256(min || max)`), supply reconciliation, and inclusion-proof verification for both `stages/preflight_snapshot.json` and `stage_08_snapshot.json`.
   - Dual-implementation (Python + Node.js) RFC 8785 JCS canonicalization of Stage 6 frozen form, D-5 post-freeze invariance, R7 `manifest_sha256` (both frozen and completed), §6.2 `evidence_bundle_digest_sha256`, §6.3 `attestation_record_digest_sha256`, raw RPC response digests (`sha256("null")` and `sha256("[]")`), governing document digests, and field-by-field parity diff between `stages/locker_screening_v2.json` and `stages/stage_06_independent_review_report.md`.
   - Exact arithmetic verification of Stage 3 Q64.64 price collapse, Stage 4 C1 inactivity and timestamp alignment vs validator boot, Stage 5 full 169-entry continuity log (timestamps, slots, epochs, `epoch * 432000 + slotIndex == slot`, slot pacing `ms/slot`, exact epoch transition indices, and equality with `stages/stage_05.json`), Stage 6→7→8 timing and slot gaps, Stage 9 D7 40/40/20 floor-remainder math & rent balance, Stage 10 immutable SHA-256 lock, Stage 11 pro-rata claim floor & stranded Salvor P2 leaf math, Stage 13 LP-bucket invariance, Stage 14 `SalvagePool<'info>` Anchor `init` ordering analysis, Stage 15 canonical digest (`localeCompare` vs UTF-8 byte sort), and `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md` parity with `GY-M1-SPEC-001` §§8–9.

### 3.2 What Was NOT Witnessed

The independent review agent explicitly records that the following were **NOT witnessed** and are accepted only insofar as reflected in retained read-only evidence artifacts:

1. **Live local Mainnet-fork validator execution:** The reviewer did not observe the `solana-test-validator` process running over the 41.85-hour Stage 5 window, did not inspect live RPC responses from `http://127.0.0.1:8899`, and did not witness live transaction submission, simulation, or confirmation for any Stage 1–14 signature.
2. **Compiled `.so` ELF binaries and on-chain account byte readbacks:** Neither `target/deploy/grave_scanner.so` nor `target/deploy/grave_vault.so` is present on disk or in the bundle, and raw on-chain account data (`AmmInfo`, `ProtocolConfig`, `LaunchPrice`, `EligibilityAnchor`, `EligibilityCert`, `PoolRegistry`, `SalvageReceipt`, `ClaimRecord`, SPL Token accounts) was not queried from a live validator or independently decoded from raw bytes.
3. **Raw oracle attestation payloads & Ed25519 signature verification:** Raw 168-byte C2 (`ORACLE-001`) and 112-byte C1 (`ORACLE-002`) Ed25519 messages, signatures, `SlotHashes` sysvar readbacks, and Mainnet first-swap/last-swap transaction histories are not retained in the bundle and were not cryptographically verified against the oracle pubkeys.
4. **Live Stage 6 RPC transport & Stage 8 independent RPC revalidation:** Pre-hash raw RPC transport payloads for Stage 6 (`null`, `[]`, `AmmInfo` SHA-256) and the Stage 8 `grave-snapshotter` execution / revalidation run were not directly observed; no second RPC endpoint output artifact is retained.
5. **Key custody & operational ceremonies:** Physical/logical storage, access controls, isolation from Mainnet keys, and non-custody of private keys (`GY-M1-SPEC-001` §1.3 / `OWN-14`) were not witnessed beyond confirming zero private key material in the retained repository/bundle files.
6. **Live Jupiter v6 fork-only swap execution:** No Jupiter v6 swap CPI executed in Stage 8 (`jupiterDustThresholdLamports = u64::MAX`) and no `jupiter_rehearsal.mjs` run artifact was witnessed or retained.
7. **Lockers or custody outside ratified inventory v1.1.0:** Per `GY-OPS-RB-05` R10, locker screening covers UNCX and Streamflow plus generic SPL Token enumeration only (Team Finance and PinkSale remain `candidate_unverified`); universal detection is not established.

---

## 4. `evidence_artifact_digests[]` — Complete Digest Inventory

### 4.1 Frozen Stage 1–15 Manifested Bundle Files (25 Files, Raw Bytes)

Every file below was verified contained inside `evidence/m1/M1-RUN-2026-12-23-06/`, free of duplicates, and byte-for-byte equal to its `bundle_manifest.json` SHA-256:

| Relative Path (`name`) | Byte Length | Verified Lowercase SHA-256 (`sha256`) |
|---|---:|---|
| `continuity.jsonl` | `33762` | `40419076c8631feda31cad041be6ca39e8613d402fb1e7e02c3326f6752036bc` |
| `key_custody_pubkeys.json` | `882` | `9139060e01fb731f5b918fc01023cf2697e168afac2c70e43831d2d34b74127b` |
| `stage_08_snapshot.json` | `1560` | `cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` |
| `stages/fixture_manifest.json` | `4910` | `cdc694c15e514ad6a1d07a8674aa5e12aa185b0a94b4d7506146fdd2b6c07304` |
| `stages/locker_screening_v2.json` | `7357` | `8440dc110ca5b32a112d83887d9d8bafb5cc80c3c022f2e17b17930406eb2e51` |
| `stages/preflight_snapshot.json` | `1560` | `0316676db2795d69bb738bf12e9e783864605a0a22a3d6a518f77da959893a0e` |
| `stages/stage_01.json` | `1495` | `7a4a08b944563080f383b3bcac3918d34837188ba41291e74bd67ce8dadb4523` |
| `stages/stage_02.json` | `522` | `398cf228d690d02a3728efeac0ee6dd87e6c2fa7f52fe62174aa4d0976c5d52d` |
| `stages/stage_03.json` | `975` | `6e653bf1537268c7b3966f8f0f9f49c343d737d40f7760b6fe6d1cb441ff64e7` |
| `stages/stage_04.json` | `657` | `a88e8384aa6fb28145bfe0c441f9ed5ac883e7b527bc8da36b2f5cc1b8e78074` |
| `stages/stage_05.json` | `45235` | `ab07a58fc06d96164b949db3a9c7ac39e30d56c39118753a13b6acb42fc7e415` |
| `stages/stage_06_freeze_meta.json` | `547` | `ea65c4313a6f8c9acd3fede28b59256e37fa1e96ca6a995146348379f9b57eed` |
| `stages/stage_06_independent_review_report.md` | `18741` | `5b09341932419f15194c36d30d6a25f7a267734dca42b6c4634630eae123c802` |
| `stages/stage_06_rpc.json` | `1406` | `8a3f121d3f7a8c4df8d1a2b1762918b7637c777a745068fe3c5cce3ef74de262` |
| `stages/stage_06.json` | `1042` | `93163da85f75c9cc4bc6dd1eeadbc6f7251ac189436185c13e8e2646d1224fde` |
| `stages/stage_07.json` | `507` | `6acbd63ac080951b7facdc20b9633140bf82238921f921f119b392f6abbd9084` |
| `stages/stage_08_alt_meta.json` | `400` | `37cf9ea10e9dd340f96e86ca9aaa77cedd315cbab2f03be3f0fd67e2c9e8527c` |
| `stages/stage_08.json` | `963` | `a98c2836f14b55bd08254f312aef303a4a120c6b862c7e4cf3f48753df4fc83f` |
| `stages/stage_09.json` | `461` | `cf8df393ee2ceb6946128b18e447c367ea4159f8d523f915a1459ab580bf5b1d` |
| `stages/stage_10.json` | `400` | `3984c520e801f408cfa62455e306ddbd196b974bbb997e1866362d0fb2db007c` |
| `stages/stage_11.json` | `538` | `bf5ea306f7f2e98ecc9791c5819b7128f9c8f42e344ff002478c92e89a06e982` |
| `stages/stage_12.json` | `531` | `342d6272d66fc1420b70af8a8a5de31f3cd276131c4f57f04a86df7281fd5f5e` |
| `stages/stage_13.json` | `390` | `b40ef7a3c946443b5e8595dd53b1007e32327b04b61ff1dac25f2edd13cdc95a` |
| `stages/stage_14.json` | `9172` | `00c383f77cea20ae0d7c4b1177bf0506d270de89d5cef918c91ca76a10e88473` |
| `stages/stage_15.json` | `331` | `26fe2dd9c41ac909d1d55e62de73b6a6a278d17f184f57678801375f465ebe0d` |

### 4.2 Unmanifested Bundle Files Inspected at HEAD `7d2930a` (5 Files, Raw Bytes)

| Relative Path (`name`) | Byte Length | Verified Lowercase SHA-256 (`sha256`) | Notes |
|---|---:|---|---|
| `bundle_manifest.json` | `4428` | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` | Frozen manifest self-digest (pins the 25 files above) |
| `stages/locker_screening_v2.frozen.json` | `4775` | `e990a708d82cd4dfa87014529727422d8296e0d124fe5ee4ff9e7dae8b6c3d88` | Pre-review Stage 6 snapshot (D-5 invariance verified against completed `v2.json`) |
| `m1_run_state.json` | `72096` | `349ef2a3ed0987177e80fe4c2976817e5bcf571f97a90d3a83e0d9dea60f0849` | Consolidated Stage 15 replay snapshot (`0` diffs vs `stage_01..15.json`) |
| `06-review/sign-off.md` | `1539` | `5f0fb13fddc09a0e06f6fde6125f6bf2ebb1887bf337663c5235e4b5252b6976` | **Stale** from superseded review (`OBS-01`); must be replaced after this report |
| `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md` | `8742` | `93be60c9343b463824238c7e6589ea99f601e6be0a5b7281fdaf36190956b855` | Contains `<PENDING_REFRESHED_REVIEW_SHA256>` placeholder (`OBS-01`) |

### 4.3 PR #191 Modified Non-Evidence Code & Config Files Audited at HEAD `7d2930a`

| Repository Path | Byte Length | Verified Lowercase SHA-256 |
|---|---:|---|
| `.prettierignore` | `1100` | `c5a8c95e105f056c7f5a9ed32e045b1f22e1bdf239f67051261386fe37be7beb` |
| `scripts/m1_fork/m1_lifecycle_orchestrator.mjs` | `35852` | `a6a839e660fc0649a2d79a9ef7eff2c217ccd3e012a1cd16dbeb13c870bd667b` |
| `scripts/m1_fork/m1_lifecycle_orchestrator.test.mjs` | `20535` | `aa3754efdb85d51d27c496db2ece08bd23327c6e9923ffe91b66a71ec217ad22` |
| `scripts/m1_fork/m1_negative_matrix.mjs` | `11666` | `d4785313a75ff28acd32b7b7623b70b3d8aa60ae36d089ebe4f38f58f85e3172` |
| `scripts/m1_fork/m1_evidence_verifier.mjs` | `15281` | `1e2ad12390614fa00c6fd553f721e4ff06f0a49367db9c35c5e9bbae8a0ecb38` |
| `scripts/m1_fork/cluster_guard.mjs` *(reference)* | `7006` | `226a8a58aceab33dca93bd7d39bf35362ca94e070449b313c310e9ed4481aad1` |

---

## 5. `findings` — Material Spec Deviations & Operational Observations

### 5.1 Material M1 Spec Deviations Requiring Explicit Owner Disposition (`DEV-01`..`DEV-05`)

#### `DEV-01` [CRITICAL] — Stage 14 Anchor `#[account(init)]` Pre-Emption on 5 of 11 Negative Scenarios (`S14-01`, `S14-04`, `S14-05`, `S14-06`, `S14-07`)
- **Specification reference:** `GY-M1-SPEC-001` §4 Stage 14 (requires exercising all 11 approved negative scenarios on the local fork and recording expected error, actual error, and before/after state).
- **Independent source-code verification (`programs/grave-vault/src/instructions/salvage_pool.rs`):** In `SalvagePool<'info>` (lines 136–283), Anchor evaluates account constraints sequentially BEFORE `handler()` executes:
  1. `protocol_config` (lines 139–140): checks seeds/bump only (does NOT check `emergency_paused`).
  2. `eligibility_cert` (lines 143–152): checks seeds/program/bump/Account deserialization.
  3. `pool_registry` (lines 155–162): **`#[account(init, payer = salvor, seeds = [POOL_REGISTRY_SEED, params.pool_address.as_ref()], bump)]`**.
  - Because `dreyke` (`EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS`) was already salvaged in Stage 8 (`slot 485571712`), its `pool_registry` PDA (`5k6U5Jneyzw4B8LHrZcwF4pEztu2ytSRWDfnpbbFAY2C`) already existed on-chain. Any `salvage_pool` transaction targeting `dreyke` therefore fails at constraint #3 with System Program error `0` (`AccountAlreadyInUse`) before Anchor checks accounts #4–#20 or enters `handler()`.
  - Consequently, **5 of 11 scenarios could not reach their intended on-chain guards**:
    - `S14-01` (paused salvage rejection): never reached `handler()` line 296 (`ProtocolPaused`, `7003`).
    - `S14-04` (wrong pool/mint orientation): never reached `handler()` lines 374–391 (`UnsupportedBaseToken` `7019` / `PreflightFailed` `7013`).
    - `S14-05` (insufficient LP or supply drift): never reached `handler()` line 397 (`InvalidSnapshotData`, `7018`).
    - `S14-06` (invalid Jupiter route/dependencies): **double pre-empted** — both by `pool_registry` `init` (`0`) AND by `stage_01.protocolConfig.jupiterDustThresholdLamports = u64::MAX`, which causes `removal.memecoin_received >= cfg.jupiter_dust_threshold_lamports` (line 457) to evaluate `false` and skip the entire Jupiter vetting/CPI block (lines 457–590) even on an unsalvaged pool.
    - `S14-07` (settlement CPI failure & atomic rollback): never reached Raydium withdraw CPI dispatch (lines 432–451).
  - By contrast, the other **6 of 11 scenarios** structurally exercised distinct rejection paths: `S14-02` (`eligibility_cert` constraint #2 runs before `pool_registry` `init` → Anchor `3012` `AccountNotInitialized`; note expired-cert `7002` in `handler()` line 299 is still unreachable on a salvaged pool), `S14-03` (GraveScanner `evaluate_pool_*` → `6029` `AttestationStale`, evidenced by 2-signature `10,000`-lamport fee), `S14-08` (off-chain RB-05 orchestrator gate, `txSignature: null`), `S14-09` (GraveVault `claim_lp_proceeds` bad proof → `7010` `InvalidClaimProof`), `S14-10` (GraveVault `claim_lp_proceeds` duplicate `claim_record` `init` → `0` `AccountAlreadyInUse`), and `S14-11` (GraveVault `salvage_pool` double-salvage `pool_registry` `init` → `0` `AccountAlreadyInUse`).
  - **Recording discrepancy:** `stages/stage_14.json` recorded the expected error-family names (`ProtocolPaused`, `WrongMintOrientation`, etc.) verbatim in `actualError` without recording the observed on-chain error code (`0`), causing `m1_negative_matrix.mjs` to pass 11/11. All 11 scenarios share the same `beforeStateHash == afterStateHash` (`3cc517da24b7022bdd138ecfa0a982e15e963ce3ed2ebb708c55c3e9ffdddf7a`).
- **Owner disposition required:** Explicitly waive (relying on Rust unit/fork test coverage for `7003`/`7013`/`7018`/`7019`/CPI rollback) OR require a supplemental negative-matrix run on an unsalvaged pool recording actual `observedCustomCode` values.

#### `DEV-02` [CRITICAL] — Deployed ELF & Toolchain Provenance Divergence (`agave 4.5.1` vs CI-Pinned `solana 3.0.10` / `provenance.manifest.json`)
- **Specification reference:** `GY-M1-SPEC-001` §4 Stage 1 & Stage 15 ("Deploy the approved GraveScanner and GraveVault builds to the local fork ... Verify program IDs, account owners, config bytes, and ELF/build digests"); `scripts/devnet/provenance.manifest.json`; `Anchor.toml`; `scripts/check-toolchain.sh`.
- **Independent verification:**
  - `stage_01.json` deployed locally built ELFs compiled with `agave 4.5.1` (`stage_15.toolchainSummary`: `agave 4.5.1 / anchor 1.2.2 / rust 1.91.1 / node v24.22.2 / pnpm 9.15.9`):
    - `scannerElfSha256`: `04cc634e0a35fa6ddd3e116daa51ca255eaff28200964c142e46e57b81b06118`
    - `vaultElfSha256`: `4a47c72c7c60a9d2e7c8d23f0158a25fb4d09a11e2b54f89685a7959d47bffd8`
  - Repository single source of truth `scripts/devnet/provenance.manifest.json` pins NS-3 ELFs built under `solana_cli 3.0.10` / `platform_tools 1.54` / `sbpf_arch v0` (also pinned in `Anchor.toml` `solana_version = "3.0.10"` and `scripts/check-toolchain.sh` `EXPECTED_SOLANA_MAJOR_MINOR="3.0"`):
    - `grave_scanner.so`: `e24ddc5ea3fbfe13f5732166a6a3c68d91fdc6de98b4046e05d35f4483cd6c98`
    - `grave_vault.so`: `8c71fe9d8d02c0adc8006f3616b984fc57b4a6c01f37f371b850bfd2ec033e83`
  - Neither `.so` artifact exists on disk (`target/deploy/` absent) or inside the evidence bundle, so the deployed bytes cannot be independently re-hashed or verified against commit `f06c0ac18205293c983c806e8a7e69edc5af064d`.
- **Owner disposition required:** Explicitly accept local `agave 4.5.1` ELFs for M1 local-fork evidence OR require a re-run deploying the CI-pinned `3.0.10`/`v0` NS-3 ELFs.

#### `DEV-03` [HIGH] — Stage 6 → Stage 7/8 Evidence Window Gap (`35h 44m 44s` / `689,740` Slots / 2 Epochs Without R9 Re-Verification)
- **Specification reference:** `GY-M1-SPEC-001` §4 Stage 7 ("Confirm the Stage 6 qualified locker-screening PASS ... remain[s] within the valid evidence window at submission. ... The screening result is re-verified within the certification TTL before salvage when it is not bundled into the same valid evidence window"); `GY-OPS-RB-05` R9 & §5.
- **Independent verification:**
  - Stage 6 RPC queries (`stages/stage_06_rpc.json` & `stages/locker_screening_v2.json`) executed at `slot 484881460` (`2026-12-23T07:47:01.877Z`, Epoch `1122`).
  - Stage 7 Phase 2 certification executed at `evaluatedSlot 485571200` (Epoch `1124`), with `certExpiresAt = 1798144306` (`2026-12-24T20:31:46Z`). Under default `DEFAULT_CERT_TTL_SECONDS = 3600` (`programs/grave-scanner/src/constants.rs:48`), implied issuance was `1798140706` (`2026-12-24T19:31:46Z`), which aligns within 1 second of the `186.57 ms/slot` validator timeline (`3,175` slots after `continuity.jsonl`'s final entry at `2026-12-24T19:21:54.460Z`).
  - Elapsed gap from Stage 6 screening to Stage 7 certification: **`128,684.123s` (`35h 44m 44s`)**, **`689,740` slots**, and **2 epochs** (`1122 → 1124`), with Stage 8 salvage at `slot 485571712` (`512` slots after Stage 7).
  - No R9 re-verification screening artifact was produced within the 1-hour cert TTL, yet `stage_07.json` records `screeningWithinEvidenceWindow: true`.
  - **Context/mitigation:** On the isolated local fork validator, no external actors existed to create a lock between slots `484881460` and `485571712`, and `stage_08_snapshot.json` records a fresh UNCX RPC check at `slot 485571708` (`records_seen: 0`, `total_locked: 0`); however, Streamflow R3 and generic SPL custody R4 were not re-evidenced inside the TTL.
- **Owner disposition required:** Explicitly waive the R9 re-verification window gap for the isolated local fork OR require a fresh R9 screening cycle inside the cert TTL.

#### `DEV-04` [HIGH] — Stage 6 Sealed `reviewer_attestation` Transcription Errata (4 Discrepancies vs Durable Report)
- **Specification reference:** `GY-D5-AGENT-REVIEW-001` §5 & §6.3 (`reviewer_attestation` summarizes the durable attestation record `stages/stage_06_independent_review_report.md`).
- **Independent parity verification:** Comparing `stages/locker_screening_v2.json` (`reviewer_attestation`) against `stages/stage_06_independent_review_report.md` revealed **4 transcription discrepancies**:
  1. **`review_scope` erroneous slot:** `locker_screening_v2.json` states `"live RPC queries accepted on recorded slot 484761539 evidence alone"`, whereas the actual Stage 6 RPC query slot across `stage_06_rpc.json`, `locker_screening_v2.json` (`rpc.response_slots`), `stage_06.json`, and `stage_06_independent_review_report.md` is **`484881460`** (slot `484761539` appears nowhere else in the bundle).
  2. **`reviewed_at`:** `2026-12-23T07:53:45Z` in JSON vs `2026-12-23T07:51:02Z` in report (`163s` delta).
  3. **`agent_identity`:** `antigravity-independent-stage6-reviewer` in JSON vs `antigravity-independent-review-subagent` in report.
  4. **`review_procedure.name`:** `GY-OPS-RB-05 R8 Independent Agent Review Procedure` in JSON vs `GY-OPS-RB-05 R8 Independent Review Procedure` in report.
  - All cryptographic bindings (`evidence_bundle_digest_sha256`, `attestation_record_digest_sha256`, `manifest_sha256`, D-5 frozen-form invariance, `review_procedure.digest_sha256`, `reviewer_invocation_identity`, `verdict`, and verbatim `integrity_limits_note`) match exactly. Because `locker_screening_v2.json` is SHA-256-sealed in `bundle_manifest.json`, `stage_06.json`, and `stage_07.json`, leaving it unmutated preserves manifest integrity.
- **Owner disposition required:** Explicitly acknowledge these 4 sealed Stage 6 transcription errata in the acceptance record.

#### `DEV-05` [HIGH] — Jupiter v6 Swap Leg Disabled (`u64::MAX` Dust Threshold) & No Live Rehearsal Artifact Retained
- **Specification reference:** `GY-M1-SPEC-001` §1.1 ("Before lifecycle execution, validate quote construction, program availability, account dependencies, transaction simulation, and a successful fork-only swap") and §7 item 7.
- **Independent verification:**
  - `stage_01.json` configures `protocolConfig.jupiterDustThresholdLamports = "18446744073709551615"` (`u64::MAX`), overriding `DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS = 666_666` (`programs/grave-vault/src/constants.rs:50`).
  - Per `salvage_pool.rs:457` (`if removal.memecoin_received >= cfg.jupiter_dust_threshold_lamports`), this intentionally skipped the Jupiter v6 CPI swap leg during Stage 8 salvage, retaining all `58,152,133,858,279` raw memecoin units as dust for Stage 13 `sweep_dust` (D6).
  - Although `fixture_manifest.json` includes `programs/jupiter_v6.so` (`JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4`) and `scripts/m1_fork/jupiter_rehearsal.mjs` passes its 5 offline unit tests, **no live `jupiter_rehearsal.mjs` execution/simulation output artifact is retained in `evidence/m1/M1-RUN-2026-12-23-06/`**.
- **Owner disposition required:** Explicitly waive live Jupiter v6 swap-leg execution for Run 06 (accepting D6 `sweep_dust` exercise + unit-tested rehearsal harness) OR require a live fork-only `jupiter_rehearsal.mjs --execute` artifact.

---

### 5.2 Operational, Recording, Hygiene & Tooling Observations (`OBS-01`..`OBS-08`)

- **`OBS-01` [MEDIUM — Pre-Merge Action Required] Stale `06-review/sign-off.md` & Pending Placeholder in `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md`:**
  At HEAD `7d2930a`, `06-review/sign-off.md` still reflects an earlier superseded review (`conv:492c2b4882213c8cb82b7cb248b4acfb`, unconditional `PASS`), points to deleted non-canonical path `06-review/final_independent_review_report.md`, and contains an internal runtime-harness identifier prefix on the producer invocation ID. Likewise, `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md` line 30 holds `<PENDING_REFRESHED_REVIEW_SHA256>` (and line 17 cites `all 31 files`, matching the count once `06-review/independent-review-report.md` is added to the 30 existing files). After committing this report to `06-review/independent-review-report.md`, regenerate `06-review/sign-off.md` as the terminal §6.1 step 8 record with the exact detached SHA-256 of this report, clean producer ID `conv:2b10f3f6-4b38-405c-a867-2e91330b001c`, reviewer ID `conv:93d94eafe8adaf9b52878855f45742b1`, and matching `PASS_WITH_OWNER_WAIVERS_REQUIRED` (`CONDITIONAL_PASS`) verdict, and populate the template's SHA-256 placeholder.
- **`OBS-02` [MEDIUM] `stage_04.evaluatedUnixTs` Predates Validator Boot by `2h 37m 39s`:**
  `stage_04.evaluatedUnixTs = 1797980000` (`2026-12-22T22:53:20Z`, an exact multiple of `10,000`) is `9,459s` earlier than the first `continuity.jsonl` entry (`2026-12-23T01:30:59.000Z`, `slot 484760513`). In contrast, Stage 7's implied timestamp (`1798140706` = `2026-12-24T19:31:46Z`) matches the validator clock to within 1 second. Because genuine `lastSwapUnixTs = 1718388903` (`2024-06-14T18:15:03Z`) yields `79,591,097s` (~921.2 days, >10x the `7,776,000s` C1 threshold) even at the rounded value, C1 eligibility is unaffected, but `stage_04.evaluatedUnixTs` was evidently recorded as an approximate rounded value rather than the exact on-chain `Clock::unix_timestamp`.
- **`OBS-03` [MEDIUM] Retained Raw Evidence & Governance Register Completeness Gaps (`GY-M1-SPEC-001` §4/§15 & `GY-M1-OWNER-DECISIONS-001` §5.3/§7):**
  The bundle omits: (a) raw 168-byte C2 (`ORACLE-001`) and 112-byte C1 (`ORACLE-002`) Ed25519 oracle message/signature bytes and archived source swap payloads; (b) a separate `OWN-14` custodian/rotation/funded-payer ceremony record (`key_custody_pubkeys.json` records pubkeys and genesis LP ATAs only); (c) a standalone `D-04-C` per-pool acquisition & restitution register (Run 06 initialized Salvor and Claimer LP ATAs directly at fork genesis rather than via OTC acquisition); and (d) an independent second RPC endpoint log for Stage 8 `P2` snapshot revalidation (`stage_08.json` records `independentRevalidationPassed: true` against the single local-fork endpoint `http://127.0.0.1:8899`).
- **`OBS-04` [LOW] `protocol_treasury` Pre-Seed Rent Requirement (`890,880` lamports):**
  Because `20%` of `74,423` lamports (`14,885` lamports) is below Solana's 0-byte rent-exempt minimum (`890,880` lamports), governance pre-seeded `protocol_treasury` (`62PtDEQWpyi9rHSyAu43FLny19AJL9A9fSzqrYkYchAN`, bump `255`) via `3baFYjCn...` before `salvage_pool`. Production bootstrap runbooks should explicitly pre-fund `protocol_treasury` with rent-exempt minimum before first salvage.
- **`OBS-05` [LOW] Consolidated `m1_run_state.json` Replay & Unmanifested Frozen File:**
  All 15 `stageTimestamps` in unmanifested `m1_run_state.json` occur within `1 ms` (`2026-12-24T19:36:09.830Z`–`.831Z`), showing it was generated by replaying `stage_01..15.json` at Stage 15 completion (`0` data diffs vs stage files) rather than saved live per stage.
- **`OBS-06` [LOW] Stage 15 `localeCompare` Ordering Sensitivity (`m1_evidence_verifier.mjs:379`):**
  Sorting the 24 pre-Stage-15 file paths with `a.localeCompare(b)` orders `stages/stage_06_*.json` before `stages/stage_06.json` and `stages/stage_08_alt_meta.json` before `stages/stage_08.json`, producing `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` (verified identical under `LC_ALL=C` and `LC_ALL=en_US.UTF-8` in Node ICU). Strict ASCII/UTF-8 byte order (`'.'` `0x2E` < `'_'` `0x5F`) produces `bc7e35325d9bd81ede4f8aa5afe39d16cdef0869660dc5309a6386160fffbf32`. Future v2 manifest schemas should standardize on locale-invariant UTF-8 byte sorting (matching `GY-D5-AGENT-REVIEW-001` §6.2).
- **`OBS-07` [LOW] Sealed Stage 6 Report Hygiene & Minor PR #191 Hardening Notes:**
  Sealed `stages/stage_06_independent_review_report.md` (line 14) retains an internal runtime-harness identifier prefix on the producer invocation ID (kept unmutated to preserve its SHA-256 `5b093419...`). In the PR #191 code diff: (a) `m1_lifecycle_orchestrator.mjs` Stage 1 share-BPS enforcement is conditional on at least one BPS key being defined (for backwards compatibility with existing fixtures); (b) `m1_evidence_verifier.mjs` step `3b` verifies cross-file hashes only when the referenced artifact is present in `files[]` (all 3 are present and verified in Run 06), and step `3c` scans for `SECRET_PATTERNS` only (not retired program IDs or internal identifier strings); (c) `m1_negative_matrix.mjs` validates optional `observedCustomCode`/`observedErrorMessage` syntax when present, without requiring them or enforcing consistency with `expectedErrorFamily`.
- **`OBS-08` [INFO] Local Validator Slot Pacing (`186.57 ms/slot`):**
  Across all 169 `continuity.jsonl` entries (`41.85 hours`, `150,655.460s`, `807,512` slots), slot time remained tightly steady in `[186.459, 186.779] ms/slot` (~2.14x faster than Mainnet-Beta's ~400 ms/slot target), consistent with standard single-node `solana-test-validator` PoH execution with zero clock-acceleration flags (`slotsInEpoch = 432,000`, zero restarts, `clockAccelerated = false`).

---

## 6. PR #191 Code & Configuration Diff Audit (`git diff main..HEAD -- . ':!evidence/'`)

| File | Diff Summary | Independent Verification Verdict |
|---|---|---|
| `.prettierignore` (`+6`) | Excludes `evidence/**/*.json` and `evidence/**/*.jsonl` only (`*.md` already excluded), protecting SHA-256-sealed evidence artifacts from formatting drift. | **PASS** — narrowly scoped; `npx prettier --check .` passes. |
| `scripts/m1_fork/m1_lifecycle_orchestrator.mjs` (`+47/-3`) | Adds `SALVOR_SHARE_BPS = 4_000n` & `LP_HOLDER_SHARE_BPS = 4_000n`; validates Stage 1 `4000/4000/2000` bps when provided; replaces loose Stage 9 ceiling check with exact normative D7 `split_proceeds` floor-remainder math (`salvage_pool.rs:821–841`), rejecting even 1-lamport protocol overpayment skims and skewed salvor/LP splits while accepting legitimate `+1`/`+2` rounding remainders (`74423 → 29769/29769/14885`, `9999 → 3999/3999/2001`, `1 → 0/0/1`). | **PASS** — mathematically exact match to `salvage_pool.rs::split_proceeds` (`OBS-07` minor note on optional Stage 1 keys). |
| `scripts/m1_fork/m1_negative_matrix.mjs` (`+31`) | Validates and preserves optional `observedCustomCode` (non-negative safe integer or `null`) and `observedErrorMessage` (non-empty trimmed string or `null`). | **PASS** — cleanly typed and backwards-compatible (`OBS-07` note: optional only; does not prevent error-family masking unless populated and checked). |
| `scripts/m1_fork/m1_evidence_verifier.mjs` (`+57/-2`) | Adds step `3b` cross-file SHA-256 verification (`fixture_manifest.json`, `locker_screening_v2.json`, `stage_08_snapshot.json`) and step `3c` recursive directory secret scan covering unmanifested companion files (`06-review/*`, `07-owner-acceptance/*`, `m1_run_state.json`, `locker_screening_v2.frozen.json`). | **PASS** — closes two genuine verification gaps (`OBS-06`, `OBS-07` non-blocking notes). |
| `scripts/m1_fork/m1_lifecycle_orchestrator.test.mjs` (`+137/-1`) | Adds regression coverage for Stage 1 non-40/40/20 rejection, Stage 9 D7 floor-remainder acceptance / 1-lamport skim rejection / skewed-split rejection, Stage 14 custom code preservation & invalid code rejection, unmanifested companion file secret-leak rejection, and cross-file snapshot hash mismatch rejection. | **PASS** — `16/16` tests pass under `node --test scripts/m1_fork/*.test.mjs`. |

---

## 7. Stage-by-Stage Independent Verification Matrix (Stages 1–15 & Acceptance Template)

| Stage / Area | Independent Status | Re-Derived Evidence & Discrepancies |
|---|---|---|
| **Stage 1** — Fork deployment & config | **CONDITIONAL (`DEV-02`, `DEV-05`)** | Active NS-3 program IDs match `declare_id!` in `lib.rs` (`EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`, `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya`); `scannerConfigPda` (`5PK9pz4FcmiWGG3h81WquD2QpwuEj2GeAXxLGGMJkKKe`, bump `255`) and `vaultConfigPda` (`5aocH2UAFixQneb5LzoNf2m3b92AUc9zFP6oWEh6Vnda`, bump `255`) re-derived exact; `fixture_manifest.json` SHA-256 (`cdc694c1...`) matches `stage_01.fixtureManifestSha256`; C1–C6 thresholds and `4000/4000/2000` bps match `GY-M1-SPEC-001` §2.1–2.2. **Deviations:** `agave 4.5.1` ELFs diverge from `provenance.manifest.json` (`DEV-02`); `jupiterDustThresholdLamports = u64::MAX` disables swap leg (`DEV-05`). |
| **Stage 2** — Oracle setup | **PASS** *(records only)* | All 6 role keys in `key_custody_pubkeys.json` (`deploy`, `governance`, `c1_indexer`, `c2_oracle`, `salvor`, `claimer`) are distinct, verified on-curve Ed25519 EOAs, and match `stage_02.json`. Raw `OWN-14` ceremony details not retained (`OBS-03`). |
| **Stage 3** — Launch-price attestation | **PASS** *(math/PDA verified; raw attestation not retained)* | `ORACLE-001`, `pythDependency: false`, `syntheticBaseline: false`; `launchPricePda` (`3sU8jBmtisCKwKUTqhdqJf6Rjhzvo5xeA99UJuWDi1Qb`, bump `255`) re-derived exact; Q64.64 collapse `floor((19175933758127 - 23695718242) * 10000 / 19175933758127) = 9987 bps` (`99.876430% >= 9900 bps`); `firstSwapSlot 253294157 < forkSlot 484760513` (`2024-03-10T12:11:04Z`). Raw 168B Ed25519 bytes not retained (`OBS-03`). |
| **Stage 4** — Phase 1 evaluation | **PASS** *(`OBS-02`, `OBS-03`)* | `c1Source = "grave-indexer"`; `eligibilityAnchorPda` (`Guien2PpBzfnAWyywaPSJVEChT5UdfGbg9CyKG3LTFM4`, bump `255`) re-derived exact; `1797980000 - 1718388903 = 79591097s` (`921.19 days >= 90 days`). Note `evaluatedUnixTs` (`2026-12-22T22:53:20Z`) predates validator boot by `2h 37m 39s` (`OBS-02`); raw 112B C1 bytes not retained (`OBS-03`). |
| **Stage 5** — Two epoch transitions | **PASS** *(`OBS-08`)* | `continuity.jsonl` (`169` entries) equals `stage_05.epochObservations` exactly; strictly monotonic timestamps (`2026-12-23T01:30:59.000Z` → `2026-12-24T19:21:54.460Z`, `41.85h`), strictly monotonic slots (`484760513` → `485568025`, `+807,512` slots, `186.46–186.78 ms/slot`), `epoch * 432000 + slotIndex == slot` on every entry, `clockAccelerated: false`, two real transitions (`1122→1123` at index `78`, `1123→1124` at index `168`), zero restarts. |
| **Stage 6** — Locker screening & review | **CONDITIONAL (`DEV-04`, `OBS-07`)** | Full `gy.locker-screening.v2` schema compliance (`0` errors); dual Python+Node RFC 8785 JCS verified for frozen form (`3902 B`, `317b195b...`), D-5 frozen invariance, frozen `manifest_sha256` (`9f536ff8...`), completed `manifest_sha256` (`5269cfce...`), §6.2 bundle digest (`9a20c55f...`), and §6.3 report digest (`5b093419...`); `GY-OPS-RB-05.md` (`da6da326...`) and `locker-inventory.json` (`38f0ab86...`) verified exact; UNCX marker PDA (`3RsUV5WNGJWSCJDu7mdbKrRxLMK5hdKq9bvhhG5wPTPN`, bump `255`), UNCX & Streamflow v1.1.0 filters, raw hashes (`sha256("null")`, `sha256("[]")`), 3 on-curve EOA owners & derived ATAs (`D5SEmx...` bump `254`, `9VXAag...` bump `255`, `Fmo5XU...` bump `254`), D-01 orientation (`pc_mint == WSOL`), and `preflight_snapshot.json` SHA-256 & Merkle root verified exact. **Deviation:** 4 transcription errata in sealed `reviewer_attestation` vs Stage 6 report (`DEV-04`). |
| **Stage 7** — Phase 2 certification | **CONDITIONAL (`DEV-03`)** | `eligibilityCertPda` (`6ghuwixYmwkymCncL3WFQqYEAM58G6s58N6doDtQMM1p`, bump `255`) re-derived exact; `criteriaBitmap = 63` (`0b111111`); `evaluatedEpoch = 1124` (`1124 - 1122 = 2 >= 2`); SlotHashes lag `485571200 - 485571197 = 3 <= 512`; references exact Stage 6 artifact SHA-256 (`8440dc11...`). **Deviation:** `35h 44m 44s` / `689,740`-slot gap since Stage 6 without R9 re-verification (`DEV-03`). |
| **Stage 8** — Snapshot & authorized salvage | **CONDITIONAL (`DEV-05`, `OBS-03`, `OBS-04`)** | `producer = "grave-snapshotter"`; `stage_08_snapshot.json` raw SHA-256 (`cd8992b6...`) matches `stage_08.artifactSha256`; both leaves (`195463eb...`, `e3afcd5d...`), sorted-pair root (`3e29ac6e...`), proofs, supply (`2,763,615,820 = 2,072,711,865 + 690,903,955`), `sink_exclusions_total = 0`, and `total_locked = 0` re-derived exact; snapshot-to-salvage gap `4` slots (`485571708 → 485571712`); Salvor watchlist (`FeeLuSePGW7cjh5Fq49GkH65yY13VKrYk6MPLvMQPaVj`) recorded. **Deviation/Notes:** Jupiter swap leg bypassed (`DEV-05`), no second RPC revalidation artifact (`OBS-03`), treasury pre-seeded with `890,880` lamports (`OBS-04`). |
| **Stage 9** — 40/40/20 reconciliation | **PASS** | Exact D7 `split_proceeds(74423, 4000, 4000)`: `salvor = 29,769`, `lpHolder = 29,769`, `protocol = 14,885` (`29769 + 29769 + 14885 = 74423`; exact 20% floor `14,884` + `1` lamport remainder); `lpHolderPoolBalanceLamports = 920,649 = 890,880 rent + 29,769 proceeds`; `salvageReceiptPda` (`7Wec24oB4gkoXNZqBxnGzP7duRfuqLv5HENa6hHf2pVU`, bump `254`) and `poolRegistryPda` (`5k6U5Jneyzw4B8LHrZcwF4pEztu2ytSRWDfnpbbFAY2C`, bump `253`) re-derived exact; P2 Salvor no-claim stranded leaf (`22,326` lamports) verified recorded and unredistributed. |
| **Stage 10** — Immutable artifact verification | **PASS** | `artifactSha256 == consoleArtifactSha256 == stage_08.artifactSha256` (`cd8992b6...`); `reDerivedMerkleRoot == onChainPoolRegistryRoot == stage_08.submittedRoot` (`3e29ac6e...`); `regenerated: false`. |
| **Stage 11** — Legitimate LP-holder claim | **PASS** | Non-Salvor claimant `CyR67KTrmkUj3Qx8gb58ZE9JpCX3ZGAfNv8BAtWLtUYW` (`690,903,955` LP = 25% of supply); `claimRecordPda` (`GFNQF6ga2cVAWByehuxfLHRxxcCnqHZy6UTpU1oGzCP9`, bump `255`) re-derived exact; exact pro-rata floor `floor(29769 * 690903955 / 2763615820) = 7,442` lamports matches `claimLamports` and `expectedFloorLamports`; claims-under-pause verified (`pauseSignature` + `claimSignature`). |
| **Stage 12** — Duplicate claim rejection | **PASS** | Same claimant `CyR67KTrmkUj3Qx8gb58ZE9JpCX3ZGAfNv8BAtWLtUYW`; rejected with `AccountAlreadyInUse` (`ClaimRecord` `init` defense), `additionalPayoutLamports = "0"`, `beforeStateHash == afterStateHash` (`cfc25b1d...`). |
| **Stage 13** — Dust accounting & `sweep_dust` | **PASS** | `dustMemecoinLamports = "58152133858279"`; LP bucket untouched at `913,207` lamports (`920,649 - 7,442` post-claim exact); `protocolTreasuryAta` (`AhUMqhaytUMp1HBexDMxuiugQNAuEzAAWcexoobiCnxG`, bump `255`) re-derived exact as SPL ATA of `protocol_treasury` PDA (`62PtDEQWpyi9rHSyAu43FLny19AJL9A9fSzqrYkYchAN`) for `coinMint` (`6CAtDdqiY8QmB7NBneT9fNoG2mYQPWrAhTo6A5X1Gxws`); `vaultAtaClosed: true`, `receiptRecordedSweep: true`. |
| **Stage 14** — 11-scenario negative matrix | **CONDITIONAL (`DEV-01`)** | 11/11 scenarios pass schema/zero-movement checks (`m1_negative_matrix.mjs`), but 5/11 (`S14-01`, `S14-04`, `S14-05`, `S14-06`, `S14-07`) were pre-empted on-chain by Anchor `pool_registry` `init` (`0` / `AccountAlreadyInUse`) and `S14-06` was also pre-empted by `u64::MAX` dust threshold (`DEV-01`). |
| **Stage 15** — Evidence retention & acceptance template | **PASS** *(`OBS-01`, `OBS-06`)* | Unambiguously labeled `local-mainnet-fork` (`liveMainnetMutation: false`, `ownerAcceptanceRequired: true`); `sourceCommitSha = "f06c0ac"`; canonical pre-Stage-15 digest (`0b813087...`) matches `m1_evidence_verifier.mjs`; `07-owner-acceptance/M1_ACCEPTANCE_RECORD_TEMPLATE.md` accurately reproduces all 7 `GY-M1-SPEC-001` §8 non-claims, all 6 §9 open items, and all 5 material deviations (`DEV-01`..`DEV-05`), pending replacement of `<PENDING_REFRESHED_REVIEW_SHA256>` and regeneration of `06-review/sign-off.md` (`OBS-01`). |

---

## 8. Mandatory Integrity Limits (`GY-D5-AGENT-REVIEW-001` §5.1 — Verbatim)

> Digests in this attestation are integrity references only: they detect record tampering but do not authenticate the reviewer's identity or independence and are not cryptographic signatures. This attestation is not a human signature. Owner approval is a separate, owner-only act and is not granted by this verdict.
