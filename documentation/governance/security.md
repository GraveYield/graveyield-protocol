# Security & Audits

GraveYield is settlement infrastructure handling derelict liquidity. Security is enforced through defense-in-depth: fail-closed program bytecode, adversarial test batteries, read-only operational boundaries, and staged network rollouts.

## Reporting a Vulnerability

{% hint style="warning" %}
**Do not open public GitHub issues for security reports.** Use **GitHub Private Vulnerability Reporting** under the Security tab of `GraveYield/graveyield-protocol`.
{% endhint %}

Include:

1. A clear description of the vulnerability and affected invariant.
2. Steps to reproduce or a proof-of-concept.
3. Affected component and commit/version (`grave-scanner`, `grave-vault`, `sdk/`, `indexer/`).
4. Optional name or handle for credit.

**Response commitments:** Acknowledgement within **48 hours**, status updates at least every **7 days**, and a default **90-day** coordinated disclosure window (or immediately after a fix deploys, whichever comes first).

## Security Scope

* **In scope:** Anchor programs (`programs/grave-scanner`, `programs/grave-vault`), TypeScript salvor SDK (`sdk/`), off-chain indexer (`indexer/`), snapshotter (`snapshotter/`), and shipped locker adapters.
* **Out of scope:** Upstream third-party dependencies, RPC provider DoS/rate-limiting, social engineering, and vulnerabilities in external AMMs, lockers, or wallet software.

## Audit & Verification Program

* **Adversarial battery (`adversary/`):** 15 threat classes tested fail-closed ("refuses-first") across protocol and SDK boundaries.
* **Mainnet-fork lifecycle harness:** Full end-to-end verification (candidate pool → Phase 1 anchor → Phase 2 cert → Raydium V4 withdraw + Jupiter v6 swap → 40/40/20 settlement → Merkle claims) against real Mainnet bytecode.
* **Pre-Mainnet external audits:** Two independent external security audits are required prior to Mainnet-Beta activation (`OD-6`). Audit reports will be published in `docs/audits/` upon completion.
* **Bug bounty:** Formal bug bounty activation via Immunefi accompanies external audit readiness.

## Standing Pre-Mainnet Safety Posture

* **Mainnet locked (`OD-6` / `KEYS-003`):** Mainnet deployment and key custody remain locked until all Phase 4.5 Testnet exit gates and independent audits pass.
* **Fail-closed console gates:** Actionable claim execution and fleet deployment gates remain `off` by default; Mainnet wallet connections in the Salvage Console are strictly read-only.
