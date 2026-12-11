# Graph Report - graveyield-protocol  (2026-12-11)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 4037 nodes · 9681 edges · 161 communities (146 shown, 15 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 341 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2387ea92`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 26
- Community 27
- Community 28
- Community 29
- Community 30
- Community 31
- Community 32
- Community 33
- Community 34
- Community 35
- Community 36
- Community 37
- Community 38
- Community 39
- Community 40
- Community 41
- Community 42
- Community 43
- Community 44
- Community 45
- Community 46
- Community 47
- Community 48
- Community 49
- Community 50
- Community 51
- Community 52
- Community 53
- Community 54
- Community 55
- Community 56
- Community 57
- Community 58
- Community 59
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68
- Community 69
- Community 70
- Community 71
- Community 72
- Community 73
- Community 74
- Community 75
- Community 76
- Community 77
- Community 78
- Community 79
- Community 80
- Community 81
- Community 82
- Community 83
- Community 84
- Community 85
- Community 86
- Community 87
- Community 88
- Community 89
- Community 90
- Community 91
- Community 92
- Community 93
- Community 94
- Community 95
- Community 96
- Community 97
- Community 98
- Community 99
- Community 100
- Community 101
- Community 102
- Community 103
- Community 104
- Community 105
- Community 106
- Community 107
- Community 108
- Community 109
- Community 110
- Community 111
- Community 112
- Community 113
- Community 114
- Community 115
- Community 116
- Community 117
- Community 118
- Community 119
- Community 120
- Community 121
- Community 122
- Community 123
- Community 124
- Community 125
- Community 126
- Community 127
- Community 128
- Community 129
- Community 130
- Community 131
- Community 132
- Community 133
- Community 134
- Community 135
- Community 136
- Community 137
- Community 138
- Community 139
- Community 140
- Community 141
- Community 142
- Community 143
- Community 144
- Community 145
- Community 146
- Community 147
- Community 148
- Community 149
- Community 150
- Community 151
- Community 152
- Community 153
- Community 154
- Community 155
- Community 156
- Community 157
- Community 159
- Community 160

## God Nodes (most connected - your core abstractions)
1. `SnapshotError` - 82 edges
2. `GraveScannerError` - 53 edges
3. `key()` - 43 edges
4. `GraveVaultError` - 36 edges
5. `HealthRegistry` - 31 edges
6. `GraveYieldClient` - 30 edges
7. `SnapshotArtifact` - 30 edges
8. `load_manifest()` - 30 edges
9. `sealed_provenance_artifact()` - 29 edges
10. `evaluate()` - 28 edges

## Surprising Connections (you probably didn't know these)
- `@solana/web3.js@^3.1.1` --declares--> `@solana/web3.js`  [EXTRACTED]
  sdk/package.json → ops/package.json
- `@types/node@^24.19.4` --declares--> `@types/node`  [EXTRACTED]
  sdk/package.json → package.json
- `typescript@^5.6.0` --declares--> `typescript`  [EXTRACTED]
  sdk/package.json → package.json
- `@graveyield/sdk@workspace:*` --declares--> `@graveyield/sdk`  [EXTRACTED]
  adversary/package.json → ops/package.json
- `@solana/web3.js@^3.1.1` --declares--> `@solana/web3.js`  [EXTRACTED]
  adversary/package.json → ops/package.json

## Import Cycles
- 1-file cycle: `snapshotter/src/artifact.rs -> snapshotter/src/artifact.rs`
- 1-file cycle: `programs/grave-vault/src/cpi/raydium_v4.rs -> programs/grave-vault/src/cpi/raydium_v4.rs`
- 2-file cycle: `snapshotter/src/artifact.rs -> snapshotter/src/lib.rs -> snapshotter/src/artifact.rs`
- 2-file cycle: `snapshotter/src/builder.rs -> snapshotter/src/lib.rs -> snapshotter/src/builder.rs`
- 2-file cycle: `snapshotter/src/lib.rs -> snapshotter/src/locked.rs -> snapshotter/src/lib.rs`
- 2-file cycle: `snapshotter/src/lib.rs -> snapshotter/src/sink_ledger.rs -> snapshotter/src/lib.rs`
- 2-file cycle: `programs/grave-scanner/src/state/eligibility_anchor.rs -> programs/grave-scanner/src/state/mod.rs -> programs/grave-scanner/src/state/eligibility_anchor.rs`
- 2-file cycle: `programs/grave-scanner/src/state/mod.rs -> programs/grave-scanner/src/state/protocol_config.rs -> programs/grave-scanner/src/state/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/mod.rs -> programs/grave-scanner/src/instructions/sweep_stale_anchor.rs -> programs/grave-scanner/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/mod.rs -> programs/grave-scanner/src/instructions/update_protocol_config.rs -> programs/grave-scanner/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-vault/src/instructions/mod.rs -> programs/grave-vault/src/instructions/salvage_pool.rs -> programs/grave-vault/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-vault/src/state/claim_record.rs -> programs/grave-vault/src/state/mod.rs -> programs/grave-vault/src/state/claim_record.rs`
- 2-file cycle: `programs/grave-vault/src/state/mod.rs -> programs/grave-vault/src/state/pool_registry.rs -> programs/grave-vault/src/state/mod.rs`
- 2-file cycle: `programs/grave-vault/src/state/mod.rs -> programs/grave-vault/src/state/protocol_config.rs -> programs/grave-vault/src/state/mod.rs`
- 2-file cycle: `programs/grave-vault/src/state/mod.rs -> programs/grave-vault/src/state/salvage_receipt.rs -> programs/grave-vault/src/state/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/state/eligibility_cert.rs -> programs/grave-scanner/src/state/mod.rs -> programs/grave-scanner/src/state/eligibility_cert.rs`
- 3-file cycle: `snapshotter/src/artifact.rs -> snapshotter/src/locked.rs -> snapshotter/src/lib.rs -> snapshotter/src/artifact.rs`
- 3-file cycle: `snapshotter/src/builder.rs -> snapshotter/src/locked.rs -> snapshotter/src/lib.rs -> snapshotter/src/builder.rs`
- 3-file cycle: `snapshotter/src/builder.rs -> snapshotter/src/sink_ledger.rs -> snapshotter/src/lib.rs -> snapshotter/src/builder.rs`
- 3-file cycle: `snapshotter/src/artifact.rs -> snapshotter/src/builder.rs -> snapshotter/src/lib.rs -> snapshotter/src/artifact.rs`

