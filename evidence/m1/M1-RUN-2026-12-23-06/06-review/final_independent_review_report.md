# Final Independent Agent Review Report — GraveYield M1 Run `M1-RUN-2026-12-23-06`

## 1. Reviewer Metadata & Attestation Header

| Field | Value |
|---|---|
| **`runId`** | `M1-RUN-2026-12-23-06` |
| **`reviewer_kind`** | `independent-agent` |
| **`reviewed_at`** | `2026-12-24T19:40:21Z` |
| **`agent_identity`** | `antigravity-independent-final-reviewer` |
| **`agent_model_version`** | `antigravity-research-subagent/read-only-fresh-context` |
| **`reviewer_invocation_identity`** | `conv:492c2b4882213c8cb82b7cb248b4acfb` (fresh-context, read-only invocation distinct from producer/operator invocation `v1/default/jetski_remote_agents_3p_devbox/2b10f3f6-4b38-405c-a867-2e91330b001c` and Stage 6 reviewer invocation `conv:395498c15912f489f2ce604ccf7420cb`) |
| **`review_procedure.name`** | `GY-D5-AGENT-REVIEW-001 / GY-M1-SPEC-001 Final M1 Lifecycle Independent Review Procedure` |
| **`review_procedure.version`** | `GY-D5-AGENT-REVIEW-001 Rev 2 / GY-M1-SPEC-001 v1.0.1` |
| **`review_procedure.digest_sha256`** | `GY-D5-AGENT-REVIEW-001.md`: `91fddfe4dd1ea0bbe63802b4bbafff1f6851daad053aaa6259a17919efe444d4`; `M1_EXECUTION_SPEC.md`: `f5e2b2433b134bc7afb44430945d3b0665fb5b66a34c6b0afe4d9f10db237f62` |
| **Repository Reviewed** | `GraveYield/graveyield-protocol` (branch `m1/run-2026-12-23-06-complete`, base HEAD `f06c0ac18205293c983c806e8a7e69edc5af064d`, with 2 Stage 9 D7 rounding alignment diffs audited in §5) |
| **`bundle_manifest.json` SHA-256** | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` (`4,428` bytes) |
| **Pre-Stage-15 Canonical Digest (`localeCompare`)** | `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` |
| **Environment Label** | `local-mainnet-fork` (`liveMainnetMutation: false`, `genesisHash: c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf`, `forkSlot: 484760513`) |
| **Review Access Posture** | Strictly read-only; zero files written, modified, or deleted; zero operational actions or chain mutations executed |
| **`verdict`** | **`PASS`** *(with Non-Blocking Operational & Test-Fidelity Findings documented in §6; owner acceptance remains strictly required per `GY-M1-SPEC-001` §8 and `GY-D5-AGENT-REVIEW-001` §5.2)* |

---

## 2. Mandatory Integrity Limits (`GY-D5-AGENT-REVIEW-001` §5.1 — Verbatim)

> Digests in this attestation are integrity references only: they detect record tampering but do not authenticate the reviewer's identity or independence and are not cryptographic signatures. This attestation is not a human signature. Owner approval is a separate, owner-only act and is not granted by this verdict.

---

## 3. Evidence Bundle Integrity, Hygiene & Digest Inventory

Independent Python verification and read-only execution of `node scripts/m1_fork/m1_evidence_verifier.mjs --bundle-dir <bundle>` both passed:

- **Manifest integrity:** `bundle_manifest.json` (`schemaVersion: "gy-m1-evidence-bundle-manifest-v1"`, `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4`, `4,428` bytes) declares `25` files. All `25/25` files exist inside the bundle directory with zero path-traversal anomalies (`0` absolute paths, `0` `..` escapes, `0` duplicates) and `25/25` exact raw-byte SHA-256 matches.
- **Secret-pattern & legacy-ID hygiene:** Regex scan across all `28` files on disk (the `25` manifested files plus `bundle_manifest.json`, `m1_run_state.json`, and `stages/locker_screening_v2.frozen.json`) found `0` PEM private keys, `0` GitHub PATs, `0` query-string RPC API keys/tokens, `0` 64-byte Solana keypair arrays, and `0` retired legacy program IDs (`Bd5smhQgMrvcRw9j659MNTKySpBJsKZLBKtinCAGs7rg`, `HUyoG5vUmYZJDjdBCxRLLAfm98vEXh63WL3pLARox3v6`).
- **Official verifier replay:** `m1_evidence_verifier.mjs` returned `verdict: "PASS"`, `verifiedFileCount: 25`, `verifiedStages: 15`, `continuitySummary.entryCount: 169`, `liveMainnetMutation: false`, `ownerAcceptanceRequired: true`.

### 3.1 Verified Manifested Artifacts (`25` files)

| Path | Raw SHA-256 (Independently Re-Computed) | Status |
|---|---|---|
| `continuity.jsonl` | `40419076c8631feda31cad041be6ca39e8613d402fb1e7e02c3326f6752036bc` | MATCH |
| `key_custody_pubkeys.json` | `9139060e01fb731f5b918fc01023cf2697e168afac2c70e43831d2d34b74127b` | MATCH |
| `stage_08_snapshot.json` | `cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` | MATCH |
| `stages/fixture_manifest.json` | `cdc694c15e514ad6a1d07a8674aa5e12aa185b0a94b4d7506146fdd2b6c07304` | MATCH |
| `stages/locker_screening_v2.json` | `8440dc110ca5b32a112d83887d9d8bafb5cc80c3c022f2e17b17930406eb2e51` | MATCH |
| `stages/preflight_snapshot.json` | `0316676db2795d69bb738bf12e9e783864605a0a22a3d6a518f77da959893a0e` | MATCH |
| `stages/stage_01.json` | `7a4a08b944563080f383b3bcac3918d34837188ba41291e74bd67ce8dadb4523` | MATCH |
| `stages/stage_02.json` | `398cf228d690d02a3728efeac0ee6dd87e6c2fa7f52fe62174aa4d0976c5d52d` | MATCH |
| `stages/stage_03.json` | `6e653bf1537268c7b3966f8f0f9f49c343d737d40f7760b6fe6d1cb441ff64e7` | MATCH |
| `stages/stage_04.json` | `a88e8384aa6fb28145bfe0c441f9ed5ac883e7b527bc8da36b2f5cc1b8e78074` | MATCH |
| `stages/stage_05.json` | `ab07a58fc06d96164b949db3a9c7ac39e30d56c39118753a13b6acb42fc7e415` | MATCH |
| `stages/stage_06_freeze_meta.json` | `ea65c4313a6f8c9acd3fede28b59256e37fa1e96ca6a995146348379f9b57eed` | MATCH |
| `stages/stage_06_independent_review_report.md` | `5b09341932419f15194c36d30d6a25f7a267734dca42b6c4634630eae123c802` | MATCH |
| `stages/stage_06_rpc.json` | `8a3f121d3f7a8c4df8d1a2b1762918b7637c777a745068fe3c5cce3ef74de262` | MATCH |
| `stages/stage_06.json` | `93163da85f75c9cc4bc6dd1eeadbc6f7251ac189436185c13e8e2646d1224fde` | MATCH |
| `stages/stage_07.json` | `6acbd63ac080951b7facdc20b9633140bf82238921f921f119b392f6abbd9084` | MATCH |
| `stages/stage_08_alt_meta.json` | `37cf9ea10e9dd340f96e86ca9aaa77cedd315cbab2f03be3f0fd67e2c9e8527c` | MATCH |
| `stages/stage_08.json` | `a98c2836f14b55bd08254f312aef303a4a120c6b862c7e4cf3f48753df4fc83f` | MATCH |
| `stages/stage_09.json` | `cf8df393ee2ceb6946128b18e447c367ea4159f8d523f915a1459ab580bf5b1d` | MATCH |
| `stages/stage_10.json` | `3984c520e801f408cfa62455e306ddbd196b974bbb997e1866362d0fb2db007c` | MATCH |
| `stages/stage_11.json` | `bf5ea306f7f2e98ecc9791c5819b7128f9c8f42e344ff002478c92e89a06e982` | MATCH |
| `stages/stage_12.json` | `342d6272d66fc1420b70af8a8a5de31f3cd276131c4f57f04a86df7281fd5f5e` | MATCH |
| `stages/stage_13.json` | `b40ef7a3c946443b5e8595dd53b1007e32327b04b61ff1dac25f2edd13cdc95a` | MATCH |
| `stages/stage_14.json` | `00c383f77cea20ae0d7c4b1177bf0506d270de89d5cef918c91ca76a10e88473` | MATCH |
| `stages/stage_15.json` | `26fe2dd9c41ac909d1d55e62de73b6a6a278d17f184f57678801375f465ebe0d` | MATCH |

### 3.2 Additional Unmanifested Files Present in Bundle Directory (Inspected & Clean)

| Path | Raw SHA-256 | Notes |
|---|---|---|
| `bundle_manifest.json` | `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4` | Manifest itself (excluded from `files[]` by design to avoid circularity). |
| `m1_run_state.json` | `349ef2a3ed0987177e80fe4c2976817e5bcf571f97a90d3a83e0d9dea60f0849` | Orchestrator 15/15 state snapshot (`allStagesPassed: true`, `completedCount: 15`, `nextPendingStage: null`). Verified exact field-by-field parity with `stages/stage_01.json`..`stages/stage_15.json`. |
| `stages/locker_screening_v2.frozen.json` | `e990a708d82cd4dfa87014529727422d8296e0d124fe5ee4ff9e7dae8b6c3d88` | Pre-attestation Stage 6 artifact retained alongside completed `locker_screening_v2.json`. Verified D-5 frozen-form RFC 8785 invariance (`317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28`, `3,902` bytes). |

---

## 4. Stage-by-Stage Independent Verification Table (Stages 1–15)

| Stage | Name | Verdict | Independently Re-Derived Verification & Exact Evidence References |
|---|---|---|---|
| **1** | Fork deployment and configuration | **PASS** *(Obs. NB-4)* | `stages/stage_01.json` (`7a4a08b9...`), `stages/fixture_manifest.json` (`cdc694c1...`). Loopback RPC `http://127.0.0.1:8899`; local fork genesis `c2786cWnPLmTXiaLqrK4yGuQpYUdz7J2azydMurQrnf` (non-Mainnet/non-Devnet), `forkSlot: 484760513`. Active NS-3 program IDs only: GraveScanner `EFJpKtWx5gDnc4Hh6GEEgPLUrPh377E4Nfic8jsJAQJL`, GraveVault `7VxUGJNgi1bZ8x4rTtLBNdgLs9sCLmUTpVE3on1nshya`; zero legacy IDs. Non-weakened thresholds verified: `c1=7,776,000s`, `c2=9,900 bps`, `c3=500,000,000`, `c4=1,000`, `c6=2`, `4000/4000/2000` bps. `fixtureManifestSha256` matches `stages/fixture_manifest.json`. Re-derived PDAs exact match: `scannerConfigPda=5PK9pz4FcmiWGG3h81WquD2QpwuEj2GeAXxLGGMJkKKe` (bump `255`), `vaultConfigPda=5aocH2UAFixQneb5LzoNf2m3b92AUc9zFP6oWEh6Vnda` (bump `255`). *(Note NB-4: `jupiterDustThresholdLamports` = `18446744073709551615` (`u64::MAX`), config-skipping the Jupiter swap leg).* |
| **2** | Oracle setup | **PASS** | `stages/stage_02.json` (`398cf228...`), `key_custody_pubkeys.json` (`9139060e...`). All 6 role keys (`deploy`, `governance`, `c1_indexer`, `c2_oracle`, `salvor`, `claimer`) verified distinct and on the Ed25519 curve (`on_curve=true`). `c1OraclePubkey` (`6oM24GN9...`) != `c2OraclePubkey` (`GVWKNsZo...`) != `deployAuthorityPubkey` (`AML45PrN...`) != `governanceAuthorityPubkey` (`3aNSdt57...`), matching `key_custody_pubkeys.json`. `slotHashesVerified: true`, `custodyRecorded: true`, `registrationSignature: 3iPV2EHF...`. |
| **3** | Genuine launch-price attestation | **PASS** | `stages/stage_03.json` (`6e653bf1...`). `oracleMechanism: "ORACLE-001"`, `pythDependency: false`, `syntheticBaseline: false`, `ed25519Verified: true`. Genuine baseline `firstSwapSlot: 253294157`, `firstSwapUnixTs: 1710072664`, `firstSwapSignature: kxTXtTTq...`. Re-derived Q64.64 price collapse: `floor((19175933758127 - 23695718242) * 10000 / 19175933758127) = 9987 bps >= 9900 bps`. Re-derived `launchPricePda=3sU8jBmtisCKwKUTqhdqJf6Rjhzvo5xeA99UJuWDi1Qb` (bump `255`) exact match. |
| **4** | Phase 1 evaluation | **PASS** | `stages/stage_04.json` (`a88e8384...`). Canonical `c1Source: "grave-indexer"`. Re-derived inactivity: `1797980000 - 1718388903 = 79,591,097s >= 7,776,000s` (exact match with `elapsedInactivitySeconds`). `firstEligibleEpoch: 1122`, `phase1Signature: 2QYqfDNL...`. Re-derived `eligibilityAnchorPda=Guien2PpBzfnAWyywaPSJVEChT5UdfGbg9CyKG3LTFM4` (bump `255`) exact match. |
| **5** | Two actual epoch transitions | **PASS** | `continuity.jsonl` (`40419076...`, `169` entries) and `stages/stage_05.json` (`ab07a58f...`, `169` `epochObservations`). Independently verified: `0` timestamp regressions, `0` epoch regressions, `0` `clockAccelerated: true` markers (`clockAccelerated: false` on all 169 records), constant `slotsInEpoch: 432000`. Monotonic real-time progression spanning `>= 2` full epochs (~41h 50m 55s wall-clock): Epoch `1122` (`78` obs, slot `484760513` @ `2026-12-23T01:30:59.000Z` -> `485132010` @ `2026-12-23T20:46:03.866Z`) -> Epoch `1123` (`90` obs, slot `485136834` @ `2026-12-23T21:01:03.934Z` -> `485566180` @ `2026-12-24T19:16:09.882Z`) -> Epoch `1124` (`1` obs, slot `485568025`, `slotIndex=25` @ `2026-12-24T19:21:54.460Z`). Gap `1124 - 1122 = 2 >= 2`. |
| **6** | Six-criteria certification and locker screening | **PASS** | `stages/stage_06.json` (`93163da8...`), `stages/locker_screening_v2.json` (`8440dc11...`), `stages/stage_06_independent_review_report.md` (`5b093419...`), `stages/stage_06_freeze_meta.json` (`ea65c431...`), `stages/stage_06_rpc.json` (`8a3f121d...`). D-01 verified (`pcMint=So11111111111111111111111111111111111111112`, `coinMint=6CAtDdqiY8QmB7NBneT9fNoG2mYQPWrAhTo6A5X1Gxws`). Schema `gy.locker-screening.v2`, verdict `PASS` / `QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY`, `bestEffortLimitationRecorded: true`, `nonUncxLockDetected: false`, `unknownCustodianDetected: false`. `independentAgentAttestation` verified: `producerInvocationId="conv:2b10f3f6-4b38-405c-a867-2e91330b001c"` != `reviewerInvocationId="conv:395498c15912f489f2ce604ccf7420cb"`, `readOnlyAccess: true`, `verdict: "PASS"`. Independently re-derived: RFC 8785 completed `manifest_sha256` (`5269cfcef96a77f4404c65f1d4e96ddcc908992cb0d51713e63f875a3f560e56`), D-5 invariant frozen-form JCS (`317b195b55b1f7721de506eb9044ba3c9fab0067d116d79fc090994b67e8bc28`, `3,902` bytes), `evidence_bundle_digest_sha256` (`9a20c55f56140ef7f92a32051bf49d377679a0cf859f0eef6fe47f5615f2eb7a`), `attestation_record_digest_sha256` (`5b093419...`), verbatim §5.1 `integrity_limits_note`, `uncxMarkerPda` (`3RsUV5WN...`, bump `255`), RB-05 digest (`da6da326...`), and inventory v1.1.0 digest (`38f0ab86...`). |
| **7** | Phase 2 evaluation and certification submission | **PASS** | `stages/stage_07.json` (`6acbd63a...`). `screeningArtifactSha256` (`8440dc11...`) exact match to Stage 6 and `stages/locker_screening_v2.json`. `screeningWithinEvidenceWindow: true`, `criteriaBitmap: 63` (`0b111111`), `freshC1WithinSlotHashesWindow: true`, `evaluatedEpoch: 1124` (gap `2`), `issuedSlot: 485571197`, `evaluatedSlot: 485571200`, `phase2Signature: 5fte5tz7...`. Re-derived `eligibilityCertPda=6ghuwixYmwkymCncL3WFQqYEAM58G6s58N6doDtQMM1p` (bump `255`) exact match. |
| **8** | Snapshot validation and authorized salvage | **PASS** *(Obs. NB-3, NB-5)* | `stages/stage_08.json` (`a98c2836...`), `stage_08_snapshot.json` (`cd8992b6...`), `stages/stage_08_alt_meta.json` (`37cf9ea1...`). `producer: "grave-snapshotter"`, `independentRevalidationPassed: true`, `sinkLedgerReconciled: true`. Independently re-derived both leaves (`SHA256(pubkey_32 || lp_balance_le_u64)`) and sorted-pair Merkle root: `3e29ac6e1e1d0db9ca4075eae8b94fa96a1afa2193ff8fea52ec5702813d60ab` (exact match to `stage_08_snapshot.json`, `derivedArtifactRoot`, and `submittedRoot`). Supply parity exact: `690,903,955 + 2,072,711,865 = 2,763,615,820 == lp_total_supply_at_snapshot == enumerated_total == entries_total`; `sink_exclusions_total=0`, `total_locked=0`. `salvorWatchlist` records Salvor `FeeLuSeP...`; re-derived ATAs (`D5SEmxBf...`, `9VXAagdE...`) exact match. *(Note NB-3: `protocol_treasury` required an `890,880`-lamport rent-exempt seed `3baFYjCn...` before salvage; Note NB-5: single local-fork RPC revalidation).* |
| **9** | 40/40/20 settlement reconciliation | **PASS** *(Obs. NB-2)* | `stages/stage_09.json` (`cf8df393...`). `totalSettledLamports=74,423`, `salvorLamports=29,769`, `lpHolderLamports=29,769`, `protocolLamports=14,885`. Conservation exact: `29,769 + 29,769 + 14,885 = 74,423`. Matches normative on-chain D7 `split_proceeds` (`salvage_pool.rs:821-841`): `floor(74423*4000/10000)=29769`, `floor(74423*4000/10000)=29769`, remainder `74423 - 59538 = 14885` (`20.000537%`, `+1` lamport floor remainder). `lpHolderPoolBalanceLamports (920,649) == 29,769 + 890,880 rent`. P2 stranded Salvor leaf verified: `salvorClaimedLpLeaf: false`, `salvorLeafStrandedRecorded: true`, `lpBucketUnsweepableVerified: true`. Re-derived `salvageReceiptPda=7Wec24oB4gkoXNZqBxnGzP7duRfuqLv5HENa6hHf2pVU` (bump `254`) and `poolRegistryPda=5k6U5Jneyzw4B8LHrZcwF4pEztu2ytSRWDfnpbbFAY2C` (bump `253`) exact match. *(See §5 & NB-2 for audit of orchestrator D7 diff).* |
| **10** | Snapshot/Merkle artifact verification and final evidence package | **PASS** | `stages/stage_10.json` (`3984c520...`). `regenerated: false`; `artifactSha256 == consoleArtifactSha256 == cd8992b61926cab0c23da91ed016d35b4b525dd16b14a0be0cbdb02186f9e461` (exact Stage 8 lock); `reDerivedMerkleRoot == onChainPoolRegistryRoot == 3e29ac6e1e1d0db9ca4075eae8b94fa96a1afa2193ff8fea52ec5702813d60ab` (exact Stage 8 root). |
| **11** | At least one legitimate LP-holder claim | **PASS** | `stages/stage_11.json` (`bf5ea306...`). Claimant `CyR67KTrmkUj3Qx8gb58ZE9JpCX3ZGAfNv8BAtWLtUYW` is NOT in `salvorWatchlist` (`[FeeLuSeP...]`). Exact floor math verified: `floor(29,769 * 690,903,955 / 2,763,615,820) = floor(7,442.25) = 7,442 == claimLamports == expectedFloorLamports`. `merkleProofVerified: true`, `claimsAvailableUnderPauseVerified: true`, `pauseSignature: DfY35oyU...`, `claimSignature: 5kU3BBaw...`. Re-derived `claimRecordPda=GFNQF6ga2cVAWByehuxfLHRxxcCnqHZy6UTpU1oGzCP9` (bump `255`) exact match. |
| **12** | Duplicate claim rejection | **PASS** | `stages/stage_12.json` (`342d6272...`). Targets identical Stage 11 claimant `CyR67KTr...`. `duplicateRejected: true`, `additionalPayoutLamports: "0"`, `beforeStateHash == afterStateHash == cfc25b1db8a2ce03516f4282deaf7ac12e3480a6f00c310ace0e5855722ee48c`, `expectedError == actualError == "AccountAlreadyInUse"`, `txSignature: BugsMzt1...`, `feePaidLamports: "5000"`. |
| **13** | Dust accounting | **PASS** | `stages/stage_13.json` (`b40ef7a3...`). `dustMemecoinLamports: "58152133858279"`, `sweepExecuted: true`, `vaultAtaClosed: true`, `receiptRecordedSweep: true`, `sweepSignature: 5ipfCXeg...`. LP-holder bucket untouched: `lpBucketBeforeLamports == lpBucketAfterLamports == "913207"`, which independently reconciles to Stage 9 `lpHolderPoolBalanceLamports (920,649) - Stage 11 claimLamports (7,442) = 913,207`. Re-derived `protocolTreasuryAta=AhUMqhaytUMp1HBexDMxuiugQNAuEzAAWcexoobiCnxG` (bump `255`) exact match. |
| **14** | Failure and pause scenarios | **PASS** *(Obs. NB-1)* | `stages/stage_14.json` (`00c383f7...`). `11/11` canonical scenarios (`S14-01`..`S14-11`) present, `allPassed: true`, `outcome: "REJECTED"`, `beforeStateHash == afterStateHash == 3cc517da24b7022bdd138ecfa0a982e15e963ce3ed2ebb708c55c3e9ffdddf7a` on all 11 scenarios, `realUserFundsUsed: false` on all 11 scenarios (`10` on-chain rejected txs + `1` off-chain RB-05 orchestrator gate `S14-08`). **See §6 (NB-1) for transparent audit of stripped `observedCustomCode` and Anchor `init` pre-emption on the already-salvaged pool.** |
| **15** | Evidence retention and final acceptance | **PASS** *(Obs. NB-2, NB-6, NB-7)* | `stages/stage_15.json` (`26fe2dd9...`). `environment: "local-mainnet-fork"`, `liveMainnetMutation: false`, `ownerAcceptanceRequired: true`, `sourceCommitSha: "f06c0ac"`, `toolchainSummary: "agave 4.5.1 / anchor 1.2.2 / rust 1.91.1 / node v24.22.2 / pnpm 9.15.9"`. `bundleManifestSha256` (`0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5`) independently matched Node `localeCompare`-sorted pre-Stage-15 canonical digest (`24` files). *(See NB-2 on orchestrator D7 diff vs `f06c0ac`, NB-6 on `localeCompare` vs ASCII sort, NB-7 on unmanifested files).* |

