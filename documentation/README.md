# GraveYield Protocol

**The settlement layer for derelict liquidity on Solana.**

GraveYield turns abandoned on-chain AMM liquidity from a dead-end state into a deterministic, permissionless lifecycle. When a liquidity pool satisfies six strict on-chain derelict-pool criteria—including long inactivity, ≥99% price collapse, residual TVL above the minimum floor, unburned and unlocked LP supply, and multi-epoch confirmation—any participant (a **salvor**) can settle the position in a single atomic transaction.

Recovered proceeds follow a transparent, capped split:

* **40% to original LP holders** (default) — held permanently in an unsweepable vault, claimable via Merkle proof at any time, even during an emergency pause.
* **40% to the salvor** (default) — compensating execution, gas, and monitoring costs.
* **20% to the protocol treasury** (hard bytecode ceiling — can be lowered by governance, never raised).

{% hint style="info" %}
**Current Status:** GraveYield Protocol is **Live on Solana Testnet (Scope A)**. Mainnet deployment (`OD-6` / `KEYS-003`) remains locked pending Phase 4.5 exit gates and independent external security audits.
{% endhint %}

## Core Principles

* **Deterministic & permissionless:** Six on-chain checks decide eligibility; anyone can trigger Phase 1 anchoring, Phase 2 certification, and atomic settlement.
* **Non-custodial & restitution-preserving:** The LP holder vault (`lp_holder_pool_vault`) is structurally unsweepable by any admin key, and claims never expire.
* **Zero discretionary tokens:** There is no protocol token, NFT, points program, airdrop, or staking layer at any level.
* **Bytecode-enforced governance guardrails:** Parameter updates and authority transfers require a minimum **72-hour on-chain timelock** (`DR-015`).

## Ecosystem Links

| Surface | URL |
| --- | --- |
| Public Site | [graveyield.vercel.app](https://graveyield.vercel.app) |
| Salvage Console | [graveyield-console.vercel.app](https://graveyield-console.vercel.app) |
| Protocol Repository | [github.com/GraveYield/graveyield-protocol](https://github.com/GraveYield/graveyield-protocol) |

## Where to Start

1. Read [How GraveYield Works](protocol/how-it-works.md) for the end-to-end architecture across `grave_scanner` and `grave_vault`.
2. Review the [Six Derelict-Pool Criteria](protocol/eligibility-criteria.md) and [Two-Phase Certification & Anchors](protocol/two-phase-certification.md).
3. Inspect the [Charter Invariants](governance/charter-invariants.md) that governance cannot override.
4. Check [Network Deployments](developers/deployments.md) and [Quickstart & Toolchain](developers/quickstart.md) to verify on-chain state or build locally.