## Communities (161 total, 15 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.03
Nodes (92): ALPHABET_INDEX, decodeBase58(), decodeInstructionData(), ATTESTATION_MSG_LEN, buildEd25519VerifyInstruction(), CUR_INSTRUCTION_INDEX, DeriveLastSwapEvidenceOptions, deriveLastSwapEvidenceV4() (+84 more)

### Community 1 - "Community 1"
Cohesion: 0.07
Nodes (72): JupiterSwapInput, JupiterSwapOutput, swap(), process_instruction(), TA_AMOUNT, V4_SWAP_BASE_IN_TAG, v4_swap_metas(), acct() (+64 more)

### Community 2 - "Community 2"
Cohesion: 0.03
Nodes (45): acct(), base, BUILT, __dirname, end, HARNESS, start, verifyBody (+37 more)

### Community 3 - "Community 3"
Cohesion: 0.05
Nodes (45): ActivityIndexer, CacheEntry, ALL_CRITERIA_MASK, CRITERION_EPOCH_CONFIRMED, CRITERION_INACTIVITY, CRITERION_LP_NOT_BURNED, CRITERION_MIN_TVL, CRITERION_NO_LOCK (+37 more)

### Community 4 - "Community 4"
Cohesion: 0.08
Nodes (65): acct(), AMM_COIN_MINT_OFF, AMM_COIN_VAULT_OFF, AMM_LP_AMOUNT_OFF, AMM_LP_MINT_OFF, AMM_PC_MINT_OFF, AMM_PC_VAULT_OFF, anchor_disc() (+57 more)

### Community 5 - "Community 5"
Cohesion: 0.07
Nodes (73): ATTESTATION_MSG_LEN, AttestationRef, binding_mismatch_base_mint_rejected(), binding_mismatch_pool_rejected(), binding_mismatch_price_rejected(), binding_mismatch_quote_mint_rejected(), build_lp_msg(), build_msg() (+65 more)

### Community 6 - "Community 6"
Cohesion: 0.09
Nodes (63): acct(), AMM_COIN_MINT_OFF, AMM_COIN_VAULT_OFF, AMM_PC_MINT_OFF, AMM_PC_VAULT_OFF, anchor_disc(), attestation_freshness_matrix(), attestation_ix() (+55 more)

### Community 7 - "Community 7"
Cohesion: 0.08
Nodes (59): a_genuine_v1_artifact_is_rejected_at_deserialization(), a_v1_labeled_v2_document_fails_the_explicit_version_gate(), a_v2_artifact_with_a_missing_provenance_section_cannot_verify_explicit_sinks(), acct(), ArtifactAttribution, ArtifactCustody, ArtifactEntry, ArtifactExclusion (+51 more)

### Community 8 - "Community 8"
Cohesion: 0.10
Nodes (65): fixtures_dir(), load_manifest(), acct(), add_forged_pool_side(), AMM_LP_AMOUNT_OFF, anchor_disc(), Boot, BPS_DEN (+57 more)

### Community 9 - "Community 9"
Cohesion: 0.06
Nodes (42): Args, commitment_flag_is_required_and_strict(), commitment_from_flag(), hex(), key(), lock_evidence_flag_is_required_and_rpc_only(), lock_evidence_from_flag(), LockEvidenceMode (+34 more)

### Community 10 - "Community 10"
Cohesion: 0.04
Nodes (41): DEFAULT_INACTIVITY_SECONDS, DEFAULT_LP_BURN_DUST_THRESHOLD, DEFAULT_M1_SOURCING_ENFORCED, DEFAULT_MIN_EPOCH_CONFIRMATION, DEFAULT_MIN_TVL_LAMPORTS, DEFAULT_PRICE_COLLAPSE_BPS, DEVNET_SCANNER_PROGRAM_ID, DEVNET_VAULT_PROGRAM_ID (+33 more)

### Community 11 - "Community 11"
Cohesion: 0.11
Nodes (54): acct(), add_forged_pool_side(), adv_fk01_forged_snapshot_supply_rejected_7018(), adv_fk02_scanner_cert_ttl_below_floor_rejected_6019(), adv_fk03_vault_share_config_violations_rejected_7004_7005(), AMM_LP_AMOUNT_OFF, anchor_disc(), Boot (+46 more)

### Community 12 - "Community 12"
Cohesion: 0.06
Nodes (45): receiptBody(), activity(), makeCandidate(), makeWhaleCandidate(), metadata(), NOW, passedResult(), reserves() (+37 more)

### Community 13 - "Community 13"
Cohesion: 0.14
Nodes (53): acct(), add_forged_pool_side(), AMM_LP_AMOUNT_OFF, anchor_disc(), bad_route_data_rejected(), Boot, BPS_DEN, build_genesis() (+45 more)

