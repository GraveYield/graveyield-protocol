# D5 RPC Provider-Independence Attestation — DRAFT (owner completion required)

- **Record:** `GY-D5-TRACK-B-002` (companion to `rpc-provider-allocation.md`, `GY-D5-TRACK-B-001`)
- **Version:** 1.0.0-draft1 (2026-12-05)
- **Status:** DRAFT — BL-02 remains **UNVERIFIED**. This document is an
  evidence-organized draft prepared by the implementation agent; the fields
  marked `OWNER-REQUIRED` can be recorded only by the owner. It is NOT an
  attestation until the owner completes those fields and the independent
  review is recorded.
- **Governs:** Roadmap v1.4 §5.2 D5 gate 3; blocker-closure plan BL-02 / OD-2 / B-2.
- **Destination:** completed copy goes to the evidence bundle
  `02-revalidation/provider-independence-attestation.md` (per
  `evidence-bundle-template.md` §1).
- **Secret discipline:** this document contains NO endpoint URLs, NO API
  keys, NO credential-bearing material, and NO DNS details that could
  identify a private deployment. Endpoints are referenced by secret name
  (`SNAPSHOTTER_RPC_URL`, `GY_REVALIDATION_RPC_URL`) and safe endpoint KIND
  only, per `rpc-provider-allocation.md` §3.3.

---

## 1. Allocation under attestation (owner-confirmed selection)

| Role | Provider | Repository | Configuration | Endpoint KIND |
|----|----------|------------|---------------|----|
| Production snapshot generation (Rust `grave-snapshotter`) | Helius | `GraveYield/graveyield-protocol` | Actions secret `SNAPSHOTTER_RPC_URL` | `private-rpc` (by classification) |
| Independent state revalidation | Alchemy | `GraveYield/grave-indexer` | Actions secret `GY_REVALIDATION_RPC_URL` | `private-rpc` (by classification) |

Both roles target Solana **mainnet-beta**. The endpoint KIND values above are
the classification the revalidation evidence emits (`endpointKindFor`,
`grave-indexer/src/provenance.ts`); they record "not a public cluster
endpoint", not infrastructure independence.

## 2. Per-provider factual record

### 2.1 Helius (producer endpoint, `SNAPSHOTTER_RPC_URL`)

| Field | Value | Source of the value |
|----|----|----|
| Provider identity | Helius — Solana-native RPC/infrastructure provider (distinct commercial entity from Alchemy) | Public: Helius vs Alchemy comparison, https://www.helius.dev/compare/alchemy (retrieved 2026-12-05) |
| Product/service | Solana mainnet RPC endpoints (shared and dedicated node offerings) | Public provider materials, https://docs.helius.dev/ (retrieved 2026-12-05) |
| Network | Solana mainnet-beta (required; anything else fails closed at the read level — `rpc-provider-allocation.md` §4.1) | Allocation record |
| Endpoint KIND | `private-rpc` | `endpointKindFor` classification |
| Account / plan level | **OWNER-REQUIRED** — record the account tier (e.g. free / developer / professional / dedicated node) and whether the endpoint is a shared or dedicated-node product | Owner statement (not derivable from repository evidence) |
| Endpoint type confirmation (shared vs dedicated) | **OWNER-REQUIRED** | Owner statement |
| Endpoint identity (credential-free) | **OWNER-REQUIRED** — record only the safe KIND and provider name; do NOT record the URL | Allocation record §3.3 method |

### 2.2 Alchemy (revalidation endpoint, `GY_REVALIDATION_RPC_URL`)

| Field | Value | Source of the value |
|----|----|----|
| Provider identity | Alchemy — multi-chain Web3 infrastructure provider operating Solana RPC (distinct commercial entity from Helius) | Public: https://www.alchemy.com/solana (retrieved 2026-12-05); Solana support announced June 2022 (The Block, "Alchemy is bringing its blockchain node infrastructure to Solana", June 2, 2022 — search-result record; the site refused automated retrieval, HTTP 403) |
| Product/service | Solana mainnet JSON-RPC over HTTPS (standard Solana JSON-RPC methods; no provider-proprietary method is required by the D5 revalidation read set) | Public provider docs, https://www.alchemy.com/docs/reference/solana-api-quickstart (retrieved 2026-12-05); read-set analysis in `rpc-provider-allocation.md` §3.1 |
| Network | Solana mainnet-beta (required) | Allocation record |
| Endpoint KIND | `private-rpc` | `endpointKindFor` classification |
| Account / plan level | **OWNER-REQUIRED** — record the account tier and throughput plan | Owner statement |
| Endpoint type confirmation | **OWNER-REQUIRED** | Owner statement |

## 3. Infrastructure-independence assessment

### 3.1 What the public evidence supports

