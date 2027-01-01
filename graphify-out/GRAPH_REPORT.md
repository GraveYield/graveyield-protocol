# Graph Report - graveyield-protocol  (2026-12-29)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 4810 nodes · 12074 edges · 183 communities (164 shown, 19 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 420 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a9aa2571`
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
- Community 158
- Community 159
- Community 160
- Community 161
- Community 162
- Community 163
- Community 164
- Community 165
- Community 166
- Community 167
- Community 168
- Community 169
- Community 170
- Community 171
- Community 172
- Community 173
- Community 174
- Community 175
- Community 176
- Community 177
- Community 179
- Community 180

## God Nodes (most connected - your core abstractions)
1. `SnapshotError` - 82 edges
2. `GraveScannerError` - 57 edges
3. `GraveVaultError` - 50 edges
4. `key()` - 43 edges
5. `build_genesis()` - 35 edges
6. `load_manifest()` - 32 edges
7. `ProtocolConfig` - 31 edges
8. `SnapshotArtifact` - 30 edges
9. `sealed_provenance_artifact()` - 29 edges
10. `scannerProtocolConfigPda()` - 28 edges

## Surprising Connections (you probably didn't know these)
- `typescript@^5.6.0` --declares--> `typescript`  [EXTRACTED]
  indexer/package.json → package.json
- `@types/node@^24.19.4` --declares--> `@types/node`  [EXTRACTED]
  adversary/package.json → package.json
- `@types/node@^24.19.4` --declares--> `@types/node`  [EXTRACTED]
  ops/package.json → package.json
- `@types/node@^24.19.4` --declares--> `@types/node`  [EXTRACTED]
  sdk/package.json → package.json
- `root_and_proofs_match_the_fork_suite_three_leaf_recipe()` --calls--> `hash_pair()`  [INFERRED]
  snapshotter/tests/merkle.rs → programs/grave-vault/tests/settlement_economics_fork.rs

## Import Cycles
- 1-file cycle: `snapshotter/src/artifact.rs -> snapshotter/src/artifact.rs`
- 1-file cycle: `programs/grave-vault/src/cpi/raydium_v4.rs -> programs/grave-vault/src/cpi/raydium_v4.rs`
- 2-file cycle: `snapshotter/src/artifact.rs -> snapshotter/src/lib.rs -> snapshotter/src/artifact.rs`
- 2-file cycle: `snapshotter/src/lib.rs -> snapshotter/src/locked.rs -> snapshotter/src/lib.rs`
- 2-file cycle: `snapshotter/src/lib.rs -> snapshotter/src/sink_ledger.rs -> snapshotter/src/lib.rs`
- 2-file cycle: `snapshotter/src/builder.rs -> snapshotter/src/lib.rs -> snapshotter/src/builder.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/update_protocol_config.rs -> programs/grave-scanner/src/state/pending_config_update.rs -> programs/grave-scanner/src/instructions/update_protocol_config.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/governance.rs -> programs/grave-scanner/src/instructions/mod.rs -> programs/grave-scanner/src/instructions/governance.rs`
- 2-file cycle: `programs/grave-vault/src/attestation.rs -> programs/grave-vault/src/instructions/salvage_pool.rs -> programs/grave-vault/src/attestation.rs`
- 2-file cycle: `programs/grave-vault/src/instructions/governance.rs -> programs/grave-vault/src/instructions/mod.rs -> programs/grave-vault/src/instructions/governance.rs`
- 2-file cycle: `programs/grave-vault/src/instructions/update_protocol_config.rs -> programs/grave-vault/src/state/pending_config_update.rs -> programs/grave-vault/src/instructions/update_protocol_config.rs`
- 2-file cycle: `programs/grave-vault/src/instructions/mod.rs -> programs/grave-vault/src/instructions/withdraw_protocol_treasury.rs -> programs/grave-vault/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-vault/src/instructions/mod.rs -> programs/grave-vault/src/instructions/update_protocol_config.rs -> programs/grave-vault/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-vault/src/instructions/mod.rs -> programs/grave-vault/src/instructions/salvage_pool.rs -> programs/grave-vault/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/mod.rs -> programs/grave-scanner/src/instructions/update_protocol_config.rs -> programs/grave-scanner/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/mod.rs -> programs/grave-scanner/src/instructions/record_launch_price.rs -> programs/grave-scanner/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/instructions/mod.rs -> programs/grave-scanner/src/instructions/sweep_stale_anchor.rs -> programs/grave-scanner/src/instructions/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/state/mod.rs -> programs/grave-scanner/src/state/pending_config_update.rs -> programs/grave-scanner/src/state/mod.rs`
- 2-file cycle: `programs/grave-scanner/src/state/mod.rs -> programs/grave-scanner/src/state/protocol_config.rs -> programs/grave-scanner/src/state/mod.rs`
- 2-file cycle: `programs/grave-vault/src/state/mod.rs -> programs/grave-vault/src/state/pending_config_update.rs -> programs/grave-vault/src/state/mod.rs`