### Community 14 - "Community 14"
Cohesion: 0.07
Nodes (53): accountDiscriminator(), assembleOracleUpdateTransaction(), assertClusterIdentity(), assertConfig(), assertGovernanceAuthority(), buildEmergencyPauseIx(), buildPauseIx(), buildScannerInitializeIx() (+45 more)

### Community 15 - "Community 15"
Cohesion: 0.05
Nodes (26): build(), h(), artifact_payload(), Handler, log_payload(), make_zip(), make_zip_raw(), Server (+18 more)

### Community 16 - "Community 16"
Cohesion: 0.12
Nodes (50): AMM_ID, assert_err(), build_marker(), build_token_lock(), contradictory_evidence_empty_marker_with_lock_reverts(), CURRENT_LOCKED_AMOUNT, empty_nonexistent_lock_accounts_are_skipped(), forged_lock_id_reverts() (+42 more)

### Community 17 - "Community 17"
Cohesion: 0.03
Nodes (49): altTxSender(), AMM, [ANCHOR_PDA], APPROVED_IDS, APPROVED_MANIFEST, args, ATA_PROGRAM, boundaries (+41 more)

### Community 18 - "Community 18"
Cohesion: 0.11
Nodes (37): acct(), AMM_ERR_CALC_PNL, AMM_ERR_INSUFFICIENT_FUNDS, AMM_LP_AMOUNT_OFF, anchor_disc(), b58encode_pubkey(), default_salvage_opts(), ERR_ELIGIBILITY_CERT_EXPIRED (+29 more)

### Community 19 - "Community 19"
Cohesion: 0.18
Nodes (44): absent_ledger_with_attempted_exclusions_is_rejected(), acct(), closing_identity_holds_with_sinks_and_locks(), custody_ambiguity_fails_closed_without_override(), custody_marked_as_sink_is_a_misconfiguration(), custody_not_found_fails_closed(), custody_owner_override_resolves_ambiguity(), direct_sink_exclusions_without_a_ledger_are_rejected() (+36 more)

### Community 20 - "Community 20"
Cohesion: 0.12
Nodes (49): writer(), buildClaimLpProceedsIx(), buildEvaluatePoolPhase1Ix(), buildEvaluatePoolPhase2Ix(), buildInvalidateAnchorIx(), buildRecordLaunchPriceIx(), buildScannerEmergencyPauseIx(), buildScannerInitializeIx() (+41 more)

### Community 21 - "Community 21"
Cohesion: 0.08
Nodes (32): adv_dc03_orientation_ignores_non_mint_bytes(), adv_st01_split_fails_closed_on_invalid_sum(), adv_st02_single_lamport_conserves(), ALL_CRITERIA_MASK, amm_info_bytes(), assert_d7(), cap_clamps_config_to_hard_ceiling(), cap_uses_config_value_within_hard_ceiling() (+24 more)

### Community 22 - "Community 22"
Cohesion: 0.08
Nodes (31): ScannerProtocolConfig, VaultProtocolConfig, buildCertifyAndSalvage(), CertifyAndSalvageInput, CertifyAndSalvageOutput, CertifyAndSalvageIxs, ClaimLpProceedsInput, EvaluatePoolOutcome (+23 more)

### Community 23 - "Community 23"
Cohesion: 0.07
Nodes (41): concurrency, cancel-in-progress, group, env, ANCHOR_BUILD_SBF_ARCH, ANCHOR_VERSION, NODE_VERSION, PNPM_VERSION (+33 more)

### Community 24 - "Community 24"
Cohesion: 0.08
Nodes (35): failedSwap, swapV0Alt, swapV1Inner, swapV2InnerV1, swapV2Outer, COIN_VAULT, FakeCandidate, FIXTURE_DIR (+27 more)

### Community 25 - "Community 25"
Cohesion: 0.05
Nodes (44): concurrency, cancel-in-progress, group, defaults, if, runs-on, steps, run (+36 more)

### Community 26 - "Community 26"
Cohesion: 0.13
Nodes (44): adv_ap02_active_pool_boundary_is_exact(), adv_dc08_price_math_decimals_agnostic(), adv_ds04_dust_boundary_is_strict(), adv_ec05_min_tvl_boundary_is_inclusive(), adv_el06_no_upper_tvl_bound_pinned(), adv_ep10_epoch_gap_boundary_is_exact(), adv_fd03_zero_launch_price_refused_and_ordering_pinned(), adv_lk09_single_locked_lamport_refuses() (+36 more)

### Community 27 - "Community 27"
Cohesion: 0.07
Nodes (29): SnapshotError, ArtifactMismatch, CustodyAmbiguous, CustodyExcludedAsSink, CustodyNotFound, EmptySnapshot, InvariantViolated, LockOwnerIsCustody (+21 more)

### Community 28 - "Community 28"
Cohesion: 0.10
Nodes (34): sameBytes(), tryDecodeVaultAccount(), assertDiscriminator(), decodeClaimRecord(), decodeEligibilityAnchor(), decodeEligibilityCert(), decodeLaunchPrice(), decodePoolRegistry() (+26 more)

### Community 29 - "Community 29"
Cohesion: 0.10
Nodes (28): RAYDIUM_V4_AMM_INFO_SIZE, SPL_TOKEN_PROGRAM_ID, AUTHORITY, buildPool(), SCANNER_ID, uniquePublicKey(), VAULT_ID, encodeAmmInfo() (+20 more)

### Community 30 - "Community 30"
Cohesion: 0.08
Nodes (30): readReserves(), assertM1Sourcing(), assertM1SourcingForPool(), base58OrNull(), evaluateM1Sourcing(), isParsedPool(), M1SourcingAccepted, M1SourcingError (+22 more)