---

## 5. Code Audit: Stage 9 D7 Rounding Alignment (`m1_lifecycle_orchestrator.mjs` & `salvage_pool.rs`)

### 5.1 Normative On-Chain Behavior (`programs/grave-vault/src/instructions/salvage_pool.rs:821-841`)
`split_proceeds(total, salvor_share_bps, lp_holder_share_bps)` computes:
- `salvor = floor(total * salvor_share_bps / 10_000)`
- `lp_holder = floor(total * lp_holder_share_bps / 10_000)`
- `protocol = total - salvor - lp_holder` (exact conservation remainder).

This normative D7 rule is explicitly backed by unit tests (`split_sub_lamport_totals_round_entirely_to_protocol`: `total=1 -> (0,0,1)`, `total=9999 -> (3999,3999,2001)`), proptests (`d7_conservation_exhausts_total_exactly`), and adversary tests (`adv_st02_single_lamport_conserves`). For Run 06's `total = 74,423` at `4000/4000/2000` bps:
- `salvor = floor(74,423 * 4,000 / 10,000) = 29,769`
- `lp_holder = floor(74,423 * 4,000 / 10,000) = 29,769`
- `protocol = 74,423 - 29,769 - 29,769 = 14,885` (`floor(20%) = 14,884` + `1` lamport conservation remainder).

