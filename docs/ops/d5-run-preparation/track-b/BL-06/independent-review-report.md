GY-OPS-RB-05 R8 Independent-Agent Review Report

Governance References: GY-D5-AGENT-REVIEW-001 rev 2 §§5–6, GY-OPS-RB-05 v1.1.0 R8, DR-009, DR-007 Reviewer Kind: independent-agent

1. review_scope

Artifact: gy.locker-screening.v2 (03-locker-screening/locker-screening.json, 5803 bytes), run_id: "gy-rb05-fishin-wsol-2026-12-16-01"

Cluster & Target Pool (DR-007): solana-mainnet-beta (5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d) | Raydium AMM V4 FISHIN/WSOL | Pool B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP | AMM 675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8 | LP Mint CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB | Token Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA (Classic SPL; token2022_extensions: null)

Procedure & Inventory: GY-OPS-RB-05 v1.1.0 (sha256: da6da326e4c923ca5a4565b4df60b814a6bfa6f0ee5438bde6161b9d90b5783f) and docs/ops/locker-inventory.json v1.0.0 (sha256: 3cf6e6a386cd5c9f91270f475b3b617033d7b9f028973626a4c295727d0a832a), where UNCX (GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo) is the sole query_authoritative locker.

Execution Window: Operator sethoshi18 via mainnet.helius-rpc.com (finalized commitment), 2026-12-16T07:52:42.936Z to 2026-12-16T07:52:44.264Z, slots [482128977, 482128977, 482128978, 482128978, 482128979, 482128980].

Review Mode: Fresh, memory-isolated review restricted strictly to the frozen pre-review inputs above (zero live RPC calls).

2. Verification of R2 / R3 / R4 Results, Custody Classifications & Frozen Digests

R2 (UNCX GlobalLpMintMarker): Local SHA-256 PDA derivation of ["global_lp_tracker", amm_id] with bump 254 under GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo matches EegFmospkEF9ETBrcYa99oXCLpcybuVfxKxZJ6EzNgRQ. Recorded result marker_present: false at finalized slot 482128977 (sha256: d712fca8a3aa9980f9351d86b221796a4d46d46051647cecaf467c335185e8cf) is consistent with no UNCX global marker for the pool.

R3 (UNCX TokenLock): getProgramAccounts (dataSize=146, memcmp offset 41 = LP mint) returned 0 accounts at finalized slot 482128977 (sha256: 334a4c8a55b988fc175c8574c3153f02593a2e0855f89017105ac6e4f96936c8), consistent with no UNCX lock accounts for CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB.

R4 (Token-Program Coverage):

Mint getAccountInfo at slot 482128978 (sha256: 8dda9ef821445801779bb28640237aa10cbed8672142432055bac1ce8d3d9405) confirms owner = TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA (token2022_extensions: null).

Classic SPL getProgramAccounts (dataSize=165, memcmp offset 0 = LP mint) at slot 482128978 (sha256: ec2a140b7c48654663d137503fd8b65e449f274cd30f89c8177e991ec2c3e3ef) returned 7 valid Initialized accounts summing to 5812953404769.

Token-2022 cross-program getProgramAccounts (memcmp offset 0 = LP mint) at slot 482128979 (sha256: 980b56d678d120715bf44a2ad8c42b1c37ce11aa6d4ef09335d2a0ee5bf9558b) returned 0 accounts, closing cross-program leakage.

R4 (Owner Custody Classification): All 7/7 unique owner pubkeys (2mtUzpN8w43earrFVt3pZR6PxK1dHEu2LyHXmsUr6jSL, 35NqjwgJrnMJtwV7oUCJjK1BcoboBJaMGKxQSQTjktf2, 3htynSL6TLh6UYxHSuqRWWEUJZjXKsrAbcaBRQjTRWa5, 43fqBEUN2MGSfUHNU1Jupemy1QpLxnivCE2CnsEF4HvK, 63533ciVqXV5mXxG95ZXUxHj979e2Cn4PEW8XjpkNF6L, BPbyR1K8b3JYhVqYbJYnSxCPqzB4crbESjWxVDy1QtHg, BhtYi9LnjTYo2kSV9UppNdwRCK7H8wdHLEeW6CcUj8Wt) exist at slot 482128980 (sha256: 6686a48e133993964d8cceca6553989685f9a535aa705660e2ecdc1216d65a73) with owner_program = 11111111111111111111111111111111, executable = false, data_len = 0. All 7 are properly classified known_holder_wallet; 0 PDAs and 0 unknown custodians passed.

Slot Sequence, Frozen Digests & Mandatory Wording: The 6 finalized response slots are monotonically non-decreasing (482128977 → 482128980). All 10 supplied SHA-256 digests (procedure, inventory, 6 RPC captures, frozen 03-locker-screening/locker-screening.json d85dc5acd55229325b1dc7ee51cee263e8d8184da67969e357f12f28c19ac20a, and evidence_bundle_digest_sha256 9a948a36359eccb78bd8a0ba8dfb407df1a6b4140c0e7ace721fe6927f67cd3e) are well-formed 64-character lowercase hex digests, and the mandatory qualified-pass wording accurately cites slot 482128980 and the ratified-inventory boundary.

3. What Was NOT Witnessed

Zero live RPC calls: This reviewer performed no RPC queries and did not independently observe Solana Mainnet-Beta state.

Operator-recorded authenticity & raw-byte hashing: Evidence authenticity rests on operator sethoshi18 and mainnet.helius-rpc.com. Because raw RPC response payloads and the full 5803-byte 03-locker-screening/locker-screening.json file were not provided as raw bytes in the frozen inputs, this reviewer did not independently recompute the file, bundle, or raw-response SHA-256 digests from source bytes.

Unqueried candidate lockers: Streamflow, Team Finance, and PinkSale are listed as candidate_unverified (program_id: null) in docs/ops/locker-inventory.json v1.0.0 and were not queried.

3-slot non-atomic spread: The 6 finalized RPC calls span 3 slots (482128977–482128980); on-chain state between those slots is not guaranteed atomic (and off-chain custody behind System-Program EOAs cannot be detected on-chain).

4. Verdict & Non-Authorization Boundary

Verdict: CONCUR with determination QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY (scoped strictly to the frozen pre-review inputs and subject to §3 limitations).

Mandatory Wording Confirmed: "No lock was found within the queried program inventory and generic custody enumeration at slot 482128980. Best-effort screening against a ratified inventory — not universal detection."

Non-Authorization Boundary: This review does not approve D5 on the owner's behalf, does not authorize any dispatch (OD-5), publication (OD-6), or acceptance (OD-7), and leaves D5 Operational Acceptance at 0/9.

5. integrity_limits_note

Digests in this attestation are integrity references only: they detect record tampering but do not authenticate the reviewer's identity or independence and are not cryptographic signatures. This attestation is not a human signature. Owner approval is a separate, owner-only act and is not granted by this verdict.