### Community 31 - "Community 31"
Cohesion: 0.08
Nodes (11): EligibilityCertIssued, EvaluatePoolPhase2, EvaluatePoolPhase2Params, handler(), handler(), RecordLaunchPrice, RecordLaunchPriceParams, evaluate_pool_phase_2() (+3 more)

### Community 32 - "Community 32"
Cohesion: 0.10
Nodes (21): buildScanner(), installSignalHandlers(), main(), observationToJson(), OpsWiring, parseArgs(), repoRootOf(), runForever() (+13 more)

### Community 33 - "Community 33"
Cohesion: 0.08
Nodes (15): PROTOCOL_SHARE_BPS_CEILING, EmergencyPause, handler(), ProtocolPauseChanged, handler(), Initialize, InitializeParams, handler() (+7 more)

### Community 34 - "Community 34"
Cohesion: 0.08
Nodes (17): GraveScannerV2, AlertManager, ComponentStatus, deriveReportedStatus(), HealthComponent, HealthComponentReport, HealthRegistry, HealthSnapshot (+9 more)

### Community 35 - "Community 35"
Cohesion: 0.10
Nodes (16): ArtifactHolder, artifactIntegrity(), ArtifactStore, buildArtifact(), DirectoryArtifactStore, MERKLE_ARTIFACT_SCHEMA, MerkleArtifact, tick() (+8 more)

### Community 36 - "Community 36"
Cohesion: 0.10
Nodes (33): accountSnapshot(), expectRevert(), applySimCompat(), bigIntSafe(), bigIntSafeReplacer(), createAndFillAlt(), customCodeFromErr(), errFamilyFromErr() (+25 more)

### Community 37 - "Community 37"
Cohesion: 0.09
Nodes (27): buildDirectShnumElf(), buildExtendedCountElf(), buildSbfElf(), ELF_MAGIC, encodeProgramAccount(), encodeProgramDataAccount(), rpcAccount(), fullState() (+19 more)

### Community 38 - "Community 38"
Cohesion: 0.13
Nodes (30): adv_lp00_honest_fixture_parses(), adv_lp01_missing_remaining_accounts_refused(), adv_lp02_foreign_vault_owner_refused(), adv_lp03_vault_mint_crosscheck_refused(), adv_lp04_foreign_lp_mint_owner_refused(), adv_lp05_wrong_pool_size_refused(), AMM_INFO_SIZE, build_synthetic_amm_info() (+22 more)

### Community 39 - "Community 39"
Cohesion: 0.06
Nodes (33): GraveScannerError, AmmAdapterUnimplemented, AnchorInvalidated, AnchorNotFound, AnchorNotStale, AttestationBindingMismatch, AttestationMissing, AttestationOracleMismatch (+25 more)

### Community 40 - "Community 40"
Cohesion: 0.17
Nodes (24): amm(), AMM_ID, CURRENT_LOCKED_AMOUNT, encode_lock(), InMemoryLocks, LOCK_GLOBAL_ID, LOCK_OWNER, LockedLpEvidence (+16 more)

### Community 41 - "Community 41"
Cohesion: 0.07
Nodes (19): APPROX_EPOCH_DURATION_SECONDS, DEFAULT_ANCHOR_STALENESS_SECONDS, DEFAULT_CERT_TTL_SECONDS, DEFAULT_INACTIVITY_SECONDS, DEFAULT_LP_BURN_DUST_THRESHOLD, DEFAULT_MIN_TVL_LAMPORTS, DEFAULT_PRICE_COLLAPSE_BPS, ELIGIBILITY_ANCHOR_SEED (+11 more)

### Community 42 - "Community 42"
Cohesion: 0.11
Nodes (15): parse(), PROGRAM_ID, account_at(), adv_cpi01_pool_key_mismatch_refused(), adv_cpi02_unknown_amm_owner_refused(), adv_cpi03_registered_stubs_refuse_with_6007(), adv_cpi04_price_math_fails_closed_on_zero_base(), extract_pool_data() (+7 more)

### Community 43 - "Community 43"
Cohesion: 0.19
Nodes (29): harness_mode(), harness_skip(), post_settlement_v4_pool_fixture(), settle_stale_v4_pnl_mark(), DUMMY_ELF, fresh_pool_with_zero_mark_is_untouched(), gate_probe(), harness_flag_flips_skip_into_failure() (+21 more)

### Community 44 - "Community 44"
Cohesion: 0.13
Nodes (15): OwnedAccount, SignatureStatusEntry, ByteWriter, ClaimFields, encodeClaim(), encodeReceipt(), encodeRegistry(), encodeVaultConfig() (+7 more)

### Community 45 - "Community 45"
Cohesion: 0.08
Nodes (29): @solana/spl-token@^0.4.6, @types/bn.js, dependencies, bn.js@^5.2.1, @solana/spl-token@^0.4.6, @solana/web3.js@^3.1.1, description, devDependencies (+21 more)

### Community 46 - "Community 46"
Cohesion: 0.10
Nodes (23): HARNESS_ENV, skip_or_fail!, stale_v4_pnl_mark_status(), synthetic_stale_v4_pool_fixture(), V4_AMM_COIN_DECIMALS_OFF, V4_AMM_NEED_TAKE_PNL_COIN_OFF, V4_AMM_NEED_TAKE_PNL_PC_OFF, V4_AMM_PC_DECIMALS_OFF (+15 more)

### Community 47 - "Community 47"
Cohesion: 0.17
Nodes (14): canonical_ordering_is_enforced_fail_closed(), compute_leaf(), depth_is_the_level_count_above_the_leaves(), entries(), entry(), hash_pair(), key(), leaf_preimage_is_40_bytes_sha256() (+6 more)