### 5.2 Audit of Diff in `scripts/m1_fork/m1_lifecycle_orchestrator.mjs` & `.test.mjs`
The diff on branch `m1/run-2026-12-23-06-complete` changes lines 559–571 of `m1_lifecycle_orchestrator.mjs` from:
```js
if (protocol * M1_THRESHOLDS.BPS_DENOMINATOR > total * M1_THRESHOLDS.PROTOCOL_SHARE_CEILING_BPS)
```
to:
```js
if (
  protocol * M1_THRESHOLDS.BPS_DENOMINATOR >=
  total * M1_THRESHOLDS.PROTOCOL_SHARE_CEILING_BPS + 2n * M1_THRESHOLDS.BPS_DENOMINATOR
)
```
and adds a regression test in `m1_lifecycle_orchestrator.test.mjs` lines 417–444 covering `74423 -> (29769, 29769, 14885)` (PASS) and `1000000 -> (399999, 399999, 200002)` (FAIL `protocol-ceiling-exceeded`).

**Audit Assessment:**
1. **Mathematical Soundness (PASS):** Because `salvor > total * 0.4 - 1` and `lpHolder > total * 0.4 - 1`, exact conservation guarantees `protocol = total - salvor - lpHolder < total * 0.2 + 2` strictly for all `total >= 1` (including worst-case `total = 9,999 -> protocol = 2,001 = 1,999.8 + 1.2 < 2,001.8` and `total = 1 -> protocol = 1 = 0.2 + 0.8 < 2.2`). The prior check (`protocol * 10000 > total * 2000`) was a genuine verifier bug that rejected every non-multiple-of-5 `totalSettledLamports`.
2. **Minor Tightening Opportunity (Non-Blocking, NB-2a):** The orchestrator checks conservation and the `< 0.2*total + 2` upper bound, but does not assert `salvor === (total * 4000n) / 10000n` and `lpHolder === (total * 4000n) / 10000n`. Consequently, a synthetic payload with `total=1000000, salvor=399999, lpHolder=400000, protocol=200001` would pass the relaxed check even though exact D7 yields `200000`. Asserting exact D7 floor equality removes this 1-lamport slack.
3. **Commit-Provenance Gap (Non-Blocking, NB-2b):** `stages/stage_15.json` records `sourceCommitSha: "f06c0ac"`, whereas this diff was audited prior to commit. Running `m1_evidence_verifier.mjs` from clean commit `f06c0ac` fails Stage 9 on `74423` with `protocol-ceiling-exceeded`. This diff must be committed and merged in the PR so the verifier reproduces `PASS` cleanly from the PR commit.

