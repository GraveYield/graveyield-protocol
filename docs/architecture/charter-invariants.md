# Charter invariants — what governance cannot change

The prohibition layer of the GraveYield Protocol: commitments that are
either enforced by program bytecode or fixed by the Charter as process law
that governance operates under, never above.

> **Scope.** This is the full list with rationale. The short version in the
> root README and the normative text in
> [`../PROTOCOL_SPEC.md`](../PROTOCOL_SPEC.md) defer to the Rust sources for
> what is bytecode-enforced; [`../error_codes.md`](../error_codes.md) maps
> the tripwires. Related deep-dives:
> [`eligibility-anchors.md`](eligibility-anchors.md),
> [`priority-fee-policy.md`](priority-fee-policy.md).

## 1. The invariants

| # | Invariant | Enforcement | Tripwire / mechanism |
|---|-----------|-------------|----------------------|
| 1 | **The 20% protocol share is a ceiling, not a target.** Governance may lower it (72h on-chain timelock) but can never raise it. | Bytecode | `queue_config_update` / `execute_config_update` reject any `protocol_share_bps` above 2,000 — `ProtocolShareExceedsCeiling` (7005). The share is also computed as the settlement remainder, so it cannot quietly exceed its configured value. |
| 2 | **`lp_holder_pool_vault` is unsweepable by any admin key, ever.** Emergency pause does not affect this. | Bytecode (structural) | No instruction path other than Merkle-verified `claim_lp_proceeds` can debit the bucket. The dedicated error `LpHolderPoolUnsweepable` (7006) is a reserved tripwire: v1.0 contains no sweep call site at all, so the invariant is enforced by absence of code, not by a check that could be removed. (`withdraw_protocol_treasury` operates solely on `protocol_treasury` and preserves its rent-exempt minimum.) |
| 3 | **`claim_lp_proceeds` stays live during emergency pause.** Original LPs can always withdraw their settled share. | Bytecode | The claim path does not read the pause flag; `emergency_pause` gates only new `salvage_pool` calls. Restitution is therefore never hostage to governance. |
| 4 | **No token, NFT, points programme, airdrop, or staking at any layer.** | Charter / design | Nothing to enforce in bytecode: no mint authority exists, no token program is invoked, no staking state exists. Adding one would require a program upgrade, which runs into invariant 5. |
| 5 | **Standard upgrades require 7-day public notice + 72h timelock.** | Charter (process) | Multisig-operated commitment (Squads v4 transaction buffers) for *program upgrades* — not program-enforced. Config parameter changes and authority transfers are bytecode-enforced via `PendingConfigUpdate` / `pending_authority` (`GOV-001` retired by `DR-015`). |
| 6 | **Emergency upgrades require 24h timelock + 5-day public post-mortem.** | Charter (process) | As above — a governance commitment, documented rather than hidden. |
| 7 | **72-hour timelock on all parameter changes.** | Bytecode | `queue_config_update` / `execute_config_update` / `cancel_config_update` (and 2-step `propose_authority` / `accept_authority` / `cancel_authority_transfer`) enforce a `>= 72h` on-chain delay (`timelock_seconds` bounded `72h..=30d`; `TimelockNotElapsed`, 7014 / 6035) plus Mainnet threshold floors (6006 / 6019 / 7005 / 7007 / 7022). `emergency_pause` and `invalidate_anchor` remain immediate circuit breakers (`DR-015`, `GOV-001` retired). |
| 8 | **Multisig custody: 3-of-5 at launch, scaling to 4-of-7 post-audit.** | Charter (process) | Devnet currently runs a single deployer keypair by testnet-agility design; the mainnet transition is tracked as KEYS-003. No devnet artifact is a proxy for mainnet custody. |
| 9 | **One settlement per pool, ever.** | Bytecode | Init-once PoolRegistry and SalvageReceipt PDAs; a second successful salvage reverts before any lamports move. |
| 10 | **Restitution is structural, not discretionary.** | Bytecode | The 40% LP-holder share is a default split parameter that can be lowered by governance within bounded ranges — but the bucket it funds is unsweepable (invariant 2) and claims never expire (invariant 3), so the value can only ever reach snapshot-verified holders. |

## 2. Why these ten

Each invariant blocks a specific failure mode that permissionless salvage
infrastructure would otherwise be exposed to:

- **Invariants 1, 10** — the protocol's own economics. A salvage protocol
  that could raise its own fee, or reroute restitution, would be an
  expropriation machine with extra steps. The ceiling converts the
  protocol's take from a governance question into a constant.
- **Invariants 2, 3** — the restitution guarantee. The LP-holder bucket is
  the structural commitment that makes the protocol
  *restitution-preserving* rather than autonomous harvesting (see the
  research paper, [`../ghostpools-research.md`](../ghostpools-research.md)
  §13.1, on the salvage permission spectrum). Admin-sweepable restitution
  is no restitution.
- **Invariants 5, 6, 7, 8** — governance capture resistance. Timelocks,
  notice periods and multisig scaling give LP holders and salvors time to
  react to any proposed change before it lands.
- **Invariants 4, 9** — scope honesty. No token keeps the protocol out of
  securities/utility-token ambiguity; one-settlement-per-pool keeps the
  protocol a terminal-state settler rather than a liquidity manager.

## 3. What a PR touching any of this means

Per [`../../CONTRIBUTING.md`](../../CONTRIBUTING.md): a PR that touches a
Charter invariant is automatically out-of-scope for normal review and must
be flagged for governance discussion **before any code is written**.
Concretely:

- Changing `protocol_share_bps` bounds, the unsweepability of
  `lp_holder_pool_vault`, the claim-during-pause property, or the
  one-settlement guarantee → governance escalation, not review.
- Adding any token/NFT/points/airdrop/staking surface → rejected at
  triage; there is no governance path for it in v1.0.
- Changing process commitments (timelocks, notice, multisig policy) → a
  Charter revision, which requires the same public-notice machinery the
  Charter itself mandates.

## 4. Bytecode-enforced vs process-enforced: the honest split

The protocol's documentation deliberately distinguishes the two enforcement
layers, because conflating them would overstate guarantees:

| Layer | Invariants | Failure mode if governance defects |
|-------|------------|------------------------------------|
| Bytecode | 1, 2, 3, 7, 9 | Requires a program upgrade — which is itself gated by 5/6/8. Defense in depth. |
| Process | 4 (design absence), 5, 6, 8 | No runtime tripwire; the multisig and public record are the enforcement. Auditors and LP holders should verify multisig membership and Squads configuration directly. |

The 72-hour timelock on parameter changes and authority handovers is
**bytecode-enforced** as of Phase 1 `P1.7` / `DR-015` (`GOV-001` retired):
both programs enforce `timelock_seconds` in `72h..=30d` via the
`PendingConfigUpdate` PDA (`queue_config_update` / `execute_config_update` /
`cancel_config_update`) and 2-step `pending_authority` transfer
(`propose_authority` / `accept_authority` / `cancel_authority_transfer`),
raising `TimelockNotElapsed` (`7014` / `6035`) if executed early. Only
`emergency_pause` and `invalidate_anchor` remain immediate circuit breakers.
Program upgrades (invariants 5/6) and Squads M-of-N multisig custody
(invariant 8, tracked as `KEYS-003`) remain governance-process commitments.
