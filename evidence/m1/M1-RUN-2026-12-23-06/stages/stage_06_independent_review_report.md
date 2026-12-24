# Independent Agent Review Report — Stage 6 Locker Screening (`M1-RUN-2026-12-23-06`)

## 1. Reviewer Metadata & Invocation Identity

| Field | Value |
|---|---|
| **Policy Authority** | `GY-D5-AGENT-REVIEW-001` (revision 2), `GY-OPS-RB-05` v1.1.0 (R8), `GY-M1-SPEC-001` v1.0.1 (Stage 6) |
| **Run ID** | `M1-RUN-2026-12-23-06` |
| **Target Pool** | `EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS` (Raydium AMM V4 `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`, LP mint `DPYCSBmFzHgkVKKCDU3KZvkWpPzctWEajiKCPzUC3sNY`, cluster `local_mainnet_fork`) |
| **`reviewer_kind`** | `independent-agent` |
| **`reviewed_at`** | `2026-12-23T07:51:02Z` |
| **`agent_identity`** | `antigravity-independent-review-subagent` |
| **`agent_model_version`** | `antigravity-research-subagent/read-only-fresh-context` |
| **`reviewer_invocation_identity`** | `conv:395498c15912f489f2ce604ccf7420cb` (fresh-context, read-only invocation distinct from producer/operator invocation `v1/default/jetski_remote_agents_3p_devbox/2b10f3f6-4b38-405c-a867-2e91330b001c`) |
| **Repository Reviewed** | `GraveYield/graveyield-protocol` @ HEAD `f06c0ac18205293c983c806e8a7e69edc5af064d` (clean working tree) |
| **Review Access Posture** | Strictly read-only; zero files created, modified, or deleted; zero operational actions or RPC mutations executed |

## 2. Review Procedure

| Field | Value |
|---|---|
| **`review_procedure.name`** | `GY-OPS-RB-05 R8 Independent Review Procedure` |
| **`review_procedure.version`** | `1.1.0` |
| **`review_procedure.digest_sha256`** | `da6da326e4c923ca5a4565b4df60b814a6bfa6f0ee5438bde6161b9d90b5783f` (`docs/ops/GY-OPS-RB-05.md`) |
| **Locker Inventory Applied** | `docs/ops/locker-inventory.json` v1.1.0 — SHA-256 `38f0ab862019aa6b99b4d0d391974f8fc5d8fea0758d0f0ad0230bef3f21ee01` |

## 3. Review Scope

