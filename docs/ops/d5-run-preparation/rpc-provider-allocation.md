# D5 RPC Provider Allocation and Configuration Specification

- **Record:** `GY-D5-TRACK-B-001`
- **Version:** 1.0.1 (amended 2026-12-04: §4.3.1 snapshot-consistency semantics corrected — `minContextSlot` is a lower-bound guarantee, not a same-bank-state guarantee)
- **Status:** allocation OWNER-CONFIRMED; `OD-2` **`OWNER-RESOLVED`** (2026-12-11 residual risk accepted per [`../../decisions/GY-D5-OD2-RESOLUTION-001.md`](../../decisions/GY-D5-OD2-RESOLUTION-001.md) / `DR-008`); `BL-02` **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**; provider-infrastructure independence **`UNVERIFIED`**; written attestations & independent assessment **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**; configuration DOCUMENTED
- **Supersedes:** the previous Triton/Alchemy working proposal (selection record only — no historical audit record is rewritten)
- **Governs:** Roadmap v1.4 Workstream D, D5 gates 3 and 4
- **Related:** `D5_Operational_Acceptance_Blocker_Closure_Plan.md` (BL-02, OD-2), `evidence-bundle-template.md` (BL-02 row), `run-day-checklist.md` (RC-0.3, RC-2.4, RC-4.1)

## 1. Owner-confirmed working allocation

The owner has confirmed the following role allocation (recorded here verbatim in
substance; no credential-bearing material is reproduced):

| Role | Provider | Repository | Configuration | Status |
|----|----------|------------|---------------|--------|
| Production snapshot generation (Rust `grave-snapshotter`) | **Helius** | `graveyield-protocol` | Actions secret `SNAPSHOTTER_RPC_URL` | Selection confirmed; secret provisioning NOT verified (no readback) |
| Independent state revalidation | **Alchemy** | `grave-indexer` | Actions secret `GY_REVALIDATION_RPC_URL` | Selection confirmed; secret provisioning NOT verified (no readback) |
| Data oracle | **Pyth** | Planned Testnet workstream — see [`docs/decisions/GY-D5-TRACK-B-002.md`](../../decisions/GY-D5-TRACK-B-002.md) & [`docs/testnet/GY-TN-PYTH-001.md`](../../testnet/GY-TN-PYTH-001.md) | none today (`ORACLE-001` current) | C2 direction OWNER APPROVED (2026-12-08); Pyth Testnet technical role OPEN (`PYTH-OD-1`–`PYTH-OD-4`) |

Boundary rules preserved unchanged:

1. **Selection is not independence.** This record does not attest that Helius and
   Alchemy provide genuinely independent upstream RPC infrastructure. Under the
   owner's 2026-12-11 decision ([`../../decisions/GY-D5-OD2-RESOLUTION-001.md`](../../decisions/GY-D5-OD2-RESOLUTION-001.md) /
   `DR-008`), `OD-2` is **`OWNER-RESOLVED`** by accepting the residual
   infrastructure-dependency risk, `BL-02` is **`OWNER-ACCEPTED RESIDUAL RISK —
   NOT TECHNICALLY VERIFIED`**, provider infrastructure independence remains
   **`UNVERIFIED`**, and written provider attestations and independent
   infrastructure assessment are **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER
   DECISION`** under the current D5 profile (§3). No workflow, test, or document
   may treat "different provider names" or distinct hostnames as proof of
   underlying infrastructure independence (Roadmap v1.4 D5 gate 3: "Mocks or two
   aliases to the same underlying source do not establish independence").
2. **Roles are not interchangeable without owner approval.** Production
   snapshot generation must not move to Alchemy, and independent revalidation
   must not move to Helius, unless repository evidence reveals a concrete
   technical reason AND the owner approves the changed mapping in advance.
3. **Secrets are names, never values.** Only the safe endpoint KIND
   (`public-rpc` | `private-rpc`) may be recorded in evidence, logs, or
   documentation. No credential-bearing endpoint URL may be committed, printed,
   or echoed anywhere.

## 2. Where the allocation binds in code

### 2.1 Producer side — `graveyield-protocol` (Helius via `SNAPSHOTTER_RPC_URL`)

| Binding | Location |
|----|----------|
| Secret forwarded as `SNAP_RPC_URL` into the run and producer steps | `.github/workflows/claims-snapshot.yml` (steps: `SNAP_RPC_URL: ${{ secrets.SNAPSHOTTER_RPC_URL }}`; also lines 119–137 fail-closed input gate) |
| Fail-closed absence gate (run aborts BEFORE checkout/build/network) | `claims-snapshot.yml` — `[ -n "$SNAP_RPC_URL" ] || fail …` |
| Commitment input `SNAP_COMMITMENT` — `confirmed|finalized` only, never defaulted | `claims-snapshot.yml` (`case "$SNAP_COMMITMENT" in confirmed|finalized) ;; *) fail …`) |
| CLI requires `--url`, `--commitment` explicitly (no defaults) | `snapshotter/src/bin/grave-snapshotter-cli.rs` (`USAGE`, `commitment_from_flag`) |
| Commitment validation: `processed` rejected; only `confirmed`/`finalized` accepted; same level for EVERY read of one run | `snapshotter/src/rpc.rs` (`parse_commitment`, `ensure_claims_commitment`) |
| Lower-bound state pinning: the initial supply read returns its context slot (the anchor); every subsequent `getProgramAccounts` and the final supply re-read carry `minContextSlot = anchor` — a LOWER-BOUND guarantee only, not a same-bank-state guarantee (see §4.3.1) | `snapshotter/src/rpc.rs` (`gpa_config`, `account_info_params`, `final_supply` served-slot check) |
| Holder enumeration wire contract | `getProgramAccounts` on the classic SPL Token Program with `dataSize=165` + mint `memcmp`, base64 encoding, commitment + `minContextSlot` pinned (`rpc.rs`) |
| UNCX lock evidence at the same commitment and anchor | `snapshotter/src/rpc.rs` (`RpcLockedLpEvidence`, `token_lock_filters`) |

Other RPC-touching environment variables on the producer side: none. The CLI
takes the endpoint ONLY via `--url` (workflow: `SNAP_RPC_URL`), and the URL is
structurally excluded from the CLI's log path (D1-01). `GY_SNAPSHOTTER_RPC_URL`
exists only in `salvor-bots` (TS snapshotter, `fleet-core/src/snapshotter.ts`)
— that is the historical TypeScript path, NOT the production producer, and must
not be represented as one.

### 2.2 Revalidation side — `grave-indexer` (Alchemy via `GY_REVALIDATION_RPC_URL`)

| Binding | Location |
|----|----------|
| Env gate, fail-closed, no skip path, URL never printed | `src/claimsRevalidationCli.ts` (standalone `claims:revalidate`) and `src/claimsPublishCli.ts` (`revalidationGateFromEnv` + the publication pre-check) |
| Endpoint forwarded in the publication workflow | `.github/workflows/publish-claims-artifact.yml` (`GY_REVALIDATION_RPC_URL: ${{ secrets.GY_REVALIDATION_RPC_URL }}`) |
| Commitment: taken from the artifact's `provenance.lock_evidence.commitment`, explicitly validated against `{confirmed, finalized}` (never cast, never defaulted) | `src/claimsRevalidation.ts` (`SUPPORTED_COMMITMENTS`, `isSupportedCommitment`, artifact-commitment gate) |
| Anchor freshness: `independent_anchor_slot >= artifact.snapshot_slot`; older or malformed anchors fail closed with machine-readable `anchor-behind-snapshot` | `src/claimsRevalidation.ts` (verify path) — **Roadmap rule preserved unchanged** |
| Wire contract: STRING commitment, explicit `withContext: true`; a plain-array GPA response is REJECTED (`state-anchor-missing`); missing/non-integer context slots fail closed | `src/claimsRevalidation.ts` (`ClaimsRevalidationRpcSource.tokenAccounts`, `servedSlot`) |
| Consistent state: enumeration and final supply re-read pinned to the independent anchor via `minContextSlot`; supply drift and stale context fail closed | `src/claimsRevalidation.ts` (verify path: `stale-state`, `supply-drift`) |
| Transport: bounded retries with backoff/jitter, honored `Retry-After`, absolute deadline, rate governor, secret-free errors (URL never in messages; only endpoint KIND) | `src/rpcTransport.ts`; source class wires `RpcTransportOptions` through |
| Endpoint identity recorded in evidence | `src/provenance.ts` `endpointKindFor` → `public-rpc` for `api.mainnet-beta.solana.com`/`api.devnet.solana.com`, otherwise `private-rpc`. An Alchemy endpoint classifies as `private-rpc`. |

## 3. Provider independence assessment — UNVERIFIED

**Verification status: UNVERIFIED. This section is deliberately NOT an
attestation.** Do not cite it as independence evidence.

### 3.1 What is established

| Question | Finding |
|----|----------|
| Provider identity | Two distinct commercial entities: Helius (Solana-native RPC infrastructure provider; shared and dedicated RPC node offerings) and Alchemy (multi-chain Web3 infrastructure provider operating Solana RPC). Company-level separation is public knowledge. |
| Product/service intended | Helius: mainnet-beta RPC endpoint(s) serving the producer's read set. Alchemy: mainnet-beta RPC endpoint(s) serving the revalidator's read set. |
| Relevant network | Solana mainnet-beta for both. |
| Provider API differences relevant here | The producer and revalidator use ONLY standard Solana JSON-RPC (`getAccountInfo`, `getProgramAccounts` with `minContextSlot`/`withContext`) — no provider-proprietary methods are required by the D5 path. The Helius-documented `getProgramAccountsV2` pagination contract (`src/paginatedDiscovery.ts`) is used by the SEPARATE pool-discovery tooling, not by claims revalidation. |

### 3.2 What CANNOT be verified from repository evidence (and is therefore UNVERIFIED)

- Whether the two providers' mainnet-beta read paths share any upstream
  validator/RPC-node infrastructure, peering, or data-source dependency.
- Whether either endpoint fronts third-party nodes, proxies, or shared
  load-balanced pools behind one API host.
- Whether both accounts resolve to infrastructure operated by the same
  downstream subcontractor.
- Actual cluster composition, archival capability, and gPA response-size
  behavior of the specific endpoints behind the two secrets.

**Consequence (amended 2026-12-11 per `GY-D5-OD2-RESOLUTION-001` / `DR-008`):** On
2026-12-11, the owner explicitly resolved `OD-2` by accepting the residual risk
that Helius and Alchemy may share underlying infrastructure or upstream
dependencies, and **waived** written provider-infrastructure attestations and
an independent infrastructure-independence assessment as acceptance prerequisites
under the current D5 profile. `BL-02` is **`OWNER-ACCEPTED RESIDUAL RISK —
NOT TECHNICALLY VERIFIED`**, and underlying infrastructure independence remains
**`UNVERIFIED`** (mandatory hostname-level independence enforcement and
mandatory Alchemy revalidation remain required).

### 3.3 Reproducible endpoint-identity recording method (credential-free)

1. Record the endpoint KIND only, via the existing `endpointKindFor`
   classification (`provenance.ts`) — this is what the revalidation evidence
   already emits (`endpoint_kind` in `graveyield.claims-revalidation.v1`).
2. Record the provider NAME and plan tier as an owner statement (not derived
   from the URL).
3. Never store, log, or transmit: full URLs, API keys, path segments that embed
   credentials, or DNS details that could identify a private deployment.
4. The producer-side equivalent is structural: `grave-snapshotter-cli` cannot
   log the URL (D1-01); the workflow gates only check secret PRESENCE.

## 4. Network, commitment, and endpoint requirements (Task B specification)

### 4.1 Cluster identity

- **Required network:** Solana mainnet-beta for both roles. The governed
  inputs (`pool_address`, `amm_program_id`, `lp_mint`) and the pinned program
  IDs (classic SPL Token Program, UNCX Raydium AMM V4 locker) are mainnet
  identities; a devnet/testnet endpoint cannot serve them and fails closed at
  the read level.
- **Known limitation (explicit):** cluster identity is NOT pinned by an explicit
  in-code genesis-hash/cluster check — the endpoint determines the cluster.
  Ownership checks (SPL token program owner, UNCX program, layout) and the
  owner-supplied governed inputs provide indirect but fail-closed protection.
  Adding an explicit genesis-hash pin is a small, coherent hardening change and
  is flagged as an **OWNER DECISION REQUIRED** item (§6); it was NOT silently
  implemented.

### 4.2 Commitment levels

- Producer: explicit `--commitment confirmed|finalized` (workflow validates the
  same two values); `processed` rejected; NO default exists anywhere; the SAME
  level is used for every read of one run (`rpc.rs`).
- Revalidator: the commitment comes from the artifact's provenance and is
  re-validated against `{confirmed, finalized}` before any RPC call; the
  artifact's level governs the whole revalidation run.
- No roadmap requirement selects between `confirmed` and `finalized`; both are
  claims-grade per the existing implementation and tests. The choice is made
  explicitly per run by the operator input and is recorded in the artifact.
  Do not "upgrade" or downgrade it silently.

### 4.3 Context slots and anchors

- Producer: initial supply read's context slot is the snapshot anchor; every
  later read carries `minContextSlot = anchor`; the final supply re-read refuses
  served slots older than the anchor (`StaleState`).
- Revalidator: the independent initial supply read's context slot is the
  independent anchor; **`independent_anchor_slot >= artifact.snapshot_slot` is
  enforced fail-closed (`anchor-behind-snapshot`)**; enumeration, final supply,
  and lock reads are all pinned to the independent anchor. Malformed/missing
  context slots fail closed (`state-anchor-missing`). The revalidator never
  substitutes its own snapshot context for the artifact's.

### 4.3.1 What `minContextSlot` does and does not guarantee (normative)

`minContextSlot` is a **lower-bound** guarantee: the RPC node must serve the
response at or after the requested slot, and a node that cannot serve at least
that state fails the request instead of silently returning older data. It is
NOT a pin to an exact bank state:

1. **Different reads may be served at different slots.** Two reads that both
   carry `minContextSlot = anchor` may be served at the anchor, at the anchor
   plus one slot, or at any later slot. Multiple reads do NOT in general
   represent the identical bank state or an identical slot.
2. **A same-total LP transfer between reads is invisible to a total-supply
   equality check.** A transfer that moves LP balance between holders while
   leaving total LP supply unchanged changes individual holder balances and
   leaves the total untouched. **A total-supply equality check alone therefore
   does not establish holder-level consistency** between the reads it
   connects.
3. **The producer does NOT enumerate every holder balance at the exact
   artifact snapshot slot, and this document does not claim otherwise.** The
   producer's holder enumeration is a single `getProgramAccounts` response
   served at some slot ≥ the anchor (the producer's enumeration request does
   not request a response context slot, so the enumeration's served slot is
   not independently recorded producer-side); the anchor pins the lower
   bound. The producer-side limitation is a documented trust boundary in the
   implementation itself (`snapshotter/src/rpc.rs` "KNOWN LIMITATION" header:
   the initial/final supply equality check cannot detect a same-total holder
   transfer between the anchor slot and the enumeration; holder-level
   revalidation is the separate control and is not claimed producer-side).

### 4.3.2 What the independent revalidation does and does not add

The indexer-side revalidator performs the compensating holder-level control:
it re-enumerates every LP holder at its own independent anchor (a single
`withContext: true` response whose served slot IS recorded and validated ≥ the
anchor), reconstructs the per-owner balance map, and compares it holder by
holder against the artifact's entries — a same-total transfer that changed
per-holder balances after the artifact snapshot produces an explicit,
machine-readable `holder-mismatch` failure, which a total-supply comparison
alone would have missed. This materially narrows the producer-side limitation
but does NOT eliminate every consistency limitation, and must not be
overstated:

- The revalidator establishes that the artifact matches chain state at the
  revalidator's read state (served slot ≥ `artifact.snapshot_slot`) — it does
  not prove the artifact described the chain at exactly the snapshot slot.
- The revalidator's own reads are subject to the same lower-bound semantics
  (§4.3.1 item 1); its holder-level comparison is against its own anchored
  enumeration, not against an atomically pinned snapshot-slot bank state.
- Supply-agreement between the revalidator's initial and final reads has the
  same same-total-transfer blindness at the revalidation interval;
  holder-level consistency comes from the per-holder comparison, not from
  the supply check.

### 4.4 Historical access, enumeration, and consistency

- The D5 read set requires CURRENT state at the configured commitment — no
  historical transaction/archive access is required by the producer or the
  revalidator. (Full-archive RPC is required by the SEPARATE C2
  launch-price derivation service, ORACLE-003 — out of scope here.)
- Holder enumeration is single-shot `getProgramAccounts` (no pagination) in
  both producer and revalidator. Completeness of one response is therefore a
  provider operational property (response-size caps on very large mint
  account sets); the provider-specific limits for Helius and Alchemy are NOT
  verified. Any RPC error, truncation, or shape deviation fails closed — it can
  never pass silently — but a size-cap failure would be an availability
  failure of the gate, not evidence of correctness. This must be demonstrated
  live in the authorized window (ties to the fail-closed demonstration matrix,
  row 9).
- Cross-read consistency: the anchor (`minContextSlot`) is a lower bound, and
  the dual supply-read drift check detects total-supply movement — neither
  establishes holder-level consistency by itself. See §4.3.1 (normative
  semantics) and §4.3.2 (what independent revalidation adds). The producer's
  total-supply equality check is explicitly NOT a holder-level consistency
  proof; holder-level consistency is established only by the revalidator's
  per-holder re-enumeration and comparison (`grave-indexer`
  `src/claimsRevalidation.ts` holder-set reconstruction, `holder-mismatch`
  failure path), bounded as described there.

### 4.5 Timeouts, retries, and failure behavior

- Revalidator: governed transport — bounded retry budget (default 4 attempts
  including the first) over the retryable class (HTTP 429, 5xx, network
  failures, retryable JSON-RPC codes incl. -32005), honored `Retry-After`,
  absolute deadline, typed exhaustion errors (`RpcRetryExhaustedError`,
  `RpcDeadlineExceededError`). Exhaustion is surfaced as `rpc-error` — never a
  silent pass.
- Producer (Rust, blocking `solana-client`): no custom retry budget is
  configured at the source layer; transport failures surface as typed
  `SnapshotError::Source` and abort the run. Rate-limit (429) behavior of the
  selected Helius endpoint is therefore an OPERATIONAL property to be observed
  in the authorized run, not something this repository configures.
- All failure paths are fail-closed: partial verification is never converted
  into PASS (`claimsRevalidation.ts` module contract; `fail-closed-demonstration-matrix.md`).

## 5. Configuration reference

| Setting | Repository | Intended provider | Required value or rule | Verification status |
|----|----|----|----|----|
| `SNAPSHOTTER_RPC_URL` | `graveyield-protocol` (Actions secret) | Helius | Secret configured by owner; forwarded as `SNAP_RPC_URL`; presence-only checks; never logged | DO NOT claim configured without readback — **UNVERIFIED** |
| `GY_REVALIDATION_RPC_URL` | `grave-indexer` (Actions secret) | Alchemy | Secret configured by owner; fail-closed absent; never logged | DO NOT claim configured without readback — **UNVERIFIED** |
| `SNAP_COMMITMENT` (workflow input) / `--commitment` (CLI) | `graveyield-protocol` | n/a (operator) | `confirmed` or `finalized`, explicit, same for every read of the run | IMPLEMENTED + TESTED |
| Revalidation commitment (artifact `provenance.lock_evidence.commitment`) | `grave-indexer` | n/a (artifact) | Must be `confirmed`/`finalized`; validated before any RPC call | IMPLEMENTED + TESTED |
| `independent_anchor_slot >= artifact.snapshot_slot` | `grave-indexer` | n/a | Fail-closed, machine-readable `anchor-behind-snapshot`; malformed anchors fail closed | IMPLEMENTED + TESTED |
| Endpoint KIND recording | both | n/a | `public-rpc`/`private-rpc` only; URLs/credentials never recorded | IMPLEMENTED |
| Provider independence attestation (`OD-2` / `BL-02`) | owner evidence bundle | Helius + Alchemy | Written attestations & independent assessment waived as `OD-2` / Gate 3 acceptance prerequisite per `GY-D5-OD2-RESOLUTION-001.md` (`DR-008`) | **`OWNER-RESOLVED`** (`BL-02`: **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**; independence **`UNVERIFIED`**) |
| Explicit cluster/genesis-hash pin | (proposed) | n/a | See §4.1/§6 | **OWNER DECISION REQUIRED** (not implemented) |

## 6. Unresolved owner decisions

1. **Provider-independence residual-risk disposition (`OD-2` / `BL-02`):**
   **`OWNER-RESOLVED`** (2026-12-11, `GY-D5-OD2-RESOLUTION-001.md` / `DR-008`).
   `BL-02` is **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**;
   written provider attestations and independent infrastructure assessment are
   **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`**, while underlying
   infrastructure independence remains **`UNVERIFIED`**.
2. **Secret provisioning:** `SNAPSHOTTER_RPC_URL` and `GY_REVALIDATION_RPC_URL`
   must be provisioned and their presence demonstrated via the workflows'
   fail-closed gates only. Status: UNVERIFIED.
3. **Explicit cluster-identity pin (genesis hash) in the producer and
   revalidator:** recommended hardening; not implemented without owner approval
   because it touches the producer's governed read path.
4. **Live gPA response-size demonstration** for the real holder population on
   the selected Helius/Alchemy endpoints (operator demonstration in the
   authorized window).
5. **Pyth Testnet workstream follow-through:** per `DR-004` /
   [`../../decisions/GY-D5-TRACK-B-002.md`](../../decisions/GY-D5-TRACK-B-002.md) (2026-12-08), `ORACLE-001` remains the
   current C2 mechanism with zero Pyth dependency today, and Pyth is approved
   as a planned Testnet-phase engineering workstream ([`../../testnet/GY-TN-PYTH-001.md`](../../testnet/GY-TN-PYTH-001.md)).
   No feed, freshness, or confidence parameters are approved (`PYTH-OD-1`–`PYTH-OD-4`
   remain open), and no Testnet deployment or RPC interaction is authorized.