1. **Distinct corporate entities.** Helius and Alchemy are separate companies
   with separate products and public competitive positioning against each
   other (https://www.helius.dev/compare/alchemy). A shared corporate owner
   or reseller relationship between the two is not indicated by any public
   source found.
2. **Self-operated node fleets (public claims).** Both providers publicly
   describe operating their own Solana RPC node infrastructure (Helius:
   Solana-native RPC/validator infrastructure; Alchemy: its own blockchain
   node infrastructure extended to Solana in 2022). These are provider
   marketing/documentation claims, not audited facts.
3. **No documented upstream relationship.** No public source found states
   that either provider resells, proxies, or fronts the other's Solana
   infrastructure for these products.
4. **Different failure behavior observed on this project.** The D6
   monitoring track (`scheduled-evidence-smoke.yml`, `grave-indexer`) has
   recorded 429 rate-limit failures against its configured `private-rpc`
   endpoint (blocker-closure plan R-3). This is weak, indirect evidence that
   the project's endpoints are distinct services with distinct rate-limit
   budgets; it does NOT establish upstream independence.

### 3.2 Known shared dependencies (disclosed, not independence failures)

- **The Solana mainnet-beta cluster itself.** Both endpoints serve state
  derived from the same consensus cluster. This is inherent to the D5 design
  (two reads of one network) and is NOT an independence violation; gate 3
  requires independent read PATHS, not two different blockchains.
- **Common validator client software.** Both providers implement the Solana
  RPC interface on top of Solana Labs/Anza validator software (Agave). A
  shared software implementation with a common RPC-surface defect would
  affect both paths; this is a shared-software risk, not shared
  infrastructure.
- **Public cloud / datacenter layer — UNVERIFIED.** Whether both providers
  run on the same underlying cloud provider, CDN, DDoS-mitigation, or DNS
  layer is not disclosed publicly and was not verified.

### 3.3 What CANNOT be verified from outside the providers (unchanged from `rpc-provider-allocation.md` §3.2, still true)

- Whether the two mainnet-beta read paths share any upstream validator/RPC
  node, peering, cache, load-balancer pool, or data-source dependency.
- Whether either endpoint fronts third-party nodes, proxies, or a shared
  load-balanced pool behind one API host.
- Whether both accounts resolve to infrastructure operated by the same
  downstream subcontractor.
- Actual cluster composition, archival capability, and `getProgramAccounts`
  response-size behavior of the specific endpoints behind the two secrets.

**Consequence (binding):** agent-side evidence, however organized, cannot
substitute for the provider-side substantiation only the owner can obtain
(account records, provider statements/SLAs). BL-02 remains **UNVERIFIED**
until the owner records the `OWNER-REQUIRED` fields above plus a written
independence statement (including any shared-dependency disclosures the
providers themselves make), and the completed attestation passes independent
review. Until then, D5 gate 3 is NOT satisfiable by this allocation alone,
exactly as `rpc-provider-allocation.md` §3 states.

## 4. Independent review of this draft

An independent-agent review of this draft (separate agent invocation, fresh
context, read-only) was performed on 2026-12-05; its scope was limited to:
internal consistency of this document with the governing records
(`rpc-provider-allocation.md`, blocker-closure plan BL-02/OD-2,
`GY-D5-AGENT-REVIEW-001`), verification of the cited public URLs, and the
absence of credential-bearing material. The reviewer did NOT and CANNOT
verify the underlying infrastructure facts, which are owner-side evidence.

Review record (structured per `GY-D5-AGENT-REVIEW-001` §5):

- `reviewer_kind`: `independent-agent`
- `reviewed_at`: 2026-12-05 (UTC) — exact timestamp in the review report
- `agent_identity` / `agent_model_version` / `reviewer_invocation_identity`:
  recorded in `docs/ops/d5-run-preparation/provider-independence-review-2026-12-05.md`
- `review_scope`: this draft + the evidence citations above; NOT the
  endpoints themselves (no operational action, no RPC call, no credential access)
- `verdict`: see the review report. The verdict does not constitute owner
  approval and does not move BL-02 to VERIFIED.

## 5. Owner completion checklist (BL-02 closure)

- [ ] Record Helius account/plan level and endpoint type (§2.1, OWNER-REQUIRED)
- [ ] Record Alchemy account/plan level and endpoint type (§2.2, OWNER-REQUIRED)
- [ ] Obtain and attach (credential-free) any provider statement on upstream
      dependencies / subcontracting for the two endpoints
- [ ] Record the owner's written independence statement (why the two read
      paths are independent, given §3.3)
- [ ] Re-run the independent-agent review against the completed document
- [ ] Move the completed, reviewed copy to the evidence bundle
      `02-revalidation/provider-independence-attestation.md` and update
      `rpc-provider-allocation.md` §3 status only after the above