### Community 48 - "Community 48"
Cohesion: 0.08
Nodes (26): BPS_DENOMINATOR, CLAIM_RECORD_SEED, DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS, DEFAULT_LP_HOLDER_SHARE_BPS, DEFAULT_MAX_PRIORITY_FEE_CEILING_LAMPORTS, DEFAULT_MAX_SLIPPAGE_BPS, DEFAULT_PROTOCOL_SHARE_BPS, DEFAULT_SALVOR_SHARE_BPS (+18 more)

### Community 49 - "Community 49"
Cohesion: 0.07
Nodes (22): accountJson(), ammLp, args, ATA_PROGRAM, b64(), flagLines, holders, LP_MINT (+14 more)

### Community 50 - "Community 50"
Cohesion: 0.14
Nodes (24): asJson, [liveScannerPda, liveScannerBump], [liveVaultPda, liveVaultBump], rows, scannerProgramData, vaultProgramData, BPF_LOADER_UPGRADEABLE_PROGRAM_ID, configPda() (+16 more)

### Community 51 - "Community 51"
Cohesion: 0.09
Nodes (26): dependencies, bn.js@^5.2.1, @graveyield/ops@workspace:*, @graveyield/sdk@workspace:*, @solana/web3.js@^3.1.1, description, devDependencies, tsx@^4.19.0 (+18 more)

### Community 52 - "Community 52"
Cohesion: 0.09
Nodes (26): @graveyield/indexer@workspace:*, bin, graveyield-ops, dependencies, bn.js@^5.2.1, @graveyield/indexer@workspace:*, @graveyield/sdk@workspace:*, @solana/web3.js@^3.1.1 (+18 more)

### Community 53 - "Community 53"
Cohesion: 0.18
Nodes (18): apply_config_update(), assert_unchanged(), base_config(), cert_ttl_below_floor_reverts_6019_and_boundary_applies(), code_of(), handler(), multi_field_partial_assign_returns_6019_after_earlier_valid_assignments(), params() (+10 more)

### Community 54 - "Community 54"
Cohesion: 0.09
Nodes (10): ClaimRecord, .SEED, borsh_roundtrip_preserves_registry_state(), is_fully_claimed_boundary(), PoolRegistry, .SEED, registry(), remaining_lamports_saturates_at_zero() (+2 more)

### Community 55 - "Community 55"
Cohesion: 0.11
Nodes (16): makeObserver(), buildClaimRollups(), checkReceiptSums(), DecodedVaultAccount, PoolClaimRollup, shareMatches(), summarizeErr(), VaultAccount (+8 more)

### Community 56 - "Community 56"
Cohesion: 0.14
Nodes (17): ARTIFACT_FORMAT_VERSION, custody_method_str(), exclusion_reason_str(), CustodyMatchMethod, ExactBalanceMatch, ExplicitOverride, CustodyResolution, ExcludedBalance (+9 more)

### Community 57 - "Community 57"
Cohesion: 0.10
Nodes (23): description, devDependencies, eslint@10.16.0, eslint-config-prettier@10.1.8, prettier@3.10.2, @types/node@^24.19.4, typescript@^5.6.0, typescript-eslint@8.74.0 (+15 more)

### Community 58 - "Community 58"
Cohesion: 0.08
Nodes (24): if, name, runs-on, steps, strategy, jobs, analyze, language (+16 more)

### Community 59 - "Community 59"
Cohesion: 0.08
Nodes (24): permissions, runs-on, steps, concurrency, cancel-in-progress, group, GH_TOKEN, jobs (+16 more)

### Community 60 - "Community 60"
Cohesion: 0.09
Nodes (19): getWeb3, importSdk(), initWeb3(), readSlotHashesEntry(), args, connection, entries, verdict (+11 more)

### Community 61 - "Community 61"
Cohesion: 0.08
Nodes (24): GraveVaultError, AmmCpiUnimplemented, AmmRedemptionFailed, BelowDustThreshold, ClaimAlreadyProcessed, DustAlreadySwept, DustNothingToSweep, EligibilityCertExpired (+16 more)

### Community 62 - "Community 62"
Cohesion: 0.09
Nodes (22): description, devDependencies, tsx@^4.19.0, @types/node@^24.19.4, typescript@^5.6.0, engines, node, tsx (+14 more)

### Community 63 - "Community 63"
Cohesion: 0.23
Nodes (15): duplicate_and_conflicting_entries_are_rejected(), empty_entry_list_is_a_valid_explicit_empty_ledger(), entry_json(), entry_mint_must_match_the_ledger_mint(), identity_binding_rejects_foreign_pool_amm_or_mint(), input_digest_binds_the_exact_bytes(), key(), ledger_json() (+7 more)

### Community 64 - "Community 64"
Cohesion: 0.09
Nodes (21): concurrency, cancel-in-progress, group, DEVNET_RPC_URL, jobs, smoke, name, on (+13 more)

### Community 65 - "Community 65"
Cohesion: 0.10
Nodes (21): dependencies, bs58@^6.0.0, @graveyield/sdk@workspace:*, @solana/web3.js@^3.1.1, tweetnacl@^1.0.3, tweetnacl, @solana/web3.js, bs58 (+13 more)

### Community 66 - "Community 66"
Cohesion: 0.11
Nodes (13): ammInfoBytes(), COIN_VAULT, FakeActivityRpc, FakeRpcWithTx, FakeSig, NOW_SEC, PC_VAULT, POOL (+5 more)

### Community 67 - "Community 67"
Cohesion: 0.15
Nodes (13): AnchorSwept, code_of(), configured_window_above_floor_widens_monotonically(), configured_window_below_floor_is_clamped_up(), EPOCH, handler(), MIN_EPOCHS, sweep_boundary_is_strict_inequality() (+5 more)