## Communities (183 total, 19 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.08
Nodes (89): acct(), add_forged_pool_side(), adv_fk01_forged_snapshot_supply_rejected_7018(), adv_fk02_scanner_cert_ttl_below_floor_rejected_6019(), adv_fk03_vault_share_config_violations_rejected_7004_7005(), AMM_LP_AMOUNT_OFF, anchor_disc(), assert_no_pool_pdas() (+81 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (70): acct(), AMM_COIN_MINT_OFF, AMM_COIN_VAULT_OFF, AMM_LP_AMOUNT_OFF, AMM_LP_MINT_OFF, AMM_PC_MINT_OFF, AMM_PC_VAULT_OFF, anchor_disc() (+62 more)

### Community 2 - "Community 2"
Cohesion: 0.08
Nodes (83): acct(), AMM_COIN_MINT_OFF, AMM_COIN_VAULT_OFF, AMM_NEED_TAKE_PNL_COIN_OFF, AMM_NEED_TAKE_PNL_PC_OFF, AMM_PC_MINT_OFF, AMM_PC_VAULT_OFF, anchor_disc() (+75 more)

### Community 3 - "Community 3"
Cohesion: 0.07
Nodes (72): handler(), ProtocolTreasuryWithdrawn, treasury_withdrawal_enforces_rent_floor_and_destination_bounds(), validate_treasury_withdrawal(), WithdrawProtocolTreasury, withdraw_protocol_treasury(), acct(), add_forged_pool_side() (+64 more)

### Community 4 - "Community 4"
Cohesion: 0.07
Nodes (81): ATTESTATION_MSG_LEN, AttestationRef, binding_mismatch_base_mint_rejected(), binding_mismatch_pool_rejected(), binding_mismatch_price_rejected(), binding_mismatch_quote_mint_rejected(), build_lp_msg(), build_msg() (+73 more)

### Community 5 - "Community 5"
Cohesion: 0.11
Nodes (63): JupiterSwapInput, JupiterSwapOutput, swap(), acct(), add_forged_pool_side(), AMM_LP_AMOUNT_OFF, anchor_disc(), bad_route_data_rejected() (+55 more)

### Community 6 - "Community 6"
Cohesion: 0.05
Nodes (51): CacheEntry, ALL_CRITERIA_MASK, CRITERION_EPOCH_CONFIRMED, CRITERION_INACTIVITY, CRITERION_LP_NOT_BURNED, CRITERION_MIN_TVL, CRITERION_NO_LOCK, CRITERION_PRICE_COLLAPSE (+43 more)

### Community 7 - "Community 7"
Cohesion: 0.09
Nodes (74): writer(), CertifyAndSalvageIxs, ClaimLpProceedsInput, EvaluatePoolOutcome, RecordLaunchPriceInput, buildClaimLpProceedsIx(), buildEvaluatePoolPhase1Ix(), buildEvaluatePoolPhase2Ix() (+66 more)

### Community 8 - "Community 8"
Cohesion: 0.10
Nodes (65): load_manifest(), acct(), add_forged_pool_side(), AMM_LP_AMOUNT_OFF, anchor_disc(), Boot, BPS_DEN, build_genesis() (+57 more)

### Community 9 - "Community 9"
Cohesion: 0.05
Nodes (51): bytesEqual(), CANONICAL_C1_SCHEMA_VERSION, CanonicalC1Cluster, CanonicalC1DerivationCluster, CanonicalC1EvidenceBundle, CanonicalC1EvidenceError, CanonicalC1EvidenceProvider, CanonicalC1PoolIdentity (+43 more)

### Community 10 - "Community 10"
Cohesion: 0.03
Nodes (33): DEFAULT_MIN_DUMP_BYTES, dumpAndVerifyElf(), matchOnChainProgramData(), SBF_E_MACHINES, tail(), validateSbfElfBytes(), args, DRIVER_DIR (+25 more)

### Community 11 - "Community 11"
Cohesion: 0.09
Nodes (54): a_genuine_v1_artifact_is_rejected_at_deserialization(), a_v1_labeled_v2_document_fails_the_explicit_version_gate(), a_v2_artifact_with_a_missing_provenance_section_cannot_verify_explicit_sinks(), acct(), ArtifactProvenance, compatibility_contract_still_verifies_the_provenance_less_sinkless_artifact(), custody_method_str(), decode_hex32() (+46 more)

### Community 12 - "Community 12"
Cohesion: 0.05
Nodes (47): SCANNER_PROTOCOL_CONFIG_DEFAULTS, VAULT_PROTOCOL_CONFIG_DEFAULTS, DEVNET_SCANNER_PROGRAM_ID, DEVNET_VAULT_PROGRAM_ID, assertM1Sourcing(), assertM1SourcingForPool(), base58OrNull(), evaluateM1Sourcing() (+39 more)

### Community 13 - "Community 13"
Cohesion: 0.04
Nodes (53): buildEd25519VerifyInstruction(), CUR_INSTRUCTION_INDEX, DeriveLastSwapEvidenceOptions, deriveLastSwapEvidenceV4(), ED25519_HEADER_LEN, ED25519_PROGRAM_ID, fetchCandidateTx(), fetchSlotHash() (+45 more)

### Community 14 - "Community 14"
Cohesion: 0.12
Nodes (54): AMM_ID, assert_err(), build_marker(), build_token_lock(), contradictory_evidence_empty_marker_with_lock_reverts(), CURRENT_LOCKED_AMOUNT, empty_nonexistent_lock_accounts_are_skipped(), forged_lock_id_reverts() (+46 more)

### Community 15 - "Community 15"
Cohesion: 0.07
Nodes (53): accountDiscriminator(), assembleOracleUpdateTransaction(), assertClusterIdentity(), assertConfig(), assertGovernanceAuthority(), buildEmergencyPauseIx(), buildPauseIx(), buildScannerInitializeIx() (+45 more)

### Community 16 - "Community 16"
Cohesion: 0.07
Nodes (50): ACTIVE_SCANNER_PROGRAM_ID, ACTIVE_VAULT_PROGRAM_ID, assertLiveForkEndpoint(), assertLocalForkGenesisHash(), assertLoopbackRpcUrl(), LOCAL_MAINNET_FORK_CLUSTER, stampLocalForkEvidence(), WSOL_MINT (+42 more)

### Community 17 - "Community 17"
Cohesion: 0.05
Nodes (26): build(), h(), artifact_payload(), Handler, log_payload(), make_zip(), make_zip_raw(), Server (+18 more)

### Community 18 - "Community 18"
Cohesion: 0.09
Nodes (49): assertDistinctTestnetIdentities(), assertNonDevnetPayer(), assertTestnetAuthorization(), assertTestnetGenesisHash(), assertTestnetRpcUrl(), BPF_LOADER_UPGRADEABLE_PROGRAM_ID, DEVNET_GENESIS_HASH, findProgramAddressSync() (+41 more)

### Community 19 - "Community 19"
Cohesion: 0.04
Nodes (47): AMM, [ANCHOR_PDA], APPROVED_IDS, APPROVED_MANIFEST, args, ATA_PROGRAM, boundaries, buildSalvageIx() (+39 more)

### Community 20 - "Community 20"
Cohesion: 0.05
Nodes (26): GraveScannerV2, CandidateQueue, M1QueueAdmission, ScoredCandidate, ammInfoBytes(), BASE_MINT, COIN_VAULT, getAccountInfo() (+18 more)

### Community 21 - "Community 21"
Cohesion: 0.19
Nodes (43): absent_ledger_with_attempted_exclusions_is_rejected(), acct(), closing_identity_holds_with_sinks_and_locks(), custody_ambiguity_fails_closed_without_override(), custody_marked_as_sink_is_a_misconfiguration(), custody_not_found_fails_closed(), custody_owner_override_resolves_ambiguity(), direct_sink_exclusions_without_a_ledger_are_rejected() (+35 more)

### Community 22 - "Community 22"
Cohesion: 0.06
Nodes (42): assertNotGraveYieldError(), DecodedGraveYieldError, decodeGraveYieldError(), decodeGraveYieldErrorCode(), ERROR_TABLE, ErrorMeta, extractCustomErrorCode(), safeJsonStringify() (+34 more)

### Community 23 - "Community 23"
Cohesion: 0.09
Nodes (39): MEME_MINT, buildClaimRollups(), checkReceiptSums(), DecodedVaultAccount, PoolClaimRollup, sameBytes(), shareMatches(), summarizeErr() (+31 more)

### Community 24 - "Community 24"
Cohesion: 0.12
Nodes (35): acct(), AMM_ERR_CALC_PNL, AMM_ERR_INSUFFICIENT_FUNDS, AMM_LP_AMOUNT_OFF, b58encode_pubkey(), default_salvage_opts(), ERR_ELIGIBILITY_CERT_EXPIRED, ERR_PREFLIGHT_FAILED (+27 more)

### Community 25 - "Community 25"
Cohesion: 0.10
Nodes (30): account_info_config(), account_info_config_pins_commitment_and_min_context_slot(), ACCOUNT_SIZE, amm(), AMOUNT_OFFSET, bytes_json(), commitment_parsing_accepts_only_claims_grade_levels(), ensure_claims_commitment() (+22 more)

### Community 26 - "Community 26"
Cohesion: 0.11
Nodes (44): redactRpcUrlForLogs(), assembleSwapInstructions(), assertValidPubkey(), B58_MAP, base58Decode(), base58Encode(), BPF_LOADER_OWNERS, BPS_DENOMINATOR (+36 more)

### Community 27 - "Community 27"
Cohesion: 0.07
Nodes (41): concurrency, cancel-in-progress, group, env, ANCHOR_BUILD_SBF_ARCH, ANCHOR_VERSION, NODE_VERSION, PNPM_VERSION (+33 more)

### Community 28 - "Community 28"
Cohesion: 0.07
Nodes (37): programDataPda(), NS3_LEGACY_IDS, buildDirectShnumElf(), buildExtendedCountElf(), buildSbfElf(), disc(), ELF_MAGIC, encodeProgramAccount() (+29 more)

### Community 29 - "Community 29"
Cohesion: 0.09
Nodes (38): checkElfProvenance(), checkProvenance(), DEFAULT_MANIFEST_PATH, loadProvenanceManifest(), main(), parseArgs(), PROVENANCE_SCHEMA, REQUIRED_SBPF (+30 more)

### Community 30 - "Community 30"
Cohesion: 0.11
Nodes (29): accept_authority_ix(), advance_clock_seconds(), anchor_disc(), cancel_authority_transfer_ix(), ed25519_id(), ed25519_verify_ix(), newest_slot_hash(), pending_config_update_pda() (+21 more)

### Community 31 - "Community 31"
Cohesion: 0.05
Nodes (45): concurrency, cancel-in-progress, group, defaults, if, permissions, runs-on, steps (+37 more)

### Community 32 - "Community 32"
Cohesion: 0.12
Nodes (41): adv_lp00_honest_fixture_parses(), adv_lp01_missing_remaining_accounts_refused(), adv_lp02_foreign_vault_owner_refused(), adv_lp03_vault_mint_crosscheck_refused(), adv_lp04_foreign_lp_mint_owner_refused(), adv_lp05_wrong_pool_size_refused(), AMM_INFO_SIZE, build_synthetic_amm_info() (+33 more)

### Community 33 - "Community 33"
Cohesion: 0.13
Nodes (44): adv_ap02_active_pool_boundary_is_exact(), adv_dc08_price_math_decimals_agnostic(), adv_ds04_dust_boundary_is_strict(), adv_ec05_min_tvl_boundary_is_inclusive(), adv_el06_no_upper_tvl_bound_pinned(), adv_ep10_epoch_gap_boundary_is_exact(), adv_fd03_zero_launch_price_refused_and_ordering_pinned(), adv_lk09_single_locked_lamport_refuses() (+36 more)

### Community 34 - "Community 34"
Cohesion: 0.12
Nodes (39): assertNotRetiredProgramId(), D5_FISHIN_WSOL_POOL, DEVNET_GENESIS_HASH, LocalForkGuardError, LOOPBACK_HOSTS, MAINNET_BETA_GENESIS_HASH, MAINNET_JUPITER_V6_PROGRAM_ID, MAINNET_RAYDIUM_V4_PROGRAM_ID (+31 more)

### Community 35 - "Community 35"
Cohesion: 0.06
Nodes (28): APPROX_EPOCH_DURATION_SECONDS, DEFAULT_ANCHOR_STALENESS_SECONDS, DEFAULT_CERT_TTL_SECONDS, DEFAULT_INACTIVITY_SECONDS, DEFAULT_LP_BURN_DUST_THRESHOLD, DEFAULT_MIN_TVL_LAMPORTS, DEFAULT_PRICE_COLLAPSE_BPS, DEFAULT_TIMELOCK_SECONDS (+20 more)

### Community 36 - "Community 36"
Cohesion: 0.07
Nodes (29): SnapshotError, ArtifactMismatch, CustodyAmbiguous, CustodyExcludedAsSink, CustodyNotFound, EmptySnapshot, InvariantViolated, LockOwnerIsCustody (+21 more)

### Community 37 - "Community 37"
Cohesion: 0.08
Nodes (21): createProgramAddress(), findPda(), MARKET, MARKET_PROGRAM, HolderEntry, buildPriorityFeePolicy(), computeOperationalMaxLamportsPerCu(), DEFAULT_MARGIN_RATIO (+13 more)

### Community 38 - "Community 38"
Cohesion: 0.10
Nodes (23): apply_config_update(), assert_unchanged(), base_config(), cancel_config_update(), CancelConfigUpdate, code_of(), ConfigUpdateCancelled, ConfigUpdateExecuted (+15 more)

### Community 39 - "Community 39"
Cohesion: 0.08
Nodes (29): ORCA_WHIRLPOOL_PROGRAM_ID, PUMP_SWAP_PROGRAM_ID, RAYDIUM_CLMM_PROGRAM_ID, RAYDIUM_V4_INSTRUCTION_TAG_WITHDRAW, RAYDIUM_V4_WITHDRAW_REMAINING_ACCOUNTS_REQUIRED, dispatch_remove_liquidity(), RemoveLiquidityInput, RemoveLiquidityOutput (+21 more)

### Community 40 - "Community 40"
Cohesion: 0.10
Nodes (30): activity(), makeCandidate(), makeWhaleCandidate(), metadata(), NOW, passedResult(), reserves(), THRESHOLDS (+22 more)

### Community 41 - "Community 41"
Cohesion: 0.08
Nodes (15): Phase, One, Two, EligibilityAnchorWritten, EvaluatePoolPhase1, EvaluatePoolPhase1Params, handler(), EligibilityCertIssued (+7 more)

### Community 42 - "Community 42"
Cohesion: 0.09
Nodes (29): add_elf(), add_elf_from(), fixtures_dir(), HARNESS_ENV, skip_or_fail!, required_elfs_registered(), required_elfs_registered_from(), stale_v4_pnl_mark_status() (+21 more)

### Community 43 - "Community 43"
Cohesion: 0.11
Nodes (21): EmergencyPause, handler(), ProtocolPauseChanged, accept_authority(), AcceptAuthority, apply_accept_authority(), apply_cancel_authority_transfer(), apply_propose_authority() (+13 more)

### Community 44 - "Community 44"
Cohesion: 0.10
Nodes (35): {
  AddressLookupTableProgram,
  ComputeBudgetProgram,
  Connection,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  Transaction,
  TransactionMessage,
  VersionedTransaction,
}, buildEligibilityCertAccountJson(), buildSplTokenAccountJson(), __dirname, ed25519Sign(), FAUCET_PORT, fetchJupiterDirectRaydiumSwap(), main() (+27 more)

### Community 45 - "Community 45"
Cohesion: 0.08
Nodes (29): ArtifactHolder, artifactIntegrity(), buildArtifact(), compareBytesLex(), loadRustSnapshotArtifactFile(), MERKLE_ARTIFACT_SCHEMA, MerkleArtifact, MerkleService (+21 more)

### Community 46 - "Community 46"
Cohesion: 0.06
Nodes (36): GraveScannerError, AmmAdapterUnimplemented, AnchorInvalidated, AnchorNotFound, AnchorNotStale, AttestationBindingMismatch, AttestationMissing, AttestationOracleMismatch (+28 more)

### Community 47 - "Community 47"
Cohesion: 0.12
Nodes (31): build_precompile_ix(), build_slot_hashes(), build_snapshot_msg(), build_vault_ix(), CUR_INSTRUCTION_INDEX, ED25519_HEADER_LEN, ED25519_PK_LEN, ED25519_PROGRAM_ID (+23 more)

### Community 48 - "Community 48"
Cohesion: 0.06
Nodes (34): @solana/spl-token@^0.4.6, @types/bn.js, dependencies, bn.js@^5.2.1, @solana/spl-token@^0.4.6, @solana/web3.js@^3.1.1, description, devDependencies (+26 more)

### Community 49 - "Community 49"
Cohesion: 0.06
Nodes (33): BPS_DENOMINATOR, CLAIM_RECORD_SEED, DEFAULT_JUPITER_DUST_THRESHOLD_LAMPORTS, DEFAULT_LP_HOLDER_SHARE_BPS, DEFAULT_MAX_PRIORITY_FEE_CEILING_LAMPORTS, DEFAULT_MAX_SLIPPAGE_BPS, DEFAULT_MIN_LP_BURN_BPS, DEFAULT_PROTOCOL_SHARE_BPS (+25 more)

### Community 50 - "Community 50"
Cohesion: 0.06
Nodes (35): GraveVaultError, AmmCpiUnimplemented, AmmRedemptionFailed, AuthorityTransferPending, BelowDustThreshold, ClaimAlreadyProcessed, DustAlreadySwept, DustNothingToSweep (+27 more)

### Community 51 - "Community 51"
Cohesion: 0.12
Nodes (16): VaultObserver, OwnedAccount, SignatureStatusEntry, ByteWriter, ClaimFields, encodeClaim(), encodeReceipt(), encodeRegistry() (+8 more)

### Community 52 - "Community 52"
Cohesion: 0.13
Nodes (21): apply_update(), base_cfg(), cancel_config_update(), CancelConfigUpdate, ConfigUpdateCancelled, ConfigUpdateExecuted, ConfigUpdateQueued, empty_params() (+13 more)

### Community 53 - "Community 53"
Cohesion: 0.11
Nodes (16): parse(), PROGRAM_ID, account_at(), adv_cpi01_pool_key_mismatch_refused(), adv_cpi02_unknown_amm_owner_refused(), adv_cpi03_registered_stubs_refuse_with_6007(), adv_cpi04_price_math_fails_closed_on_zero_base(), extract_pool_data() (+8 more)

### Community 54 - "Community 54"
Cohesion: 0.10
Nodes (26): adv_st01_split_fails_closed_on_invalid_sum(), adv_st02_single_lamport_conserves(), ALL_CRITERIA_MASK, assert_d7(), cap_clamps_config_to_hard_ceiling(), cap_uses_config_value_within_hard_ceiling(), compute_constant_product_wsol_out(), compute_implied_wsol_out() (+18 more)

### Community 55 - "Community 55"
Cohesion: 0.11
Nodes (22): ARTIFACT_FORMAT_VERSION, ArtifactAttribution, ArtifactCustody, ArtifactEntry, ArtifactExclusion, ArtifactLockedReport, deserialize(), serialize() (+14 more)

### Community 56 - "Community 56"
Cohesion: 0.19
Nodes (29): harness_mode(), harness_skip(), post_settlement_v4_pool_fixture(), settle_stale_v4_pnl_mark(), DUMMY_ELF, fresh_pool_with_zero_mark_is_untouched(), gate_probe(), harness_flag_flips_skip_into_failure() (+21 more)

### Community 57 - "Community 57"
Cohesion: 0.10
Nodes (26): execFileP, handleRpc(), HERE, LOADER, PD_SCANNER, PD_VAULT, runCli(), runCliNoUrl() (+18 more)

### Community 58 - "Community 58"
Cohesion: 0.07
Nodes (31): classifySwapCandidate(), CompiledInstructionView, NotEconomicSwapReason, RAYDIUM_V4_ADMIN_TAGS, RAYDIUM_V4_INITIALIZATION_TAGS, RAYDIUM_V4_LIQUIDITY_TAGS, RAYDIUM_V4_REMOVED_TAGS, RAYDIUM_V4_SWAP_TAG_NAMES (+23 more)

### Community 59 - "Community 59"
Cohesion: 0.17
Nodes (24): amm(), AMM_ID, CURRENT_LOCKED_AMOUNT, encode_lock(), InMemoryLocks, LOCK_GLOBAL_ID, LOCK_OWNER, LockedLpEvidence (+16 more)

### Community 60 - "Community 60"
Cohesion: 0.12
Nodes (29): {
  AddressLookupTableProgram,
  Connection,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionMessage,
  VersionedTransaction,
}, buildDummyPoolAccountJson(), buildEligibilityCertAccountJson(), __dirname, ed25519Sign(), FAUCET_PORT, main(), runRotationRound() (+21 more)

### Community 61 - "Community 61"
Cohesion: 0.11
Nodes (27): accountSnapshot(), expectRevert(), applySimCompat(), bigIntSafeReplacer(), customCodeFromErr(), errFamilyFromErr(), evaluateZeroMovement(), eventsFromLogs() (+19 more)

### Community 62 - "Community 62"
Cohesion: 0.10
Nodes (13): anchor(), borsh_roundtrip_preserves_anchor_state(), EligibilityAnchor, .SEED, is_complete_matches_all_criteria_mask(), is_invalidated_predicate_matches_field(), borsh_roundtrip_preserves_reissue_state(), cert() (+5 more)

### Community 63 - "Community 63"
Cohesion: 0.17
Nodes (14): canonical_ordering_is_enforced_fail_closed(), compute_leaf(), depth_is_the_level_count_above_the_leaves(), entries(), entry(), hash_pair(), key(), leaf_preimage_is_40_bytes_sha256() (+6 more)

### Community 64 - "Community 64"
Cohesion: 0.10
Nodes (14): AlertManager, ComponentStatus, deriveReportedStatus(), HealthComponent, HealthComponentReport, HealthRegistry, HealthSnapshot, overallStatus() (+6 more)

### Community 65 - "Community 65"
Cohesion: 0.07
Nodes (22): accountJson(), ammLp, args, ATA_PROGRAM, b64(), flagLines, holders, LP_MINT (+14 more)

### Community 66 - "Community 66"
Cohesion: 0.14
Nodes (24): asJson, [liveScannerPda, liveScannerBump], [liveVaultPda, liveVaultBump], rows, scannerProgramData, vaultProgramData, BPF_LOADER_UPGRADEABLE_PROGRAM_ID, configPda() (+16 more)

### Community 67 - "Community 67"
Cohesion: 0.09
Nodes (26): dependencies, bn.js@^5.2.1, @graveyield/ops@workspace:*, @graveyield/sdk@workspace:*, @solana/web3.js@^3.1.1, description, devDependencies, tsx@^4.19.0 (+18 more)

### Community 68 - "Community 68"
Cohesion: 0.09
Nodes (26): @graveyield/indexer@workspace:*, bin, graveyield-ops, dependencies, bn.js@^5.2.1, @graveyield/indexer@workspace:*, @graveyield/sdk@workspace:*, @solana/web3.js@^3.1.1 (+18 more)

### Community 69 - "Community 69"
Cohesion: 0.14
Nodes (17): composeAlertSinks(), installSignalHandlers(), main(), observationToJson(), OpsWiring, parseArgs(), repoRootOf(), runForever() (+9 more)

### Community 70 - "Community 70"
Cohesion: 0.17
Nodes (19): accept_authority(), AcceptAuthority, apply_accept_authority(), apply_cancel_authority_transfer(), apply_propose_authority(), AuthorityTransferAccepted, AuthorityTransferCancelled, AuthorityTransferProposed (+11 more)

### Community 71 - "Community 71"
Cohesion: 0.10
Nodes (14): ActivityIndexer, ammInfoBytes(), COIN_VAULT, FakeActivityRpc, FakeRpcWithTx, FakeSig, NOW_SEC, PC_VAULT (+6 more)

### Community 72 - "Community 72"
Cohesion: 0.10
Nodes (8): EmergencyPause, handler(), ProtocolPauseChanged, handler(), Initialize, InitializeParams, emergency_pause(), initialize()

### Community 73 - "Community 73"
Cohesion: 0.09
Nodes (10): ClaimRecord, .SEED, borsh_roundtrip_preserves_registry_state(), is_fully_claimed_boundary(), PoolRegistry, .SEED, registry(), remaining_lamports_saturates_at_zero() (+2 more)

### Community 74 - "Community 74"
Cohesion: 0.10
Nodes (23): description, devDependencies, eslint@10.16.0, eslint-config-prettier@10.1.8, prettier@3.10.2, @types/node@^24.19.4, typescript@^5.6.0, typescript-eslint@8.74.0 (+15 more)

### Community 75 - "Community 75"
Cohesion: 0.08
Nodes (24): if, name, runs-on, steps, strategy, jobs, analyze, language (+16 more)

### Community 76 - "Community 76"
Cohesion: 0.08
Nodes (24): permissions, runs-on, steps, concurrency, cancel-in-progress, group, GH_TOKEN, jobs (+16 more)

### Community 77 - "Community 77"
Cohesion: 0.19
Nodes (17): PostSettlementDelta, SyntheticStaleDelta, anchor_disc(), FixtureDelta, None, PostSettlement, SyntheticStale, forged_token_account() (+9 more)

### Community 78 - "Community 78"
Cohesion: 0.22
Nodes (16): governed_ledger(), duplicate_and_conflicting_entries_are_rejected(), empty_entry_list_is_a_valid_explicit_empty_ledger(), entry_json(), entry_mint_must_match_the_ledger_mint(), identity_binding_rejects_foreign_pool_amm_or_mint(), input_digest_binds_the_exact_bytes(), key() (+8 more)

### Community 79 - "Community 79"
Cohesion: 0.08
Nodes (16): acct(), base, BUILT, __dirname, end, HARNESS, start, verifyBody (+8 more)

### Community 80 - "Community 80"
Cohesion: 0.16
Nodes (14): Args, commitment_flag_is_required_and_strict(), commitment_from_flag(), hex(), key(), lock_evidence_flag_is_required_and_rpc_only(), lock_evidence_from_flag(), LockEvidenceMode (+6 more)

### Community 81 - "Community 81"
Cohesion: 0.09
Nodes (21): concurrency, cancel-in-progress, group, DEVNET_RPC_URL, jobs, smoke, name, on (+13 more)

### Community 82 - "Community 82"
Cohesion: 0.10
Nodes (17): getWeb3, initWeb3(), args, connection, entries, verdict, W3, args (+9 more)

### Community 83 - "Community 83"
Cohesion: 0.19
Nodes (18): check_build_toolchain_version(), check_cluster_identity(), check_deploy_cli(), expected_genesis(), manifest_field(), pin_platform_tools(), require_node(), run_bounded_provenance_check() (+10 more)

### Community 84 - "Community 84"
Cohesion: 0.14
Nodes (18): DEVNET_GENESIS_HASH, buildsInLog(), deploysInLog(), DEVNET_DIR, keypairReadsInLog(), makePlatformToolsFixture(), makeRepo(), NEEDED_BINS (+10 more)

### Community 85 - "Community 85"
Cohesion: 0.16
Nodes (12): ScannerProtocolConfig, VaultProtocolConfig, buildCertifyAndSalvage(), CertifyAndSalvageInput, CertifyAndSalvageOutput, GraveYieldClient, Phase1Input, Phase2Input (+4 more)

### Community 86 - "Community 86"
Cohesion: 0.28
Nodes (15): SnapshotBuilder, SnapshotRequest, acct(), burned_lp_needs_no_exclusion_entry(), entries_feed_grave_vault_compute_leaf_byte_for_byte(), Fixture, fixture(), full_ledger_covers_every_token_of_supply() (+7 more)

### Community 87 - "Community 87"
Cohesion: 0.15
Nodes (6): Alert, AlertSeverity, AlertSink, ConsoleAlertSink, JsonlAlertSink, WebhookAlertSink

### Community 88 - "Community 88"
Cohesion: 0.16
Nodes (13): AnchorSwept, code_of(), configured_window_above_floor_widens_monotonically(), configured_window_below_floor_is_clamped_up(), EPOCH, handler(), MIN_EPOCHS, sweep_boundary_is_strict_inequality() (+5 more)

### Community 89 - "Community 89"
Cohesion: 0.27
Nodes (16): alice(), bob(), carol(), compute_leaf(), dave(), empty_proof_verifies_leaf_as_root(), holder_set_strategy(), leaf_differs_when_balance_differs() (+8 more)

### Community 90 - "Community 90"
Cohesion: 0.13
Nodes (18): failedSwap, swapV0Alt, swapV1Inner, swapV2InnerV1, swapV2Outer, COIN_VAULT, POOL, shallowCloneResponse() (+10 more)

### Community 91 - "Community 91"
Cohesion: 0.16
Nodes (9): receiptBody(), ByteWriter, AccountDiscBytes, buildTree(), canonical(), encClaim(), encReceipt(), encRegistry() (+1 more)

### Community 92 - "Community 92"
Cohesion: 0.15
Nodes (5): DustSwept, handler(), SweepDust, SweepDustParams, sweep_dust()

### Community 93 - "Community 93"
Cohesion: 0.10
Nodes (19): canonical_repository_references, decision_disposition, decision_id, generated_at_utc, included_artifacts, included_file_count, independent_external_assessment, provider (+11 more)

### Community 94 - "Community 94"
Cohesion: 0.12
Nodes (19): dependencies, @graveyield/sdk@workspace:*, @solana/web3.js@^3.1.1, tweetnacl@^1.0.3, tweetnacl, @solana/web3.js, dependencies, @solana/web3.js@^3.1.1 (+11 more)

### Community 95 - "Community 95"
Cohesion: 0.15
Nodes (8): handler(), p1_2_launch_price_mints_accepts_memecoin_base_wsol_quote(), p1_2_launch_price_mints_rejects_inverted_wsol_base(), p1_2_launch_price_mints_rejects_non_wsol_and_both_wsol(), RecordLaunchPrice, RecordLaunchPriceParams, validate_launch_price_mints(), record_launch_price()

### Community 96 - "Community 96"
Cohesion: 0.21
Nodes (9): verifyArtifactInternally(), fakeSnapshotResult(), buildValidRustArtifact(), compareBytesLex(), compareBytes(), computeLeaf(), hashPair(), SnapshotMerkleTree (+1 more)

### Community 97 - "Community 97"
Cohesion: 0.17
Nodes (7): handler(), lazy_init_system_pda(), SalvagePool, SalvagePoolParams, sync_native_wsol(), transfer_from_vault_sol_holding(), salvage_pool()

### Community 98 - "Community 98"
Cohesion: 0.10
Nodes (20): compilerOptions, declaration, declarationMap, esModuleInterop, exactOptionalPropertyTypes, forceConsistentCasingInFileNames, isolatedModules, lib (+12 more)

### Community 99 - "Community 99"
Cohesion: 0.11
Nodes (18): name, runs-on, steps, jobs, cargo-lockfile, name, on, workflow_dispatch (+10 more)

### Community 100 - "Community 100"
Cohesion: 0.12
Nodes (18): bs58@^6.0.0, description, devDependencies, tsx@^4.19.0, @types/node@^24.19.4, typescript@^5.6.0, engines, node (+10 more)

### Community 101 - "Community 101"
Cohesion: 0.11
Nodes (17): canonical_repository_references, decision_disposition, decision_id, detached_exercise_attestation_record_digest_sha256, exercise_manifest_sha256, frozen_input_provenance_mapping, generated_at_utc, included_artifacts (+9 more)

### Community 102 - "Community 102"
Cohesion: 0.17
Nodes (15): FakeCandidate, FIXTURE_DIR, LoadedTx, loadTxFixture(), PC_VAULT, RawFixture, readRawFixture(), RecordedTxFetch (+7 more)

### Community 103 - "Community 103"
Cohesion: 0.23
Nodes (13): acct(), artifact_json_round_trip_stays_verifiable(), every_proof_verifies_against_the_on_chain_verifier(), json_tampering_is_caught_by_integrity_and_by_the_chain(), key(), key_i(), leaves_match_grave_vault_compute_leaf(), lock() (+5 more)

### Community 104 - "Community 104"
Cohesion: 0.18
Nodes (5): ClaimLpProceeds, ClaimLpProceedsParams, handler(), LpClaimProcessed, claim_lp_proceeds()

### Community 106 - "Community 106"
Cohesion: 0.13
Nodes (14): patterns, codeql-action, dependency-name, update-types, interval, updates, directory, groups (+6 more)

### Community 107 - "Community 107"
Cohesion: 0.20
Nodes (7): IndexerService, tick(), hasOnPath(), ScenarioCheck, ScenarioReport, ScenarioRunner, ScenarioRunnerOptions

### Community 108 - "Community 108"
Cohesion: 0.21
Nodes (11): load_manifest_from(), absent_manifest_is_none_not_an_error(), assert_unreadable_elf_fails_loudly(), corrupt_manifest_fails_loudly_in_both_workflows(), missing_required_elf_is_reported_as_failure_not_success(), present_elf_registers_and_required_set_is_all_or_nothing(), ScratchDir, unreadable_manifest_fails_loudly_and_is_not_absence() (+3 more)

### Community 109 - "Community 109"
Cohesion: 0.20
Nodes (10): completeReporting(), COMPONENT_CLASSIFICATION, DOES_NOT_PROVE, esc(), PROVES, renderSummary(), w1ExitStatus(), writeSummaryFiles() (+2 more)

### Community 110 - "Community 110"
Cohesion: 0.23
Nodes (13): AMM, b58encode(), __dirname, getAccount(), getProgramElf(), loadPool(), main(), ORIENTATION_POOL_CANDIDATES (+5 more)

### Community 111 - "Community 111"
Cohesion: 0.14
Nodes (13): SNAPSHOTTER_RPC_URL, jobs, preflight, name, on, workflow_dispatch, permissions, name (+5 more)

### Community 112 - "Community 112"
Cohesion: 0.14
Nodes (14): @solana/web3.js, @types/node, minimatch, @solana/web3.js, stream-json, toml, @types/bn.js, @types/node (+6 more)

### Community 113 - "Community 113"
Cohesion: 0.14
Nodes (14): scripts, anchor:build, anchor:test, build, check:toolchain, fmt:rust, fmt:rust:check, fmt:ts (+6 more)

### Community 115 - "Community 115"
Cohesion: 0.21
Nodes (10): buildFixtures(), createProgramAddress(), findPda(), HERE, nonceLe(), PREPARE, RAYDIUM, REPO_ROOT (+2 more)

### Community 117 - "Community 117"
Cohesion: 0.26
Nodes (5): AnchorInvalidated, handler(), InvalidateAnchor, InvalidateAnchorParams, invalidate_anchor()

### Community 118 - "Community 118"
Cohesion: 0.17
Nodes (11): directory, $schema, site, structure, title, content, default, key (+3 more)

### Community 119 - "Community 119"
Cohesion: 0.20
Nodes (12): steps, name, runs-on, steps, copyout-tooling-tests, m1-fork-tooling-and-evidence, name, runs-on (+4 more)

### Community 120 - "Community 120"
Cohesion: 0.17
Nodes (12): DEVNET_RPC_URL, GITHUB_TOKEN, SALVOR_SYNC_TOKEN, sdk-sync-check, ts-build-and-test, name, runs-on, steps (+4 more)

### Community 121 - "Community 121"
Cohesion: 0.17
Nodes (12): ACTUAL_REF, EXPECTED_REF, PRODUCER_COMMIT, RUN_ATTEMPT, RUN_ID, SNAP_AMM, SNAP_COMMITMENT, SNAP_LP_MINT (+4 more)

### Community 122 - "Community 122"
Cohesion: 0.21
Nodes (12): steps, BASE_SHA, EVENT_NAME, HEAD_SHA, RPC_URL, steps, env, id (+4 more)

### Community 123 - "Community 123"
Cohesion: 0.27
Nodes (4): makeObserver(), quietWiring(), world(), harness()

### Community 124 - "Community 124"
Cohesion: 0.18
Nodes (10): concurrency, cancel-in-progress, group, env, NODE_VERSION, RUST_TOOLCHAIN, SOLANA_VERSION, name (+2 more)

### Community 125 - "Community 125"
Cohesion: 0.42
Nodes (9): archive_safe(), die(), expected_inner(), extract_and_validate_redirect_url(), http(), http_download_zip(), json_ok(), copy_out_run_artifacts.sh script (+1 more)

### Community 126 - "Community 126"
Cohesion: 0.29
Nodes (10): altTxSender(), bigIntSafe(), confirmSig(), createAndFillAlt(), IDS, sendTx(), buildRegisterOracleIx(), configPda() (+2 more)

### Community 127 - "Community 127"
Cohesion: 0.31
Nodes (4): failFast(), stage(), waitUntilEpoch(), RunReport

### Community 128 - "Community 128"
Cohesion: 0.33
Nodes (9): gitMeta(), git(), gitOut(), gitProvenance(), sanitizeRemoteUrl(), UNAVAILABLE_BASE, git(), makeRepo() (+1 more)

### Community 129 - "Community 129"
Cohesion: 0.29
Nodes (8): leaked_account(), PoolSalvaged, read_pool_reserves(), read_token_amount(), route_vetting_allows_legitimate_route_and_rejects_foreign_vault_accounts(), SalvageCompleted, spl_token_account_bytes(), vet_jupiter_route_accounts()

### Community 130 - "Community 130"
Cohesion: 0.44
Nodes (6): AdversaryCase, BatteryLayer, CASES, THREAT_CLASSES, ThreatClass, VerdictKind

### Community 131 - "Community 131"
Cohesion: 0.22
Nodes (7): compilerOptions, outDir, rootDir, exclude, extends, include, exclude

### Community 132 - "Community 132"
Cohesion: 0.47
Nodes (9): adv_dc03_orientation_ignores_non_mint_bytes(), amm_info_bytes(), derive_pool_orientation(), orientation_coin_wsol_derives_true(), orientation_pc_wsol_derives_false(), orientation_rejects_wrong_pool_size(), orientation_with_wsol_on_both_sides_fails_closed(), orientation_without_wsol_side_fails_closed() (+1 more)

### Community 133 - "Community 133"
Cohesion: 0.25
Nodes (8): name, runs-on, timeout-minutes, jobs, anchor-build, ts-typecheck, name, runs-on

### Community 134 - "Community 134"
Cohesion: 0.25
Nodes (8): with, components, if-no-files-found, name, node-version, path, retention-days, toolchain

### Community 135 - "Community 135"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 136 - "Community 136"
Cohesion: 0.25
Nodes (8): with, fetch-depth, if-no-files-found, name, node-version, path, retention-days, toolchain

### Community 139 - "Community 139"
Cohesion: 0.29
Nodes (7): pool, on, workflow_dispatch, description, required, type, inputs

### Community 140 - "Community 140"
Cohesion: 0.29
Nodes (7): snapshot, name, runs-on, steps, name, run, uses

### Community 141 - "Community 141"
Cohesion: 0.29
Nodes (7): on, pull_request, schedule, workflow_dispatch, branches, types, cron

### Community 142 - "Community 142"
Cohesion: 0.29
Nodes (6): compilerOptions, outDir, rootDir, exclude, extends, include

### Community 143 - "Community 143"
Cohesion: 0.29
Nodes (6): compilerOptions, outDir, rootDir, exclude, extends, include

### Community 144 - "Community 144"
Cohesion: 0.29
Nodes (6): compilerOptions, outDir, rootDir, exclude, extends, include

### Community 145 - "Community 145"
Cohesion: 0.33
Nodes (6): rust-fmt, name, runs-on, steps, run, steps

### Community 146 - "Community 146"
Cohesion: 0.33
Nodes (6): with, if-no-files-found, name, path, retention-days, toolchain

### Community 147 - "Community 147"
Cohesion: 0.33
Nodes (6): name, outputs, runs-on, jobs, changes, fork_relevant

### Community 148 - "Community 148"
Cohesion: 0.33
Nodes (6): if, name, needs, runs-on, timeout-minutes, fork-harness

### Community 149 - "Community 149"
Cohesion: 0.33
Nodes (6): scripts, build, clean, start, test, typecheck

### Community 150 - "Community 150"
Cohesion: 0.33
Nodes (4): NaclSign, NaclSignKeyPair, tweetnacl, Nacl

### Community 151 - "Community 151"
Cohesion: 0.33
Nodes (6): scripts, build, clean, start, test, typecheck

### Community 152 - "Community 152"
Cohesion: 0.53
Nodes (3): classifyReconciliation(), expectedLegs(), REMAINDER_LEGS

### Community 153 - "Community 153"
Cohesion: 0.40
Nodes (5): ALPHABET_INDEX, decodeBase58(), decodeInstructionData(), collectV4Hits(), scan()

### Community 154 - "Community 154"
Cohesion: 0.40
Nodes (5): description, options, required, type, commitment

### Community 155 - "Community 155"
Cohesion: 0.60
Nodes (4): FORK_PATH_REGEX, run(), classify_fork_changes.sh script, skip()

### Community 156 - "Community 156"
Cohesion: 0.70
Nodes (4): check(), pr_commit(), classify_fork_changes_test.sh script, stub_check()

### Community 157 - "Community 157"
Cohesion: 0.70
Nodes (4): append_continuity_event(), cleanup(), require_arg(), start_local_fork.sh script

### Community 158 - "Community 158"
Cohesion: 0.50
Nodes (4): name, runs-on, steps, doc-links-lint

### Community 159 - "Community 159"
Cohesion: 0.50
Nodes (4): name, runs-on, steps, docs-schema-lint

### Community 160 - "Community 160"
Cohesion: 0.50
Nodes (4): rust-clippy, name, runs-on, steps

### Community 161 - "Community 161"
Cohesion: 0.50
Nodes (4): rust-host-tests, name, runs-on, steps

### Community 162 - "Community 162"
Cohesion: 0.50
Nodes (4): terminology-lint, name, runs-on, steps

### Community 163 - "Community 163"
Cohesion: 0.50
Nodes (4): ts-lint, name, runs-on, steps

### Community 164 - "Community 164"
Cohesion: 0.50
Nodes (4): description, required, type, amm

### Community 165 - "Community 165"
Cohesion: 0.50
Nodes (4): lp_mint, description, required, type

### Community 166 - "Community 166"
Cohesion: 0.50
Nodes (4): sink_ledger, description, required, type

### Community 167 - "Community 167"
Cohesion: 0.50
Nodes (3): printWidth, tabWidth, trailingComma

### Community 168 - "Community 168"
Cohesion: 0.50
Nodes (4): TargetOrdersMode, PostSettlement, SyntheticStale, Untouched

## Knowledge Gaps
- **119 isolated node(s):** `FORK_PATH_REGEX`, `PostSettlement`, `SyntheticStale`, `Untouched`, `PATH` (+114 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 1772 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `TokenAccountSnapshot` connect `Community 36` to `Community 1`, `Community 3`, `Community 11`, `Community 21`, `Community 25`, `Community 55`, `Community 86`, `Community 103`?**
  _High betweenness centrality (0.221) - this node is a cross-community bridge._
- **What connects `FORK_PATH_REGEX`, `PostSettlement`, `SyntheticStale` to the rest of the system?**
  _119 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.07710978342046303 - nodes in this community are weakly interconnected._
- **Why does `bs58` connect `Community 100` to `Community 9`?**
  _High betweenness centrality (0.068) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.0596039603960396 - nodes in this community are weakly interconnected._
- **Why does `jobs` connect `Community 133` to `Community 27`, `Community 119`, `Community 120`, `Community 145`, `Community 158`, `Community 159`, `Community 160`, `Community 161`, `Community 162`, `Community 163`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Should `Community 2` be split into smaller, more focused modules?**
  _Cohesion score 0.08158415841584159 - nodes in this community are weakly interconnected._