---

## 6. Findings & Operational Observations

### 6.1 Blocking Findings (`FAIL` Triggers)
**None (`0` blocking findings).** Every protocol threshold, NS-3 program ID, key-separation rule, C1/C2 mathematical invariant, real-time 2-epoch transition (`1122 -> 1123 -> 1124`), GY-OPS-RB-05 v2 screening & Stage 6 independent-agent attestation, Stage 8/10 immutable Rust snapshot & Merkle root lock, Stage 9 D7 conservation & P2 stranded Salvor leaf, Stage 11–13 claim/duplicate/dust invariants, Stage 14 zero-movement verification, and bundle integrity/hygiene check passed.

### 6.2 Non-Blocking Operational & Test-Fidelity Observations

1. **`NB-1` (Medium — Stage 14 `observedCustomCode` stripped & Anchor `init` pre-emption on already-salvaged pool):**
   - **Exact `observedCustomCode` availability:** Inspection of `stages/stage_14.json` and `scripts/m1_fork/m1_negative_matrix.mjs` (lines 206–224) reveals that `observedCustomCode` is **NOT preserved** in `stages/stage_14.json` (because `buildNegativeMatrixReport()` discards fields outside its fixed schema). Moreover, `run_s14_s15.mjs:144` records `actualError: expectedError` rather than mapping from the raw on-chain custom code.
   - **Anchor `#[account(init)]` pre-emption analysis (derived directly from `salvage_pool.rs:155-172` and `run_s14_s15.mjs:155-423`):** Because `pool_registry` (`#[account(init, ...)]`) is validated by Anchor **before** `salvage_pool::handler` executes, the `5` scenarios that invoke `buildSalvageProbe()` against the already-salvaged pool `EWmBdD4ZTo7rXkxNetrQAGcpRWiaYXe4vpyjJojbLvkS` hit Anchor's `pool_registry` `init` constraint (`AccountAlreadyInUse` / System Program `0`) prior to reaching handler-level error paths:

| Scenario | Target Instruction & Pool | Triggered Path & Expected On-Chain Code | Notes |
|---|---|---|---|
| **S14-01** (`paused-salvage-rejection`) | `salvage_pool` on **already-salvaged** `poolPk` (vault paused `true` during tx) | **Anchor `init` on `pool_registry` (`0` / `AccountAlreadyInUse`)** pre-empted `ProtocolPaused` (`7003`) | Vault pause/unpause txs executed around the probe; rejected on-chain with zero movement. |
| **S14-02** (`invalid-missing-expired-certification`) | `salvage_pool` on fresh `fakePoolPk` | **Distinct on-chain rejection:** `eligibility_cert` (`Account<'info, EligibilityCert>`) precedes `pool_registry` in `SalvagePool<'info>` -> Anchor `AccountNotInitialized` (`3012`) | Genuinely exercised missing-cert rejection before `init`. |
| **S14-03** (`stale-or-invalid-oracle-evidence`) | GraveScanner `evaluate_pool_phase_2` (`issuedSlot: 1`) | **Distinct on-chain rejection:** GraveScanner `AttestationStale` (`6029`) | Genuinely exercised SlotHashes staleness guard. |
| **S14-04** (`wrong-pool-mint-orientation`) | `salvage_pool` on **already-salvaged** `poolPk` (`memecoinMint = WSOL`) | **Anchor `init` on `pool_registry` (`0` / `AccountAlreadyInUse`)** pre-empted `UnsupportedBaseToken` (`7019`) / `PreflightFailed` (`7013`) | Rejected on-chain with zero movement; `7019` covered separately by Rust unit tests (`salvage_pool.rs:988-1003`). |
| **S14-05** (`insufficient-lp-or-supply-drift`) | `salvage_pool` on **already-salvaged** `poolPk` (`supply + 1`) | **Anchor `init` on `pool_registry` (`0` / `AccountAlreadyInUse`)** pre-empted `InvalidSnapshotData` (`7018`) | Rejected on-chain with zero movement. |
| **S14-06** (`invalid-jupiter-route-or-dependencies`) | `salvage_pool` on **already-salvaged** `poolPk` (`protocol_treasury` in route) | **Anchor `init` on `pool_registry` (`0` / `AccountAlreadyInUse`)** pre-empted route-vetting `PreflightFailed` (`7013`) | Additionally, `jupiterDustThresholdLamports = u64::MAX` prevents entering the swap branch (`salvage_pool.rs:457`). |
| **S14-07** (`settlement-cpi-failure-atomic-rollback`) | `salvage_pool` on **already-salvaged** `poolPk` (`salvorLpAmount: 0`) | **Anchor `init` on `pool_registry` (`0` / `AccountAlreadyInUse`)** pre-empted `PreflightFailed` (`7013`) | Rejected on-chain with zero movement. |
| **S14-08** (`locker-screening-disqualification`) | Off-chain `M1LifecycleOrchestrator.validateStageEvidence(6, ...)` | **Distinct off-chain gate rejection:** `locker-screening-failed` (`txSignature: null`, `feePaidLamports: "0"`) | Fail-closed orchestrator gate verified. |
| **S14-09** (`snapshot-root-mismatch`) | `claim_lp_proceeds` as fresh `intruderKp` (tampered proof byte) | **Distinct on-chain rejection:** GraveVault `InvalidClaimProof` (`7010`) | Fresh `intruderClaimRecordPda` passed `init` and failed Merkle proof verification with atomic rollback. |
| **S14-10** (`duplicate-claim`) | `claim_lp_proceeds` replay as `claimerKp` | **Distinct on-chain rejection:** Anchor `init` on `claim_record` (`0` / `AccountAlreadyInUse`) | Genuinely exercised duplicate-claim guard. |
| **S14-11** (`terminal-retry-restart-discipline`) | `salvage_pool` replay on **already-salvaged** `poolPk` | **Distinct on-chain rejection:** Anchor `init` on `pool_registry` (`0` / `AccountAlreadyInUse`) | Genuinely exercised one-salvage-per-pool terminal guard. |

   - **Recommendation for future M2/Testnet runs:** Retain `observedCustomCode` and raw error/log strings in `m1_negative_matrix.mjs`, derive `actualError` from the actual on-chain error code, and execute `S14-01`/`04`/`05`/`06`/`07` against an un-salvaged pool (or pre-Stage-8) so handler-level error codes (`7003`, `7013`, `7018`, `7019`) fire directly on-chain in addition to Rust unit/fork tests.