### Community 68 - "Community 68"
Cohesion: 0.19
Nodes (18): check_build_toolchain_version(), check_cluster_identity(), check_deploy_cli(), expected_genesis(), manifest_field(), pin_platform_tools(), require_node(), run_bounded_provenance_check() (+10 more)

### Community 69 - "Community 69"
Cohesion: 0.14
Nodes (18): DEVNET_GENESIS_HASH, buildsInLog(), deploysInLog(), DEVNET_DIR, keypairReadsInLog(), makePlatformToolsFixture(), makeRepo(), NEEDED_BINS (+10 more)

### Community 70 - "Community 70"
Cohesion: 0.28
Nodes (15): SnapshotBuilder, SnapshotRequest, acct(), burned_lp_needs_no_exclusion_entry(), entries_feed_grave_vault_compute_leaf_byte_for_byte(), Fixture, fixture(), full_ledger_covers_every_token_of_supply() (+7 more)

### Community 71 - "Community 71"
Cohesion: 0.14
Nodes (7): Alert, AlertSeverity, AlertSink, composeAlertSinks(), ConsoleAlertSink, JsonlAlertSink, WebhookAlertSink

### Community 72 - "Community 72"
Cohesion: 0.19
Nodes (13): ORCA_WHIRLPOOL_PROGRAM_ID, PUMP_SWAP_PROGRAM_ID, RAYDIUM_CLMM_PROGRAM_ID, dispatch_remove_liquidity(), RemoveLiquidityInput, RemoveLiquidityOutput, PROGRAM_ID, remove_liquidity() (+5 more)

### Community 73 - "Community 73"
Cohesion: 0.27
Nodes (16): alice(), bob(), carol(), compute_leaf(), dave(), empty_proof_verifies_leaf_as_root(), holder_set_strategy(), leaf_differs_when_balance_differs() (+8 more)

### Community 74 - "Community 74"
Cohesion: 0.18
Nodes (15): add_elf(), add_elf_from(), load_manifest_from(), required_elfs_registered(), required_elfs_registered_from(), absent_manifest_is_none_not_an_error(), assert_unreadable_elf_fails_loudly(), corrupt_manifest_fails_loudly_in_both_workflows() (+7 more)

### Community 75 - "Community 75"
Cohesion: 0.21
Nodes (15): PostSettlementDelta, SyntheticStaleDelta, FixtureDelta, None, PostSettlement, SyntheticStale, forged_token_account(), ForkHarness (+7 more)

### Community 76 - "Community 76"
Cohesion: 0.15
Nodes (5): DustSwept, handler(), SweepDust, SweepDustParams, sweep_dust()

### Community 77 - "Community 77"
Cohesion: 0.10
Nodes (19): canonical_repository_references, decision_disposition, decision_id, generated_at_utc, included_artifacts, included_file_count, independent_external_assessment, provider (+11 more)

### Community 78 - "Community 78"
Cohesion: 0.18
Nodes (16): checkElfProvenance(), assertShnumNotReserved(), assertShstrndxNotReserved(), indexOfBytes(), main(), NS3_LEGACY_IDS, parseArgs(), parseElf64Sections() (+8 more)

### Community 79 - "Community 79"
Cohesion: 0.16
Nodes (18): programDataPda(), pdB58(), BPF_LOADER_UPGRADEABLE, ELF64_PHENTSIZE, extractElfPayload(), FORBIDDEN_FLAGS, initialProgramReport(), main() (+10 more)

### Community 80 - "Community 80"
Cohesion: 0.10
Nodes (20): compilerOptions, declaration, declarationMap, esModuleInterop, exactOptionalPropertyTypes, forceConsistentCasingInFileNames, isolatedModules, lib (+12 more)

### Community 81 - "Community 81"
Cohesion: 0.15
Nodes (8): ByteWriter, AccountDiscBytes, buildTree(), canonical(), encClaim(), encReceipt(), encRegistry(), prefixDisc()

### Community 82 - "Community 82"
Cohesion: 0.11
Nodes (18): name, runs-on, steps, jobs, cargo-lockfile, name, on, workflow_dispatch (+10 more)

### Community 83 - "Community 83"
Cohesion: 0.11
Nodes (16): RAYDIUM_V4_INSTRUCTION_TAG_WITHDRAW, RAYDIUM_V4_WITHDRAW_REMAINING_ACCOUNTS_REQUIRED, AMM_AUTHORITY, AMM_COIN_VAULT, AMM_OPEN_ORDERS, AMM_PC_VAULT, AMM_TARGET_ORDERS, MARKET (+8 more)

### Community 84 - "Community 84"
Cohesion: 0.14
Nodes (15): disc(), encodeScannerConfig(), encodeVaultConfig(), execFileP, handleRpc(), HERE, LOADER, PD_SCANNER (+7 more)

### Community 85 - "Community 85"
Cohesion: 0.17
Nodes (17): accountDiscriminator(), decodeScannerConfig(), decodeVaultConfig(), EXPECTED_SCANNER_DEFAULTS, EXPECTED_VAULT_DEFAULTS, main(), parseArgs(), parseProgramAccount() (+9 more)

### Community 86 - "Community 86"
Cohesion: 0.15
Nodes (8): Phase, One, Two, EligibilityAnchorWritten, EvaluatePoolPhase1, EvaluatePoolPhase1Params, handler(), evaluate_pool_phase_1()

