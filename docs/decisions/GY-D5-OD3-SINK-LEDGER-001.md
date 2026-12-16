# GY-D5-OD3-SINK-LEDGER-001 — Governed Per-Pool Sink Ledger Approval (DR-010)

- **Decision ID:** `DR-010`
- **Owner Decision / Precondition / Blocker:** `OD-3` / `RC-0.5` / `B-4` (`BL-05`)
- **Decision Date:** 2026-12-16 (`UTC`)
- **Owner / Sole Designated Approver:** `sethoshi18`
- **Independent Reviewer:** **Gemini Agent** (`reviewer_kind: "independent-agent"`, separate fresh memory-isolated invocation per `GY-D5-AGENT-REVIEW-001` rev 2 §5 and `DR-009`)
- **Disposition:** **`OWNER-CLOSED`** (`RC-0.5` / `OD-3` / `BL-05` satisfied for Phase 0 scheduling; canonical on `main` upon owner merge of this PR)
- **Governed Ledger File:** [`gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`](../ops/d5-run-preparation/track-b/OD-3/gy-sink-ledger-fishin-wsol-2026-12-16-v1.json)
- **Exact Ledger Byte Length & SHA-256:** `297` bytes (UTF-8 with trailing LF) · `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`
- **Related Governing Records:**
  - Owner decision `D-04-D` (`GY-M1-OWNER-DECISIONS-001.md` §5.4): [`GY-M1-OWNER-DECISIONS-001.md`](GY-M1-OWNER-DECISIONS-001.md)
  - Fixed production parameters (`DR-007` / `OD-4`): [`GY-D5-OD4-PRODUCTION-PARAMETERS-001.md`](GY-D5-OD4-PRODUCTION-PARAMETERS-001.md)
  - Independent agent reviewer closure (`DR-009` / `OD-1`): [`GY-D5-OD1-CLOSURE-001.md`](GY-D5-OD1-CLOSURE-001.md)
  - Track B disposition record: [`OD-3-DISPOSITION-2026-12-16.md`](../ops/d5-run-preparation/track-b/OD-3/OD-3-DISPOSITION-2026-12-16.md)
  - Run-day checklist (`RC-0.5`, rev 8): [`run-day-checklist.md`](../ops/d5-run-preparation/run-day-checklist.md)

---

## 1. Governed Pool Scope & Reconciliation Summary