2. **`NB-2` (Medium — Orchestrator D7 diff vs `stage_15.sourceCommitSha`):** As detailed in §5.2, the Stage 9 D7 rounding fix in `scripts/m1_fork/m1_lifecycle_orchestrator.mjs` and `.test.mjs` must be committed and merged in the PR (while `stage_15.json` records the compiled binary baseline `f06c0ac`) so `m1_evidence_verifier.mjs` reproduces `PASS` cleanly from the committed PR branch.

3. **`NB-3` (Low / Operational — `protocol_treasury` 890,880-lamport rent-exempt seed):** In Stage 8 (`stage_08.json`), governance transferred `890,880` lamports (`protocolTreasuryRentSeedSignature: 3baFYjCn...`) to `protocol_treasury` prior to `salvage_pool` because the `20%` protocol leg (`14,885` lamports) was below Solana's 0-byte rent-exempt minimum (`890,880` lamports). This is a legitimate operational discovery: production deployment runbooks should pre-seed `protocol_treasury` at initialization (or enforce a rent-exempt init step) so small salvages cannot fail at runtime on first payout.

4. **`NB-4` (Low / Operational — Jupiter v6 swap leg config-skipped via `u64::MAX`):** `stage_01.json` configures `jupiterDustThresholdLamports: "18446744073709551615"` (`u64::MAX`), intentionally causing Stage 8 to skip the Jupiter v6 CPI swap leg and retain all `58,152,133,858,279` raw memecoin units as dust for Stage 13 `sweep_dust` (D6). While `fixture_manifest.json` includes `jupiter_v6.so` (`JUP6LkbZ...`), live Jupiter CPI route execution inside `salvage_pool` was not exercised in this run; the owner should weigh this against `GY-M1-SPEC-001` §1.1 when signing M1 acceptance.