### Community 87 - "Community 87"
Cohesion: 0.11
Nodes (17): canonical_repository_references, decision_disposition, decision_id, detached_exercise_attestation_record_digest_sha256, exercise_manifest_sha256, frozen_input_provenance_mapping, generated_at_utc, included_artifacts (+9 more)

### Community 88 - "Community 88"
Cohesion: 0.17
Nodes (5): ClaimLpProceeds, ClaimLpProceedsParams, handler(), LpClaimProcessed, claim_lp_proceeds()

### Community 89 - "Community 89"
Cohesion: 0.23
Nodes (13): acct(), artifact_json_round_trip_stays_verifiable(), every_proof_verifies_against_the_on_chain_verifier(), json_tampering_is_caught_by_integrity_and_by_the_chain(), key(), key_i(), leaves_match_grave_vault_compute_leaf(), lock() (+5 more)

### Community 90 - "Community 90"
Cohesion: 0.17
Nodes (7): borsh_roundtrip_preserves_reissue_state(), cert(), EligibilityCert, .SEED, is_expired_boundary_is_inclusive(), live_cert_is_not_expired(), zeroed_fresh_account_is_reissuable()

### Community 92 - "Community 92"
Cohesion: 0.13
Nodes (14): patterns, codeql-action, dependency-name, update-types, interval, updates, directory, groups (+6 more)

### Community 93 - "Community 93"
Cohesion: 0.20
Nodes (10): completeReporting(), COMPONENT_CLASSIFICATION, DOES_NOT_PROVE, esc(), PROVES, renderSummary(), w1ExitStatus(), writeSummaryFiles() (+2 more)

### Community 94 - "Community 94"
Cohesion: 0.23
Nodes (13): AMM, b58encode(), __dirname, getAccount(), getProgramElf(), loadPool(), main(), ORIENTATION_POOL_CANDIDATES (+5 more)

### Community 95 - "Community 95"
Cohesion: 0.14
Nodes (13): SNAPSHOTTER_RPC_URL, jobs, preflight, name, on, workflow_dispatch, permissions, name (+5 more)

### Community 96 - "Community 96"
Cohesion: 0.14
Nodes (14): @solana/web3.js, @types/node, minimatch, @solana/web3.js, stream-json, toml, @types/bn.js, @types/node (+6 more)

### Community 98 - "Community 98"
Cohesion: 0.15
Nodes (13): scripts, anchor:build, anchor:test, build, check:toolchain, fmt:rust, fmt:rust:check, fmt:ts (+5 more)

### Community 99 - "Community 99"
Cohesion: 0.26
Nodes (8): checkProvenance(), DEFAULT_MANIFEST_PATH, loadProvenanceManifest(), main(), parseArgs(), PROVENANCE_SCHEMA, REQUIRED_SBPF, sha256File()

### Community 100 - "Community 100"
Cohesion: 0.21
Nodes (10): buildFixtures(), createProgramAddress(), findPda(), HERE, nonceLe(), PREPARE, RAYDIUM, REPO_ROOT (+2 more)

### Community 102 - "Community 102"
Cohesion: 0.23
Nodes (6): anchor(), borsh_roundtrip_preserves_anchor_state(), EligibilityAnchor, .SEED, is_complete_matches_all_criteria_mask(), is_invalidated_predicate_matches_field()

### Community 103 - "Community 103"
Cohesion: 0.26
Nodes (5): AnchorInvalidated, handler(), InvalidateAnchor, InvalidateAnchorParams, invalidate_anchor()

### Community 104 - "Community 104"
Cohesion: 0.20
Nodes (12): steps, name, runs-on, steps, doc-links-lint, sdk-sync-check, name, runs-on (+4 more)

### Community 105 - "Community 105"
Cohesion: 0.17
Nodes (12): ACTUAL_REF, EXPECTED_REF, PRODUCER_COMMIT, RUN_ATTEMPT, RUN_ID, SNAP_AMM, SNAP_COMMITMENT, SNAP_LP_MINT (+4 more)

### Community 106 - "Community 106"
Cohesion: 0.21
Nodes (12): steps, BASE_SHA, EVENT_NAME, HEAD_SHA, RPC_URL, steps, env, id (+4 more)

### Community 107 - "Community 107"
Cohesion: 0.18
Nodes (10): concurrency, cancel-in-progress, group, env, NODE_VERSION, RUST_TOOLCHAIN, SOLANA_VERSION, name (+2 more)

### Community 108 - "Community 108"
Cohesion: 0.18
Nodes (4): DRIVER, FIX, HERE, REPO_ROOT

### Community 109 - "Community 109"
Cohesion: 0.31
Nodes (4): failFast(), stage(), waitUntilEpoch(), RunReport

### Community 110 - "Community 110"
Cohesion: 0.33
Nodes (9): gitMeta(), git(), gitOut(), gitProvenance(), sanitizeRemoteUrl(), UNAVAILABLE_BASE, git(), makeRepo() (+1 more)

### Community 111 - "Community 111"
Cohesion: 0.44
Nodes (6): AdversaryCase, BatteryLayer, CASES, THREAT_CLASSES, ThreatClass, VerdictKind

### Community 112 - "Community 112"
Cohesion: 0.22
Nodes (7): compilerOptions, outDir, rootDir, exclude, extends, include, exclude

### Community 113 - "Community 113"
Cohesion: 0.28
Nodes (4): EmergencyPause, handler(), ProtocolPauseChanged, emergency_pause()

### Community 114 - "Community 114"
Cohesion: 0.50
Nodes (7): archive_safe(), die(), expected_inner(), http(), json_ok(), copy_out_run_artifacts.sh script, zip_ok()

### Community 115 - "Community 115"
Cohesion: 0.25
Nodes (8): DEVNET_RPC_URL, GITHUB_TOKEN, SALVOR_SYNC_TOKEN, ts-build-and-test, env, name, runs-on, steps