Target pool (per `DR-007`): Raydium AMM V4 FISHIN/WSOL (`B8XWXwV9gdt1VtCKEHW8TiwcVr6484z85dAajHUN28tP`), AMM program `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`, LP mint `CcvFqe6zmj7FbESrLkcgFkqbhRyXLPpfzGVdyGp7SaVB`, Classic SPL Token (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`).

All `7` initialized Classic SPL LP token accounts from the sealed `D-1-FISHIN-RO-001-EXT-01` Amendment 07 execution record (`GraveYield/grave-indexer` PR #66 @ `3bf0b7f942ff8d9728ba2e4d9efd827fd69647f0`, finalized slot `482034599`) were reconciled offline (Ed25519 curve + canonical ATA derivation) and verified via an owner-executed finalized `getMultipleAccounts` lookup on all `7` owner pubkeys (`2026-12-16T05:58:01.106Z`, `mainnet.helius-rpc.com`, finalized slot `482097268`):

| Token Account (Canonical ATA) | Owner Authority | Raw LP Balance | Curve / ATA / Flags | Owner Account Program (Slot `482097268`) |
|---|---|---:|---|---|
| `3iByJhHToMHiePR5dBudboChFNA2Uu2f17Ct8LYYNDeQ` | `43fqBEUN2MGSfUHNU1Jupemy1QpLxnivCE2CnsEF4HvK` | `929000000000` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |
| `3m6dBKm9PCyed4MQWdChdWEnCc9pkFU6sk4JEm3e17gf` | `2mtUzpN8w43earrFVt3pZR6PxK1dHEu2LyHXmsUr6jSL` | `984126630577` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |
| `7PYoZKATERXywwsYuGtjtkpXVefjMLdVpQ4bMtV4iD5` | `63533ciVqXV5mXxG95ZXUxHj979e2Cn4PEW8XjpkNF6L` | `96060070767` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |
| `Bd1pvedXGZAt45JvH9j6XhC2XASRDe29MkeVSocovCnb` | `BhtYi9LnjTYo2kSV9UppNdwRCK7H8wdHLEeW6CcUj8Wt` | `850601911856` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |
| `D7KmubyV65wpmvqHCyyRfnj85G6UAXt3vGZPerPB23BU` | `35NqjwgJrnMJtwV7oUCJjK1BcoboBJaMGKxQSQTjktf2` | `984911530415` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |
| `D9HCQPrVkBGVjzgGFBS8XUQBNkAUVedhr3oRnidCxb23` | `BPbyR1K8b3JYhVqYbJYnSxCPqzB4crbESjWxVDy1QtHg` | `984126630577` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |
| `GTncGZityDc9BEvcVzeX99qh1MKb2QdLv4tUcnBoh7ag` | `3htynSL6TLh6UYxHSuqRWWEUJZjXKsrAbcaBRQjTRWa5` | `984126630577` | On-curve · ATA · Init / no delegate or closeAuth | System Program (`11111111111111111111111111111111`), `executable: false`, `data_len: 0` |

- **D-04-D Conservation Identity:** `claimable (5812953404769) + excluded (0) == enumerated (5812953404769) == LP mint supply (5812953404769)` (`0` frozen, `0` duplicates, `0` burn/incinerator addresses, `0` PDAs).
- **Owner Non-Affiliation Attestation:** Protocol owner `sethoshi18` confirmed on 2026-12-16 that none of the `7` owner addresses is a GraveYield protocol, treasury, or team account.

## 2. Owner Approval (`D-04-D`)

On 2026-12-16, protocol owner `sethoshi18` approved the explicit-empty governed sink ledger `gy-sink-ledger-fishin-wsol-2026-12-16-v1` (`297` bytes, SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`, `entries: []`) as the governed `sink_ledger` input for the FISHIN/WSOL D5 producer run.

## 3. Independent-Agent Review Attestation (`GY-D5-AGENT-REVIEW-001` rev 2 §5)

- **Reviewer Kind:** `independent-agent` (**Gemini Agent**, separate fresh memory-isolated invocation; zero RPC calls executed).
- **Verdict:** **`CONCUR`** (arithmetic sum `5812953404769` and D-04-D conservation identity **PASS**; `gy.sink-ledger.v1` exact 6-field schema, `DR-007` parameter match, and re-hashed `297`-byte SHA-256 `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603` **PASS**; custody/sink classification **SOUND WITHIN FROZEN SCOPE**).
- **Explicit Limitations Preserved by Reviewer:**
  1. Non-atomicity across slots (`delta = 62,669` slots between EXT-01 slot `482034599` and owner `getMultipleAccounts` slot `482097268`); live producer execution still enforces full slot-consistent enumeration and reconciliation.
  2. Operator-recorded evidence authenticity (reviewer made zero live RPC calls and relies on frozen inputs and owner non-affiliation attestation).
  3. Separate `GY-OPS-RB-05` locker screening (`RC-0.7` / `BL-06`) remains mandatory and is not substituted by EOA custody verification.
- **Non-Human-Signature Disclaimer:** Automated independent-agent review output; not a human signature, legal sign-off, or owner approval.

## 4. Preserved Boundaries & Non-Authorization

- **Category A governance record only:** Grants zero operational authorization for producer dispatch (`OD-5`), artifact publication (`OD-6`), final acceptance (`OD-7`), deployment, or on-chain transactions.
- **Preserved Statuses:** `GY_CLAIMS_ACTIONABILITY_GATE=OFF`; `OD-2` infrastructure independence remains `UNVERIFIED` (`DR-008`); `OD-1` Drive archive + backup remain `UNVERIFIED — MANDATORY PRE-GATE-9 VERIFICATION ITEM` (`DR-009`); `RC-0.7` (`BL-06` locker screening) and `RC-0.8` (`OD-5` dispatch authorization) remain open; D5 operational acceptance remains **`0 of 9` gates passed (`NOT READY`)**.