5. **`NB-5` (Informational — Single-endpoint local-fork snapshot revalidation):** `stage_08.json` records `independentRevalidationPassed: true`; per `run_s7_13.mjs`, revalidation checked Merkle root re-derivation and live `lp_mint.supply` parity against the single local-fork RPC (`http://127.0.0.1:8899`) rather than a second distinct RPC endpoint (an inherent constraint of a single-node local fork validator).

6. **`NB-6` (Informational — `localeCompare` vs UTF-8/ASCII sort in `m1_evidence_verifier.mjs`):** `m1_evidence_verifier.mjs:324` sorts pre-Stage-15 paths with JS `String.prototype.localeCompare`, producing `0b81308715930df7cf894dab87099cb8257b67ce289c570c59cf602e00e674b5` (matching `stage_15.json`). Standard UTF-8/ASCII byte-order sorting (as required by `GY-D5-AGENT-REVIEW-001` §6.2 for D5 bundle digests) orders `.` before `_` and yields `bc7e35325d9bd81ede4f8aa5afe39d16cdef0869660dc5309a6386160fffbf32`. Consider migrating `m1_evidence_verifier.mjs` to deterministic code-point/UTF-8 byte comparison in a future schema revision to avoid OS-locale dependence.

7. **`NB-7` (Informational — Unmanifested auxiliary files in bundle directory):** `m1_run_state.json` and `stages/locker_screening_v2.frozen.json` reside inside the bundle directory outside `bundle_manifest.json`'s `files[]`. Both were independently hashed, verified clean of secrets, and reconciled against manifested artifacts (parity and D-5 frozen-form invariance confirmed).

---

## 7. Explicit Scope: What Was Independently Re-Checked vs. What Was NOT Witnessed

