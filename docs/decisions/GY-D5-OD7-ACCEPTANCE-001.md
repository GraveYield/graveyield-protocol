# GraveYield D5 Operational Acceptance Record (`OD-7`)

- **Acceptance Reference (`GY_D6_D5_ACCEPTANCE_REF`):** `GY-D5-ACCEPTANCE-2026-12-16-49812064947`
- **Status:** **OWNER ACCEPTED — D5 9/9 CLOSED (WITH DOCUMENTED QUALIFICATIONS)**
- **Owner / Sole Designated Operator:** `sethoshi18`
- **Accepted At (UTC):** `2026-12-16T17:55:15Z`
- **Actionability Gate Posture:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF` (preserved; D5 acceptance does NOT activate claims execution or M1)

## Verified Production & Publication Chain
- **Producer Run #2 (`GraveYield/graveyield-protocol`):** `49812064947` (`main` @ `77b83245a15bd0137f8f26f35f7bcf8cd103da6a`, authorized by `DR-011` Amendment 1 / PR #172)
- **Pool:** `B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP` (Raydium AMM V4 FISHIN/WSOL, Mainnet-Beta, `finalized`)
- **Sealed Artifact (`claims-artifact.json`):** `4261` bytes, SHA-256 `7cac85635e74ba7ba4098911dc7baaa6c8afae91e91a8ac873a208fd9ad82f18`
- **Governed Sink Ledger (`DR-010` / PR #168):** `297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603` (explicit-empty)
- **Independent Revalidation (Infura):** `EXIT=0`, `12/12` checks, `anchor_slot: 482247683` >= `artifact_snapshot_slot: 482228689`
- **Immutable Publication (`GraveYield/grave-indexer`):** Run `49854241245`, release `claims-artifact-prod-20261216T170458Z-77b83245a15b` (ID `485161396`), stable pointer `refs/tags/claims-artifact-prod` -> `7c20380a6f99b4e3039cc64d0f5e1740b4913538`, unauthenticated clean-client byte-equality verified (`Buffer.compare === 0`)

## Integrity & Archival Pinning (`OD-1` / `DR-009` VERIFIED)
- **Frozen Pre-Review Bundle Digest (`graveyield.d5-evidence-bundle-digest.v1`):** `c6868c546c11ce38e60f3cf295cb5b2d5ed72b51c15c7c7faf912205acca7db3` (verified unchanged post-review)
- **Gate 9 Independent Review (`Gemini Neon 4`, `CONCUR_WITH_QUALIFICATIONS`):** `992c003b619dc53631e92ef409b0ccafaa3bd6997bc64ae4118928f0a7e54316`
- **Final `MANIFEST.json` Self-Digest:** `3dd4b760b504aea3e5c9679a5dae613dc3ac03ab47085c857d1ecb990a671669`
- **Google Drive Archive (`GraveYield / D5 / Evidence Archive`, Viewer-only):** `d5-acceptance-evidence-2026-12-16-frozen.tar.gz` (`3bc8a358b5e9b521bee53f9c86cd9f39742862c6f7ca1a20728a4444ba6fac43`) — VERIFIED by owner
- **Separate Off-Device Encrypted Backup (AES-256-CBC PBKDF2):** `d5-acceptance-evidence-2026-12-16-frozen.tar.gz.enc` (`c7372a5b04d9e4679929ef6628a3d41c27ed0565544c0f298f5fb3f241c312e5`) — VERIFIED by owner

## Explicit Owner Disposition of Gate 9 Qualifications
Owner `sethoshi18` explicitly accepts all four material qualifications recorded by the independent Gate 9 reviewer:
1. **`OD-2` Provider Infrastructure Independence (`DR-008`):** Helius (producer) vs. Infura (revalidation, switched from Alchemy Free tier after HTTP 429 CU/s cap) underlying bare-metal/upstream infrastructure independence remains explicitly `UNVERIFIED`.
2. **Locker Screening Scope & Slot Gap (`GY-OPS-RB-05` v1.1.0 / PR #169):** `QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY` covers UNCX only in `locker-inventory.json v1.0.0` at slot `482128980` (99,709 slots prior to `artifact_snapshot_slot`). Expansion to `v1.1.0` is tracked as a post-D5 follow-up (`DR-003`/`Q-04`).
3. **Gate 8 Classes #6 & #7:** Operational evidence via genuine-run enumeration counts/context slots and ×2-read supply agreement conforms to `fail-closed-demonstration-matrix.md` items #6–#7, supplemented by automated negative-path tests.
4. **Summary-Only Review Scope:** Accepted with cryptographic digest pinning (`c6868c546c11ce38e60f3cf295cb5b2d5ed72b51c15c7c7faf912205acca7db3`) and owner-executed local verification of all 19 frozen artifacts.