### Community 116 - "Community 116"
Cohesion: 0.25
Nodes (8): with, components, if-no-files-found, name, node-version, path, retention-days, toolchain

### Community 117 - "Community 117"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 118 - "Community 118"
Cohesion: 0.25
Nodes (8): with, fetch-depth, if-no-files-found, name, node-version, path, retention-days, toolchain

### Community 119 - "Community 119"
Cohesion: 0.29
Nodes (7): pool, on, workflow_dispatch, description, required, type, inputs

### Community 120 - "Community 120"
Cohesion: 0.29
Nodes (7): snapshot, name, runs-on, steps, name, run, uses

### Community 121 - "Community 121"
Cohesion: 0.29
Nodes (7): on, pull_request, schedule, workflow_dispatch, branches, types, cron

### Community 122 - "Community 122"
Cohesion: 0.29
Nodes (6): compilerOptions, outDir, rootDir, exclude, extends, include

### Community 123 - "Community 123"
Cohesion: 0.29
Nodes (6): compilerOptions, outDir, rootDir, exclude, extends, include

### Community 124 - "Community 124"
Cohesion: 0.29
Nodes (6): compilerOptions, outDir, rootDir, exclude, extends, include

### Community 125 - "Community 125"
Cohesion: 0.33
Nodes (6): with, if-no-files-found, name, path, retention-days, toolchain

### Community 126 - "Community 126"
Cohesion: 0.33
Nodes (6): name, outputs, runs-on, jobs, changes, fork_relevant

### Community 127 - "Community 127"
Cohesion: 0.33
Nodes (6): if, name, needs, runs-on, timeout-minutes, fork-harness

### Community 128 - "Community 128"
Cohesion: 0.33
Nodes (4): NaclSign, NaclSignKeyPair, tweetnacl, Nacl

### Community 129 - "Community 129"
Cohesion: 0.33
Nodes (6): scripts, build, clean, start, test, typecheck

### Community 130 - "Community 130"
Cohesion: 0.53
Nodes (3): classifyReconciliation(), expectedLegs(), REMAINDER_LEGS

### Community 132 - "Community 132"
Cohesion: 0.40
Nodes (5): name, runs-on, timeout-minutes, jobs, anchor-build

### Community 133 - "Community 133"
Cohesion: 0.40
Nodes (5): name, runs-on, steps, copyout-tooling-tests, uses

### Community 134 - "Community 134"
Cohesion: 0.40
Nodes (5): description, options, required, type, commitment

### Community 135 - "Community 135"
Cohesion: 0.60
Nodes (4): FORK_PATH_REGEX, run(), classify_fork_changes.sh script, skip()

### Community 136 - "Community 136"
Cohesion: 0.70
Nodes (4): check(), pr_commit(), classify_fork_changes_test.sh script, stub_check()

### Community 137 - "Community 137"
Cohesion: 0.40
Nodes (5): scripts, build, clean, test, typecheck

### Community 138 - "Community 138"
Cohesion: 0.50
Nodes (4): name, runs-on, steps, docs-schema-lint

### Community 139 - "Community 139"
Cohesion: 0.50
Nodes (4): rust-clippy, name, runs-on, steps

### Community 140 - "Community 140"
Cohesion: 0.50
Nodes (4): rust-fmt, name, runs-on, steps

### Community 141 - "Community 141"
Cohesion: 0.50
Nodes (4): rust-host-tests, name, runs-on, steps

### Community 142 - "Community 142"
Cohesion: 0.50
Nodes (4): terminology-lint, name, runs-on, steps

### Community 143 - "Community 143"
Cohesion: 0.50
Nodes (4): ts-lint, name, runs-on, steps

### Community 144 - "Community 144"
Cohesion: 0.50
Nodes (4): ts-typecheck, name, runs-on, steps

### Community 145 - "Community 145"
Cohesion: 0.50
Nodes (4): description, required, type, amm

### Community 146 - "Community 146"
Cohesion: 0.50
Nodes (4): lp_mint, description, required, type

### Community 147 - "Community 147"
Cohesion: 0.50
Nodes (4): sink_ledger, description, required, type

### Community 148 - "Community 148"
Cohesion: 0.50
Nodes (3): printWidth, tabWidth, trailingComma

### Community 149 - "Community 149"
Cohesion: 0.50
Nodes (4): TargetOrdersMode, PostSettlement, SyntheticStale, Untouched

## Knowledge Gaps
- **103 isolated node(s):** `FORK_PATH_REGEX`, `PostSettlement`, `SyntheticStale`, `Untouched`, `PATH` (+98 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 1565 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PROGRAM_ID` connect `Community 38` to `Community 1`, `Community 4`, `Community 6`, `Community 72`, `Community 8`, `Community 11`, `Community 13`, `Community 18`, `Community 83`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **What connects `FORK_PATH_REGEX`, `PostSettlement`, `SyntheticStale` to the rest of the system?**
  _103 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.026855713094245205 - nodes in this community are weakly interconnected._
- **Why does `bs58` connect `Community 65` to `Community 10`, `Community 62`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.06885178313749743 - nodes in this community are weakly interconnected._
- **Why does `TokenAccountSnapshot` connect `Community 27` to `Community 1`, `Community 4`, `Community 70`, `Community 7`, `Community 9`, `Community 19`, `Community 56`, `Community 89`?**
  _High betweenness centrality (0.026) - this node is a cross-community bridge._
- **Should `Community 2` be split into smaller, more focused modules?**
  _Cohesion score 0.030212234706616728 - nodes in this community are weakly interconnected._