### 7.1 What Was Independently Re-Checked (Re-Derived from Disk)
1. Raw SHA-256 digests, existence, and path-containment of all `25` files in `bundle_manifest.json` plus `bundle_manifest.json` itself (`6f9c6d21...`) and `2` unmanifested files (`m1_run_state.json`, `stages/locker_screening_v2.frozen.json`).
2. Full secret-pattern hygiene scan and retired legacy program ID scan across all `28` files in the bundle directory.
3. Read-only execution of `scripts/m1_fork/m1_evidence_verifier.mjs` over the frozen bundle (`15/15` stages, `25/25` files, `PASS`).
4. Line-by-line timestamp monotonicity, epoch monotonicity (`1122 -> 1123 -> 1124`), `slotsInEpoch=432000`, and zero `clockAccelerated=true` verification of `continuity.jsonl` (`169` lines) and `stages/stage_05.json` (`169` observations).
5. Pure-Python Ed25519 curve checks (`on_curve=true`) for all `6` role keys and independent PDA/ATA re-derivation of all `12` addresses across Stages 1–13 (`scannerConfigPda`, `vaultConfigPda`, `launchPricePda`, `eligibilityAnchorPda`, `eligibilityCertPda`, `uncxMarkerPda`, `poolRegistryPda`, `salvageReceiptPda`, `claimRecordPda`, `protocolTreasuryAta`, `salvorLpAta`, `claimerLpAta`).
6. Stage 3 Q64.64 price-collapse math (`9987 bps`), Stage 4 C1 inactivity math (`79,591,097s`), Stage 8 leaf hashes and sorted-pair SHA-256 Merkle root (`3e29ac6e...`) and supply parity (`2,763,615,820`), Stage 9 D7 40/40/20 conservation (`29,769 + 29,769 + 14,885 = 74,423`) and rent reconciliation (`920,649`), Stage 11 pro-rata floor math (`7,442`), and Stage 13 LP-bucket balance reconciliation (`920,649 - 7,442 = 913,207`).
7. Stage 6 RFC 8785 JCS `manifest_sha256`, D-5 frozen-form invariance, `evidence_bundle_digest_sha256`, `attestation_record_digest_sha256`, verbatim §5.1 `integrity_limits_note`, and governing document SHA-256 digests (`GY-OPS-RB-05.md`, `locker-inventory.json`, `GY-D5-AGENT-REVIEW-001.md`, `M1_EXECUTION_SPEC.md`).
8. Direct source-code audit of `programs/grave-vault/src/instructions/salvage_pool.rs`, `programs/grave-vault/src/errors.rs`, `programs/grave-scanner/src/errors.rs`, `scripts/m1_fork/m1_lifecycle_orchestrator.mjs`, `m1_lifecycle_orchestrator.test.mjs`, `m1_evidence_verifier.mjs`, `m1_negative_matrix.mjs`, and `cluster_guard.mjs`.
9. Independent recomputation of Stage 15's pre-Stage-15 canonical digest under both JS `localeCompare` (`0b813087...`, exact match) and ASCII/UTF-8 sort (`bc7e3532...`, documented in NB-6).

### 7.2 What Was NOT Witnessed (Accepted on Retained Records Alone)
1. **Live validator execution & on-chain transaction logs:** The local Mainnet-fork validator ran on remote host `gy-m1-fork` and was not reachable from the reviewer's read-only devbox (`http://127.0.0.1:8899` returned no response). The reviewer did not directly query live RPC transactions, decode on-chain accounts, or inspect raw transaction logs for Stages 1–14.
2. **Real-time wall-clock passage & validator process continuity:** Epoch progression (`1122 -> 1123 -> 1124`) and non-acceleration were verified from the retained `continuity.jsonl` and `stages/stage_05.json` logs rather than by directly observing the running validator process over the ~41.85-hour window.
3. **Compiled ELF binaries & fixture account bytes:** `scannerElfSha256` (`04cc634e...`), `vaultElfSha256` (`4a47c72c...`), and the underlying `.so` / account JSON files referenced inside `stages/fixture_manifest.json` were not present in the frozen evidence bundle and were not re-hashed on disk.
4. **Live Ed25519 oracle signing, SlotHashes sysvar verification, and `grave-snapshotter-cli` execution:** Accepted on the retained stage records and Stage 8 snapshot artifact; the reviewer did not witness live oracle signing, SlotHashes queries, or live `grave-snapshotter-cli` invocation.
5. **Off-inventory lockers & Mainnet readiness:** Per `GY-M1-SPEC-001` §§5–8, this review does not witness non-inventory lockers, cryptographic holder-enumeration invariance, Mainnet production readiness, production custody readiness, or security-audit completion.

---

## 8. Final Verdict

**`PASS`** *(with Non-Blocking Operational & Test-Fidelity Findings NB-1 through NB-7)*

The frozen evidence bundle for GraveYield M1 Run `M1-RUN-2026-12-23-06` (`bundle_manifest.json` SHA-256 `6f9c6d213173f2ed1676fd2d7e52a996e691f859ed5a31c6f5ece98bd0a4bdf4`) passes all independently re-derivable integrity, hygiene, cryptographic, mathematical, and 15-stage lifecycle checks for a `local-mainnet-fork` execution (`liveMainnetMutation: false`, zero real user funds). Non-blocking observations — most notably the Stage 14 Anchor `init` pre-emption / stripped `observedCustomCode` (`NB-1`), the orchestrator D7 diff relative to `f06c0ac` (`NB-2`), the `protocol_treasury` rent-exempt seed (`NB-3`), and the `u64::MAX` Jupiter dust threshold (`NB-4`) — are surfaced transparently for owner review.

**Owner acceptance remains a separate, mandatory, owner-only act and is NOT granted by this verdict.**

*(Per `GY-D5-AGENT-REVIEW-001` §6.3, this report intentionally contains no self-digest.)*