- **Independently re-derived and verified from read-only retained bytes:**
  1. Strict JSON parsing (duplicate-key rejection at all nesting levels) and secret-hygiene scanning across all 11 retained files in `m1_run_06_live_evidence/`.
  2. Full Draft 2020-12 schema conformance of `stages/locker_screening_v2.frozen.json` against `docs/ops/locker-screening-v2.schema.json` (both in pre-review frozen state with `reviewer_attestation: null` and with a complete `independent-agent` attestation).
  3. Exact filter-set equivalence of `per_locker_queries[]` against `docs/ops/locker-inventory.json` v1.1.0 (`query_authoritative: true` entries only) and raw-response digest verification (`sha256("[]")`).
  4. Independent Ed25519/PDA re-derivation of `uncx_check.marker_pda` (`["global_lp_tracker", amm_id]`) and raw-response digest verification (`sha256("null")`).
  5. Token-program coverage checks (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`, `token2022_extensions: null`, 0 Token-2022 accounts), Ed25519 curve membership checks (`is_on_curve`) for all `generic_custody.owners[]`, SPL Associated Token Account PDA re-derivation, and LP balance sum reconciliation against repinned supply `2,763,615,820`.
  6. D-01 pool mint orientation (`pc_mint == WSOL`, `coin_mint == 6CAtDdqiY8QmB7NBneT9fNoG2mYQPWrAhTo6A5X1Gxws`) across `fixture_manifest.json` (with raw SHA-256 cross-check against `stage_01.fixtureManifestSha256`), `stage_06_rpc.json` (`d01AmmInfo`), `stage_03.json`, and `stage_04.json`.
  7. Raw SHA-256 verification of `preflight_snapshot.json` against `snapshotter_cross_check.output_sha256` and `stage_06_rpc.preflightSnapshotSha256`, plus full leaf hash (`SHA256(pubkey || lp_balance_le_u64)`), sorted-pair SHA-256 Merkle root, and per-leaf Merkle proof re-derivation.
  8. Dual-implementation (Python + Node.js) RFC 8785 JCS canonicalization and SHA-256 verification of the frozen screening form (`manifest_sha256` and `reviewer_attestation` excluded), strict R7 `manifest_sha256` (`manifest_sha256` excluded only), permitted bundle path (`03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json`), `evidence_bundle_digest_sha256`, `GY-OPS-RB-05.md` SHA-256, and `locker-inventory.json` SHA-256.
  9. Cross-stage consistency across `stage_01.json`–`stage_04.json`, `key_custody_pubkeys.json`, and `m1_run_state.json`: NS-3 program IDs, C1–C6 thresholds and 40/40/20 split, 6 distinct on-curve role pubkeys, C1 inactivity arithmetic, C2 Q64.64 price-collapse arithmetic, monotonic slot ordering, and all 4 GraveScanner/GraveVault PDA re-derivations.
- **Accepted on retained records alone:** live local-fork validator execution, RPC query results at slot `484881460`, preflight snapshotter RPC run at slot `484760558`, Stage 1–4 transaction confirmations and ELF build hashes, and prior owner ratification of `docs/ops/locker-inventory.json` v1.1.0.

## 4. Frozen Evidence Bundle Digest & Per-Artifact Digests

### 4.1 Frozen Pre-Review Evidence Bundle Digest (`GY-D5-AGENT-REVIEW-001` §6.2)

- **`evidence_bundle_digest_sha256`:** `9a20c55f56140ef7f92a32051bf49d377679a0cf859f0eef6fe47f5615f2eb7a`
- **Canonical RFC 8785 Preimage (verified independently in Python and Node.js):**
  `{"file_count":1,"files":[{"byte_length":3902,"path":"03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json","sha256":"317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28"}],"schema":"graveyield.d5-evidence-bundle-digest.v1"}`
- **Path-set compliance:** `03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json` matches the fail-closed permitted path specification of `GY-D5-AGENT-REVIEW-001` §6.2 and `scripts/validate-locker-docs-schemas.py`.

### 4.2 Frozen Bundle Member (`evidence_artifact_digests[]` — Frozen Form)

| `name` | `sha256` | Byte Length | Basis |
|---|---|---|---|
| `03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json` | `317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28` | `3902` | Frozen-form RFC 8785 JCS (`manifest_sha256` and `reviewer_attestation` excluded per §6.2 rule 4) |

### 4.3 Supporting Retained Evidence & Governing Documents Reviewed (Raw Bytes)

| `name` | `sha256` | Byte Length |
|---|---|---|
| `stages/locker_screening_v2.frozen.json` (raw file bytes) | `e990a708d82cd4dfa87014529727422d8296e0d124fe5ee4ff9e7dae8b6c3d88` | `4775` |
| `stages/stage_06_freeze_meta.json` | `ea65c4313a6f8c9acd3fede28b59256e37fa1e96ca6a995146348379f9b57eed` | `547` |
| `stages/stage_06_rpc.json` | `8a3f121d3f7a8c4df8d1a2b1762918b7637c777a745068fe3c5cce3ef74de262` | `1406` |
| `stages/fixture_manifest.json` | `cdc694c15e514ad6a1d07a8674aa5e12aa185b0a94b4d7506146fdd2b6c07304` | `4910` |
| `stages/preflight_snapshot.json` | `0316676db2795d69bb738bf12e9e783864605a0a22a3d6a518f77da959893a0e` | `1560` |
| `stages/stage_01.json` | `7a4a08b944563080f383b3bcac3918d34837188ba41291e74bd67ce8dadb4523` | `1495` |
| `stages/stage_02.json` | `398cf228d690d02a3728efeac0ee6dd87e6c2fa7f52fe62174aa4d0976c5d52d` | `522` |
| `stages/stage_03.json` | `6e653bf1537268c7b3966f8f0f9f49c343d737d40f7760b6fe6d1cb441ff64e7` | `975` |
| `stages/stage_04.json` | `a88e8384aa6fb28145bfe0c441f9ed5ac883e7b527bc8da36b2f5cc1b8e78074` | `657` |
| `key_custody_pubkeys.json` | `9139060e01fb731f5b918fc01023cf2697e168afac2c70e43831d2d34b74127b` | `882` |
| `m1_run_state.json` | `d62b87e6f073e97f69053ca213b35ea57ca5855d26f10c98d8220c43bbae1bd9` | `4682` |
| `docs/ops/GY-OPS-RB-05.md` (v1.1.0) | `da6da326e4c923ca5a4565b4df60b814a6bfa6f0ee5438bde6161b9d90b5783f` | `19075` |
| `docs/ops/locker-inventory.json` (v1.1.0) | `38f0ab862019aa6b99b4d0d391974f8fc5d8fea0758d0f0ad0230bef3f21ee01` | `7632` |

## 5. Gate-by-Gate Independent Verification Findings

| Gate | Requirement | Status | Re-Derived Evidence & Verification Summary |
|---|---|---|---|
| **G1** | Strict JSON parsing & secret-hygiene scan across all 11 files in `m1_run_06_live_evidence/` | **PASS** | All 11 JSON files parsed cleanly with recursive duplicate-member key rejection (`0` duplicate keys). Regex scan for 64-byte key arrays, PEM blocks, API-key/token query parameters, credentialed RPC URLs, GitHub PATs, Bearer tokens, and mnemonic/private-key markers returned `0` hits. Only local loopback `http://127.0.0.1:8899` appears (no secrets). |
| **G2** | `locker_screening_v2.frozen.json` vs `locker-screening-v2.schema.json` | **PASS** | Exhaustive Draft 2020-12 schema validation against `docs/ops/locker-screening-v2.schema.json` yielded **only** the expected pre-review error on `reviewer_attestation: null` under the `QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY` conditional. Populating a complete `independent-agent` attestation produces `0` schema errors. `limitations_acknowledgement`, `disqualifying_evidence: null`, `cluster: "local_mainnet_fork"`, and `retention_date: "2028-12-23T00:00:00Z"` all conform. |
| **G3** | RB-05 R1/R3: `per_locker_queries[].filters` vs `locker-inventory.json` v1.1.0 & `raw_response_sha256` | **PASS** | Inventory version (`1.1.0`) and SHA-256 (`38f0ab862019aa6b99b4d0d391974f8fc5d8fea0758d0f0ad0230bef3f21ee01`) match `docs/ops/locker-inventory.json`. Both `query_authoritative: true` programs are queried with exact filters: (1) UNCX `GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo`: `dataSize: 146`, `memcmp(offset=41, bytes=DPYCSBmFzHgkVKKCDU3KZvkWpPzctWEajiKCPzUC3sNY)`; (2) Streamflow `strmRqUCoQUgGUan5YhzUZa6KqdzwX5L6FpUxfmKg5m`: `dataSize: 1104`, `memcmp(offset=177, bytes=DPYCSBmFzHgkVKKCDU3KZvkWpPzctWEajiKCPzUC3sNY)`. Candidate-unverified entries (Team Finance, PinkSale) are properly unqueried. Both `raw_response_sha256` values equal `sha256("[]") = 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945` and match `stage_06_rpc.json` (`uncxCount=0`, `sfCount=0`). |
| **G4** | RB-05 R2: `uncx_check.marker_pda` re-derivation, `marker_present`, and `raw_response_sha256` | **PASS** | Independently re-derived `find_program_address([b"global_lp_tracker", EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS], GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo)` → `3RsUV5WNGJWSCJDu7mdbKrRxLMK5hdKq9bvhhG5wPTPN` (bump `255`), exact match. `marker_present: false` matches `stage_06_rpc.uncxMarkerNull: true`. `raw_response_sha256` equals `sha256("null") = 74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b` (matches `stage_06_rpc.uncxMarkerRawSha256`). |
| **G5** | RB-05 R4: `token_program_coverage` & `generic_custody.owners` (EOAs, ATAs, supply sum) | **PASS** | `pool.token_program == token_program_coverage.mint_program == stage_06_rpc.lpMintOwner == TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`; `token2022_extensions: null`; cross-program Token-2022 query returned `0` accounts. All 3 owners in `generic_custody.owners[]` are verified on the Ed25519 curve (`on_curve=true`, EOAs; `0` PDAs, `0` unknown custodians, `0` locker programs): (1) Salvor `FeeLuSePGW7cjh5Fq49GkH65yY13VKrYk6MPLvMQPaVj` → derived ATA `D5SEmxBffMrg3zXeJZW32US4SwBh2nsc16Z7D6S7BqpL` (bump `254`, `2,072,711,865` LP, P2 stranded no-claim); (2) Claimer `CyR67KTrmkUj3Qx8gb58ZE9JpCX3ZGAfNv8BAtWLtUYW` → derived ATA `9VXAagdESJ3bqrSGx1kEQ8NYeTiAq9GzUS1UVREq9FMc` (bump `255`, `690,903,955` LP); (3) Mainnet-Beta reference owner `6G4qN4axo9cNc4jnbZveByRUMPRFTECjcv9EaGopbnkq` → derived ATA `Fmo5XUo9BQMD3JAkmKgNgX7ycu3daGkGJnyKotv96Xd7` (bump `254`). Local-fork balance sum `2,072,711,865 + 690,903,955 = 2,763,615,820 == repinnedSupply` (`key_custody_pubkeys.json` & `preflight_snapshot.json`). |
| **G6** | D-01 pool mint orientation & `fixture_manifest.json` SHA-256 | **PASS** | `fixture_manifest.json` raw SHA-256 `cdc694c15e514ad6a1d07a8674aa5e12aa185b0a94b4d7506146fdd2b6c07304` exactly matches `stage_01.fixtureManifestSha256`. Exact D-01 orientation (`pc_mint == So11111111111111111111111111111111111111112`, `coin_mint == 6CAtDdqiY8QmB7NBneT9fNoG2mYQPWrAhTo6A5X1Gxws`, `lp_mint == DPYCSBmFzHgkVKKCDU3KZvkWpPzctWEajiKCPzUC3sNY`) is consistent across `fixture_manifest.json` (`pool` and `accounts[]`), `stage_06_rpc.json` (`d01AmmInfo`, `d01Verified: true`), `stage_03.json` (`coinMint`/`pcMint` and `baseMint`/`quoteMint`), and `stage_04.json`. |
| **G7** | RB-05 R5: `preflight_snapshot.json` SHA-256 & Merkle root re-derivation | **PASS** | Raw SHA-256 of `stages/preflight_snapshot.json` (`0316676db2795d69bb738bf12e9e783864605a0a22a3d6a518f77da959893a0e`) matches `snapshotter_cross_check.output_sha256` and `stage_06_rpc.preflightSnapshotSha256`. Re-derived both leaves via `SHA256(pubkey || lp_balance_le_u64)`: Claimer leaf `195463eb1f9a3dd1067501ffbb6427b1b1a720f11167d79bfa79a5bd9cbfe196`, Salvor leaf `e3afcd5df90d838d1662d955d1b28f8c3e09ab8ab3ae2f6a235508dda76883a3`. Re-derived sorted-pair SHA-256 Merkle root `3e29ac6e1e1d0db9ca4075eae8b94fa96a1afa2193ff8fea52ec5702813d60ab` and verified both inclusion proofs. `enumerated_total == entries_total == lp_total_supply_at_snapshot == 2763615820`; `sink_exclusions_total == 0`; `lock_records_seen == 0`; `total_locked == 0`. |
| **G8** | RB-05 R7 & `GY-D5-AGENT-REVIEW-001` §6.2: RFC 8785 JCS, `manifest_sha256`, bundle digest, doc SHAs | **PASS** | Independently cross-checked in both Python and Node.js: (a) frozen screening form (`manifest_sha256` & `reviewer_attestation` excluded): `3902` bytes, SHA-256 `317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28` (matches `stage_06_freeze_meta.json`); (b) strict R7 `manifest_sha256` (`manifest_sha256` excluded only): `9f536ff8cf8f50950456f2b57d654ce1abb034debb144d20db340e5d98ce1e38` (matches `locker_screening_v2.frozen.json`); (c) permitted path `03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json` valid; (d) `evidence_bundle_digest_sha256`: `9a20c55f56140ef7f92a32051bf49d377679a0cf859f0eef6fe47f5615f2eb7a` (matches `stage_06_freeze_meta.json`); (e) `GY-OPS-RB-05.md` SHA-256 `da6da326e4c923ca5a4565b4df60b814a6bfa6f0ee5438bde6161b9d90b5783f` and `locker-inventory.json` SHA-256 `38f0ab862019aa6b99b4d0d391974f8fc5d8fea0758d0f0ad0230bef3f21ee01` match `stage_06_freeze_meta.json`. |
| **G9** | Stages 1–4 consistency (NS-3 IDs, thresholds, distinct role keys, C1/C2 math, PDAs) | **PASS** | `m1_run_state.completedStages["1".."4"]` exactly equal `stage_01.json`–`stage_04.json`. NS-3 IDs match `declare_id!` in repo (`grave-scanner`: `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`, `grave-vault`: `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya`). All 6 role keys (`deploy`, `governance`, `c1_indexer`, `c2_oracle`, `salvor`, `claimer`) are distinct on-curve EOAs matching `stage_02.json`. Protocol config matches M1 spec (`C1=7776000s`, `C2=9900bps`, `C3=500000000`, `C4>1000`, `C6=2`, `4000/4000/2000` bps). C1 math: `1797980000 - 1718388903 = 79591097 >= 7776000`. C2 math: `floor((19175933758127 - 23695718242) * 10000 / 19175933758127) = 9987 >= 9900` (`ORACLE-001`, `pythDependency: false`, `syntheticBaseline: false`). All 4 PDAs re-derived with exact match (all bump `255`): `scannerConfigPda=5PK9pz4FcmiWGG3h81WquD2QpwuEj2GeAXxLGGMJkKKe`, `vaultConfigPda=5aocH2UAFixQneb5LzoNf2m3b92AUc9zFP6oWEh6Vnda`, `launchPricePda=3sU8jBmtisCKwKUTqhdqJf6Rjhzvo5xeA99UJuWDi1Qb` (`["launch_price", amm, pool]`), `eligibilityAnchorPda=Guien2PpBzfnAWyywaPSJVEChT5UdfGbg9CyKG3LTFM4` (`["eligibility_anchor", amm, pool]`). Monotonic slots (`253294157 <= 484760513 <= 484760558 <= 484881460`) and uniform genesis hash (`c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf`) confirmed. |

## 6. Explicit "What Was NOT Witnessed" Statement

The independent review agent explicitly records that the following were **NOT witnessed** during this review and were accepted only insofar as reflected in the retained read-only evidence files:

1. **Live RPC query execution:** The reviewer did not issue live `getAccountInfo` or `getProgramAccounts` RPC calls against `http://127.0.0.1:8899` (or Mainnet-Beta) and did not witness live validator execution at slot `484881460` or `484760558`.
2. **Pre-hash raw RPC payload capture:** While `uncx_check.raw_response_sha256` (`sha256("null")`) and `per_locker_queries[].raw_response_sha256` (`sha256("[]")`) match canonical empty/null JSON digests, the reviewer did not directly observe the RPC transport returning those responses or inspect raw on-chain `AmmInfo` / SPL Token account byte payloads (`ammInfoSha256` was accepted from `stage_06_rpc.json`).
3. **Stages 1–4 live transactions, ELF binaries, and oracle signing:** The reviewer did not query on-chain transaction signatures, decode live account data, hash compiled `.so` ELF binaries on disk, or witness Ed25519 oracle attestation signing or SlotHashes sysvar verification.
4. **Stage 5 and post-Stage-6 lifecycle stages:** Per `m1_run_state.json`, `completedCount: 4` and `nextPendingStage: 5`; actual two-epoch transition (Stage 5), Phase 2 certification submission (Stage 7), salvage/settlement (Stages 8–10), and claim/negative-path tests (Stages 11–15) were not witnessed and remain outside this Stage 6 locker-screening review.
5. **Lockers or custody outside the ratified inventory:** Per `GY-OPS-RB-05` R10, this screening is best-effort against ratified inventory v1.1.0 (UNCX and Streamflow only; Team Finance and PinkSale remain `candidate_unverified`) plus generic SPL Token account enumeration on `local_mainnet_fork` — it does not witness or rule out non-inventory lockers, off-chain locks, or custody patterns invisible to generic token-account enumeration.

## 7. Verdict

**`PASS`**

The frozen Stage 6 locker-screening artifact (`03-reconciliation/gy-locker-screening-M1-RUN-2026-12-23-06.json`, frozen-form SHA-256 `317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28`) and supporting retained evidence for `M1-RUN-2026-12-23-06` satisfy all independently re-derivable requirements of `GY-OPS-RB-05` v1.1.0 (R0–R8), `GY-D5-AGENT-REVIEW-001` (revision 2), and `GY-M1-SPEC-001` Stage 6, supporting the qualified determination:

> No lock was found within the queried program inventory and generic custody enumeration at slot 484881460. Best-effort screening against a ratified inventory — not universal detection.

*Note on post-review completion (`GY-D5-AGENT-REVIEW-001` §6.1 step 6):* Upon recording this review's `reviewer_attestation` object in the final screening artifact, the operator must recompute `manifest_sha256` per `GY-OPS-RB-05` R7; the frozen-form digest (`317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28`) and `evidence_bundle_digest_sha256` (`9a20c55f56140ef7f92a32051bf49d377679a0cf859f0eef6fe47f5615f2eb7a`) remain invariant.

## 8. Mandatory Integrity Limits (`GY-D5-AGENT-REVIEW-001` §5.1 — Verbatim)

> Digests in this attestation are integrity references only: they detect record tampering but do not authenticate the reviewer's identity or independence and are not cryptographic signatures. This attestation is not a human signature. Owner approval is a separate, owner-only act and is not granted by this verdict.
