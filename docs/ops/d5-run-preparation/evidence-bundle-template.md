# D5 evidence-bundle template (blocker-closure plan Track A-1)

- **Version:** 1.0.3 (preparation template; nothing operational is executed by this document).
- **Amendment note (2026-12-04, revision 3):** per `docs/decisions/GY-D5-AGENT-REVIEW-001.md` (§5, §6) and runbook v1.1.0, the reviewer records below (`06-review/independent-review-report.md`, `06-review/sign-off.md`, the `review` manifest fields, and the screening artifact's `reviewer_attestation`) must be structured and reproducible: the record must name the reviewer agent and its invocation identity (agent identity, model/version, invocation identity), the review scope, the review procedure name/version/digest, the evidence-bundle digest and per-artifact digests, the findings, the verdict, and the attestation-record digest — and must quote the pinned integrity-limits note (digests are integrity references, not identity authentication or signatures; the attestation is not a human signature; owner approval is separate). Revision 2 of the decision record tightens this: the v2 reviewer contract REQUIRES an independent-agent reviewer — a human reviewer identity or countersignature is not a permitted v2 attestation and satisfies only the historical runbook v1.0.0 / `gy.locker-screening.v1` contract. Revision 3 of this template adds the normative, non-circular digest recipes (§2 rules 6–8, mirroring `GY-D5-AGENT-REVIEW-001` §6): the evidence-bundle digest covers the frozen pre-review snapshot (MANIFEST.json and all `06-review/` + `07-owner-acceptance/` records excluded), the attestation record never contains its own digest, and the MANIFEST contains no field carrying its own digest (the former `review.bundle_manifest_sha256` field was circular and is removed in MANIFEST template v1.2.0). Owner acceptance (07-owner-acceptance) remains a separate, owner-only act. Screening artifacts use schema `gy.locker-screening.v2`.
- **Purpose:** make the Roadmap v1.4 §5.2 gate-9 evidence bundle fully
  assemblable and independently verifiable from this template alone —
  another agent or reviewer must be able to assemble, digest, and check the
  bundle without further context (Track A-1 acceptance condition,
  blocker-closure plan §6).
- **Adopted layout:** the parent audit's §5 proposed bundle structure
  (`docs/assessments/D5_Operational_Acceptance_Readiness_Audit.md`), verbatim,
  with field names aligned to the two authoritative machine records:
  the producer provenance sidecar and the `graveyield.claims-revalidation.v1`
  evidence record.
- **Status boundary:** this template defines how evidence will be captured and
  bound. It is not evidence, and populating it with real values is an
  owner-authorized operational action (Track C steps C-3..C-6).

## 1. Bundle directory specification

```
d5-acceptance-evidence-<run-date>/
├── MANIFEST.json                     # per-file SHA-256 + byte length; §5.2
│                                     # nine-gate checklist with per-gate status
│                                     # + evidence refs (see §3 below)
├── 01-producer-run/
│   ├── claims-artifact.json          # EXACT sealed artifact v2 bytes (copy-out
│   │                                 # from the Actions run artifact named
│   │                                 # exactly `claims-artifact.json`)
│   ├── claims-artifact.sha256        # producer-computed digest sidecar
│   ├── claims-artifact.bytes         # byte length sidecar
│   ├── claims-artifact-provenance.json  # workflow-written provenance sidecar
│   ├── sink-ledger.json              # EXACT governed ledger bytes dispatched
│   │                                 # with the run (Actions artifact
│   │                                 # `sink-ledger.json` of the SAME run)
│   ├── workflow-metadata.json        # run_id, run_attempt, head_sha
│   │                                 # (= github.sha), workflow path, workflow
│   │                                 # numeric id, conclusion, timestamps
│   └── ci-log.txt                    # full producer workflow log, secret-redacted
├── 02-revalidation/
│   ├── claims-artifact-revalidation.json   # graveyield.claims-revalidation.v1
│   │                                 # record (field contract in §4 below)
│   ├── revalidation-cli-log.txt      # secret-redacted (the CLI never logs the URL)
│   └── provider-independence-attestation.md  # owner record per OD-2/B-2:
│                                      # provider identity, ownership, why the
│                                      # two endpoints are genuinely independent;
│                                      # NO URLs, NO credentials
├── 03-reconciliation/
│   ├── reconciliation-report.md      # holder/balance/supply/Merkle root/leaf/proof
│   │                                 # cross-checks; enumeration-completeness
│   │                                 # evidence (account counts, GPA context
│   │                                 # slots, pagination limitations per
│   │                                 # GY-OPS-RB-05.md:67)
│   ├── custody-locker-report.md      # UNCX lock records, PDA attribution,
│   │                                 # custody resolution, exclusions
│   └── gy-locker-screening-<run_id>.json   # gy.locker-screening.v2 artifact per
│                                      # GY-OPS-RB-05 R7 (operator signature +
│                                      # reviewer_attestation + RFC 8785
│                                      # manifest_sha256)
├── 04-fail-closed-demonstrations/
│   ├── operational-cases.md          # per failure class: real run/refusal
│   │                                 # evidence (see
│   │                                 # fail-closed-demonstration-matrix.md for
│   │                                 # what each demonstration must capture)
│   └── test-coverage-index.md        # cross-reference to automated test
│                                     # coverage — SUPPLEMENTARY ONLY, never
│                                     # acceptance evidence (ODR §6)
├── 05-publication-readback/
│   ├── release-evidence.json         # release id, versioned tag
│   │                                 # claims-artifact-prod-<stamp>-<commit12>,
│   │                                 # per-asset digests + byte lengths, CRC32
│   ├── claims-artifact-manifest.json # the immutable publication manifest asset
│   │                                 # (carries the trustedProducer record)
│   ├── stable-pointer.json           # the claims-artifact-prod pointer object
│   │                                 # (tag object content at activation)
│   └── readback-report.md            # clean-client resolution of the stable
│                                     # pointer → exact-byte verification →
│                                     # verifyDistributionIntegrity result;
│                                     # console posture: GY_CLAIMS_ACTIONABILITY_GATE
│                                     # OFF, GY_D6_D5_ACCEPTANCE_REF unset until
│                                     # owner acceptance (OD-7/B-8)
├── 06-review/
│   ├── independent-review-report.md  # reviewer attestation record — the
│   │                                 # structured fields of
│   │                                 # GY-D5-AGENT-REVIEW-001 §5 (reviewer
│   │                                 # kind/identity, invocation identity,
│   │                                 # scope, procedure version+digest,
│   │                                 # bundle+artifact digests, findings,
│   │                                 # verdict, integrity-limits note),
│   │                                 # per-gate verdicts, explicit "what was
│   │                                 # NOT witnessed" statement
│   └── sign-off.md                   # review completion record — independent-
│                                     # agent attestation per GY-D5-AGENT-REVIEW-
│                                     # 001 (never worded as a human signature);
│                                     # records the attestation-record digest and
│                                     # the detached MANIFEST self-digest (§2
│                                     # rules 7-8); carries no digest of itself
└── 07-owner-acceptance/
    └── D5-ACCEPTANCE-RECORD.md       # owner decision record; only its recorded
                                      # reference value becomes
                                      # GY_D6_D5_ACCEPTANCE_REF (D6-OD-15) —
                                      # and only AFTER reviewer sign-off
```

## 2. Digest and byte-length recipes

Every artifact in the bundle is recorded with its exact SHA-256 and byte
length, computed over the exact copied bytes:

```sh
sha256sum <file> | awk '{print $1}'   # lowercase hex SHA-256
wc -c < <file> | tr -d '[:space:]'    # exact byte length
```

Rules:

1. **Exact-byte discipline.** `claims-artifact.json` and `sink-ledger.json`
   in `01-producer-run/` are byte-exact copies of the Actions run artifacts of
   the SAME producer run (artifact names `claims-artifact.json`,
   `claims-artifact-provenance`, and `sink-ledger.json`; all three uploads use
   `if-no-files-found: error` at `claims-snapshot.yml:253,263,280`). No
   regeneration, re-formatting, or substitution is permitted at any point
   between producer, handoff, revalidation, publication, and readback.
2. **Digest equality chain.** The SHA-256 recorded in the MANIFEST must equal
   (a) the producer sidecar's `artifact_sha256`, (b) the revalidation
   evidence's `artifact_sha256`, (c) the publication release asset digest,
   and (d) the stable-pointer `artifact.sha256`. Any inequality is a
   fail-closed condition, never a note.
3. **MANIFEST self-digest.** `MANIFEST.json` itself is digested after final
   assembly: the lowercase hex SHA-256 of the final `MANIFEST.json` bytes is
   recorded in `06-review/sign-off.md` (the reviewer re-computes it on
   receipt). The MANIFEST does not contain its own digest field.
4. **Locker-screening manifest.** The `gy.locker-screening.v2` artifact's
   `manifest_sha256` is computed per GY-OPS-RB-05 R7: RFC 8785
   canonicalization of the completed artifact minus its top-level
   `manifest_sha256` member; reproducible from the artifact alone and
   re-verified by the independent reviewer (R8) and by CI
   (`scripts/validate-locker-docs-schemas.py`).
5. **No credentials in the bundle.** Logs are secret-redacted before export;
   RPC endpoints appear only as safe endpoint KIND (`public-rpc` |
   `private-rpc`); no URL, token, or key material ever enters any bundle file
   (Roadmap §6.6).
6. **Evidence-bundle digest (frozen pre-review snapshot).**
   `evidence_bundle_digest_sha256` is computed per `GY-D5-AGENT-REVIEW-001`
   §6.2 over the frozen pre-review bundle — exactly the files under sections
   `01-producer-run/` … `05-publication-readback/` listed in §1, each recorded
   as `{path, byte_length, sha256}` (raw copied bytes for every file except
   the screening artifact, whose entry records its FROZEN FORM: the artifact
   minus `manifest_sha256` and minus `reviewer_attestation`, RFC 8785
   canonicalized), sorted by UTF-8 relative path inside the RFC 8785
   canonicalized preimage object `{schema: graveyield.d5-evidence-bundle-
   digest.v1, file_count, files[]}`. **Excluded from the preimage:**
   `MANIFEST.json` itself (finalized only after the review — including it
   would be circular; it is pinned instead by its detached self-digest, rule
   8) and ALL `06-review/` + `07-owner-acceptance/` records (so inserting the
   final attestation after the digest is computed cannot change the bytes the
   digest represents). The bundle is FROZEN at review dispatch: the freeze
   point is the emission of the review-dispatch record, after which the
   frozen files are immutable review inputs. The reviewer identifies the
   exact frozen bundle by the bundle digest, the frozen per-artifact digest
   list, and the MANIFEST self-digest. Computed test vectors:
   `docs/ops/manifest-test-vectors.json` (`bundle_digest_vectors`), enforced
   in CI by `scripts/validate-locker-docs-schemas.py` (matrix D).
7. **Attestation-record digest (detached).**
   `attestation_record_digest_sha256` is the SHA-256 of the exact UTF-8
   bytes of `06-review/independent-review-report.md` (`GY-D5-AGENT-REVIEW-001`
   §6.3): every byte of the record is covered, no canonicalization is applied
   to the authored record, and the record MUST NOT contain its own digest —
   a record containing its own digest could never be verified. The digest is
   stored only in detached locations: the screening artifact's
   `reviewer_attestation.attestation_record_digest_sha256`, the MANIFEST
   `review.attestation_record_digest_sha256`, and `06-review/sign-off.md`.
   Modifying any covered attestation field inside the record invalidates
   every stored copy.
8. **Digest computation order (non-circular).** The digests are computed in
   exactly this order (`GY-D5-AGENT-REVIEW-001` §6.1), each consuming only
   values fixed earlier: freeze → bundle digest (§6.2) → review → attestation
   record → record digest (§6.3) → attestation completion + screening-artifact
   `manifest_sha256` recomputation → MANIFEST finalization (`review` object;
   `signoff_ref` is the PATH `06-review/sign-off.md` only, never a hash —
   hashing sign-off bytes here would create a sign-off/MANIFEST cycle) →
   MANIFEST self-digest recorded detached in `sign-off.md` (the terminal
   record; it carries no digest of itself and is cross-covered by the two
   detached digests it echoes). `MANIFEST.json` contains NO field carrying
   its own digest: the former `review.bundle_manifest_sha256` field was
   circular and is removed (MANIFEST template v1.2.0).

## 3. MANIFEST.json field specification

Field names below are the contract; the machine-readable skeleton is
[`MANIFEST.template.json`](MANIFEST.template.json). Values marked
RUN-TIME do not exist yet and MUST be captured only at run time; values marked
OWNER-DECISION do not exist yet and MUST NOT be invented.

| Field | Source / recipe | Availability |
|---|---|---|
| `bundle.schema` | literal `graveyield.d5-acceptance-bundle-manifest.v1` | definitional |
| `bundle.run_date` | UTC date of the genuine run | RUN-TIME |
| `bundle.run_id` | producer workflow run id (`github.run_id`) | RUN-TIME |
| `bundle.run_attempt` | `github.run_attempt` | RUN-TIME |
| `governing.baseline_heads` | five-repo HEAD table (README baseline format) re-fetched on the run day | RUN-TIME |
| `governing.roadmap` | literal `GraveYield_Revised_Engineering_and_M1_Execution_Roadmap_v1_4.md` + its blob SHA at run time | RUN-TIME |
| `governing.blocker_closure_plan` | `docs/assessments/D5_Operational_Acceptance_Blocker_Closure_Plan.md` + blob SHA | definitional |
| `producer.identity` | pinned `grave-snapshotter-cli` (P125-01 `PINNED_CLAIMS_PRODUCER_IDENTITY`) | definitional |
| `producer.version` | `producer_version` supplied to the publication dispatch and persisted in `claims-artifact-manifest.json` | RUN-TIME |
| `producer.workflow_path` | literal `.github/workflows/claims-snapshot.yml` (registry-verified) | definitional |
| `producer.source_commit` | dispatch commit = `github.sha` = run `head_sha` | RUN-TIME |
| `provenance` | verbatim copy of the workflow sidecar fields: `producer_workflow`, `producer_commit_sha`, `run_id`, `run_attempt`, `toolchain`, `build_flags` (`--release --locked`), `pool`, `commitment`, `lock_evidence` (`rpc`), `sink_ledger_input_sha256`, `artifact_sha256`, `artifact_byte_length`, `artifact_name`, `grade` (`validation-only — NEVER a production claims release`) | RUN-TIME (copied from `claims-artifact-provenance.json`) |
| `artifacts[]` | per bundle file: `name`, `path`, `sha256`, `byte_length`, `origin` (actions-artifact \| release-asset \| cli-output \| manual-record), `captured_at_utc` | RUN-TIME |
| `revalidation` | echoed core fields of the `graveyield.claims-revalidation.v1` record (§4): `artifact_sha256`, `artifact_byte_length`, `artifact_snapshot_slot`, `anchor_slot`, `anchor_ok` (`anchor_slot >= artifact_snapshot_slot`), `commitment`, `endpoint_kind`, `decision` | RUN-TIME |
| `reconciliation` | refs + totals: enumeration `account_count`, `owner_count`, `balance_total`; supply `initial_supply.amount`, `final_supply.amount`; `merkle.root` / `leaf_count` / `tree_depth`; report file refs | RUN-TIME |
| `locker_screening` | `gy.locker-screening.v2` artifact ref, its `manifest_sha256`, `determination` (one of the four RB-05 R6 values), `operator_signature_present`, `reviewer_attestation` presence + `reviewer_kind` (`independent-agent` — the only value permitted by the v2 contract) + `attestation_record_digest_sha256` (§2 rule 7), inventory version + SHA-256 | RUN-TIME |
| `publication` | release id, versioned tag name, stable ref name (`claims-artifact-prod`), pointer object digest, per-asset digests/lengths/CRC32, readback report ref | RUN-TIME |
| `fail_closed_demonstrations[]` | per failure class: demonstrated (yes/no), method, refusal/evidence ref | RUN-TIME |
| `review` | reviewer attestation per `GY-D5-AGENT-REVIEW-001` §5: `reviewer_kind` (`independent-agent`), `agent_identity`, `agent_model_version`, `reviewer_invocation_identity`, `review_scope`, `review_procedure` (name/version/digest), `evidence_bundle_digest_sha256` (frozen pre-review bundle, §2 rule 6), `evidence_artifact_digests[]` (frozen forms, §2 rule 6), `findings`, `verdict`, `attestation_record_digest_sha256` (detached, §2 rule 7), `integrity_limits_note` (quoted verbatim); plus verdict refs and the "what was NOT witnessed" statement ref. The MANIFEST contains NO field carrying its own digest (§2 rule 8) | OWNER-DECISION + RUN-TIME |
| `owner_acceptance` | acceptance record ref; `GY_D6_D5_ACCEPTANCE_REF` value — recorded ONLY after reviewer sign-off (OD-7/B-8) | OWNER-DECISION (post-acceptance) |
| `gate_checklist[]` | nine entries, one per Roadmap §5.2 item: gate id, short name, `status` (PASS \| PARTIAL \| FAIL \| NOT DEMONSTRATED — per the blocker-closure plan §3 vocabulary), `evidence_refs[]` | RUN-TIME (graded on the genuine run) |
| `constraints` | attestations recorded at assembly: `actionability_gate` (`expected_posture` / `runtime_readback_status` / `runtime_evidence_ref` — expected posture is a documented configuration, NOT an observed runtime fact; runtime read-back remains an owner-side D6-track action), `no_secrets_in_bundle`, `retention_location`, `retention_duration` | OWNER-DECISION (retention per OD-1) + RUN-TIME |

### Placeholder convention (no fabricated values)

- `TO-BE-CAPTURED-AT-RUN-TIME` — the value will be produced by the genuine
  run; it does not exist today and must never be pre-filled.
- `OWNER-DECISION-REQUIRED` — the value is an outstanding owner decision
  (OD-1..OD-8 in the blocker-closure plan §5); only an owner decision record
  can supply it.
- `OWNER-READBACK-REQUIRED` — the value requires an authorized owner-side
  read-back of a deployed runtime setting; it is not observable from
  repository inspection or preparation work.
- Any template row found filled with a real value outside an authorized run
  window is treated as fabricated evidence and fails review.

## 4. Alignment with the authoritative machine records

### 4.1 Producer provenance sidecar (`.github/workflows/claims-snapshot.yml`, "Write provenance sidecar" step)

The workflow writes `claims-artifact-provenance.json` with exactly these
fields (verified at HEAD `3f6400d`):

```
producer_workflow, producer_commit_sha, run_id, run_attempt, toolchain,
build_flags, pool, commitment, lock_evidence, sink_ledger_input_sha256,
artifact_sha256, artifact_byte_length, artifact_name, grade
```

Bundle alignment: MANIFEST `provenance` copies this object verbatim;
`sink_ledger_input_sha256` must equal the SHA-256 of `01-producer-run/sink-ledger.json`;
`artifact_sha256` / `artifact_byte_length` must equal the copied artifact's
digest/length. The `grade` field is preserved as-is: the producer artifact is
validation-grade and only becomes release-grade through the separately
authorized publication sequence.

### 4.2 Revalidation evidence record (`graveyield.claims-revalidation.v1`)

Source of truth: `grave-indexer` `src/claimsRevalidation.ts:733-755`
(`ClaimsRevalidationEvidence`). The bundle's
`02-revalidation/claims-artifact-revalidation.json` is the record exactly as
the CLI / publication gate wrote it — never transcribed by hand. Its field
contract (verified at indexer HEAD `690c47a`):

```
schema                          "graveyield.claims-revalidation.v1"
decision                        "pass" | "fail"
verified_at_unix_ms             number
artifact_sha256                 string (exact bytes the gate verified)
artifact_byte_length            number
pool_address, amm_program_id, lp_mint
artifact_snapshot_slot          string (from the artifact)
commitment                      "confirmed" | "finalized"
endpoint_kind                   "public-rpc" | "private-rpc"  — NEVER the URL
anchor_slot                     string (independent verifier's anchored slot)
initial_supply {slot, amount}   first supply read at the anchor
final_supply   {slot, amount}   post-enumeration re-read
enumeration {account_count, owner_count, balance_total, served_slot}
token_locks {records_seen, total_locked, served_slot}
merkle {leaf_count, tree_depth, root}
sink_ledger {verified, input_sha256} | null
checks[]                        per-check ok/fail list
failures[]                      machine-readable {code, message} when failing
```

Key enforced relations the reviewer re-checks (all fail-closed in code):

- `anchor_slot >= artifact_snapshot_slot` — gate 4 semantics
  (`claimsRevalidation.ts:910-924`; failure code `anchor-behind-snapshot`;
  equal is accepted, older is rejected even if balances match).
- `artifact_sha256` / `artifact_byte_length` match the producer bytes
  (evidence-binding validation at the publication boundary, `:1269-1270`).
- `sink_ledger.input_sha256` matches the provenance `sink_ledger_input_sha256`
  and the ledger bytes are the ones transported across the handoff (no CLI
  flag or environment variable can substitute them).
- Supply reads ×2 pinned by `minContextSlot`; served slots below the anchor,
  drift, or missing context fail closed (`state-anchor-missing`, `stale-state`).
- `merkle.root` equals the artifact root re-derived by the deliberately
  separate TS implementation (`merkle-mismatch` otherwise).

### 4.3 Handoff / publication evidence (P125-01)

`05-publication-readback/claims-artifact-manifest.json` (the immutable release
asset) carries the `trustedProducer` record produced by the handoff verifier
(`grave-indexer` `src/claimsProducerHandoff.ts`): validated producer
repository (`GraveYield/graveyield-protocol`), branch (`main`), workflow path
+ ref, immutable numeric workflow id, run id, source SHA, artifact id/name,
zip byte length, SHA-256 of the verified bytes. The bundle preserves it
verbatim; the reviewer checks it against MANIFEST `producer` fields.

### 4.4 Locker screening artifact (`gy.locker-screening.v2`)

Per `docs/ops/GY-OPS-RB-05.md` R7 (runbook v1.1.0): pool, AMM, LP mint, token
program, cluster; RPC endpoint identity, commitment, timestamps, response
slots; inventory version + hash; UNCX PDA derivation + raw response hashes;
per-locker query records; generic custody table + owner classifications;
snapshotter cross-check; determination (one of
`DISQUALIFIED_NON_UNCX_LOCK`, `DISQUALIFIED_UNKNOWN_CUSTODIAN`,
`INCOMPLETE_FAIL_CLOSED`, `QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY`);
limitations acknowledgement; operator signature + reviewer attestation (the
structured `reviewer_attestation` — independent-agent attestation per
`GY-D5-AGENT-REVIEW-001` §5; the v2 contract requires an independent-agent
reviewer and rejects a human identity or countersignature, which satisfy only
the historical runbook v1.0.0 / `gy.locker-screening.v1` contract); RFC 8785
`manifest_sha256`; retention date. A qualified PASS always carries the
mandatory limitation wording (R6): best-effort screening against a ratified
inventory — not universal detection; UNCX is the only query-authoritative
locker in `docs/ops/locker-inventory.json` v1.0.0.

### 4.5 Reviewer attestation records (reproducibility contract)

The `06-review/` records and the MANIFEST `review` object together must let a
later reviewer establish: which agent invocation performed the review (fields
3–5 of the §5 field table), which exact evidence bundle and artifacts were
reviewed (fields 8–9 — the frozen pre-review forms per §2 rule 6), which
review procedure/version was used (field 7), what findings were recorded
(field 10), what verdict was reached (field 11), and whether the attestation
record has changed since it was produced (field 12: recompute the
attestation-record digest per §2 rule 7 and compare). The digest calculation
boundaries — the exact frozen-bundle preimage, the detached attestation-record
digest, and the cycle-free computation order — are normative in
`GY-D5-AGENT-REVIEW-001` §6 and §2 rules 6–8 of this template, with committed
vectors (`docs/ops/manifest-test-vectors.json`) enforced in CI. The integrity-limits
wording of `GY-D5-AGENT-REVIEW-001` §5.1 must be quoted verbatim, never
paraphrased: digests provide integrity checking only — they do not
authenticate reviewer identity or independence and are not signatures. An
agent attestation is never formatted or worded as a human signature.

## 5. Unresolved-fields register (cannot be populated today)

The following are deliberately absent from every file in this package. Each
is gated on a recorded blocker (blocker-closure plan §4) — none may be
invented:

| Missing field | Blocked by |
|---|---|
| Reviewer identity, review verdicts, sign-off, "not witnessed" statement | BL-04 / OD-1 (no independent reviewer appointed) |
| Bundle retention location + duration record | BL-04 / OD-1 (owner must record; RB-05:153 precedent: certification lifetime + ≥2 years) |
| Provider identities, independence attestation, endpoint KINDs | BL-02 / OD-2 (providers unselected; protocol Actions secrets list empty, indexer lacks `GY_REVALIDATION_RPC_URL` — verified live 2026-12-03) |
| Governed sink ledger content and `sink_ledger_input_sha256` | BL-05 / OD-3 (D-04-D owner control; independent review leg needs BL-04) |
| Production parameters (pool, AMM, LP mint, token program) + commitment | BL-07 / OD-4 |
| Producer-run and publication authorizations | BL-01/OD-5, BL-08/OD-6 |
| All run identity fields (run_id, run_attempt, head_sha, toolchain, digests, slots, totals) | BL-09 (0 runs of `claims-snapshot.yml` ever — verified live 2026-12-03) |
| Revalidation record | BL-10 (no `GY_REVALIDATION_RPC_URL`; no `claims-artifact-revalidation.json` exists anywhere) |
| Publication evidence (release id, tag, pointer, readback) | BL-12 (0 releases, 0 tags in `grave-indexer` — verified live 2026-12-03) |
| `GY_D6_D5_ACCEPTANCE_REF` | BL-13 / OD-7 — post-acceptance only; unset in every committed configuration (console `.env.example` documents it commented out) |

## 6. Retention

- Requirement: retain the completed bundle for the certification lifetime
  plus at least two years, or longer if a later owner policy requires it
  (`docs/ops/GY-OPS-RB-05.md:153`; parent audit §5 retention note).
- Gap: Actions run artifacts are uploaded with `retention-days: 30`
  (`claims-snapshot.yml:253,263,280`); workflow logs are retained by GitHub
  for a limited window (90 days by default unless the owner configures
  otherwise). This does NOT satisfy the retention requirement — copy-out into
  the bundle is mandatory immediately after the run (run-day checklist
  RC-3.2; blocker-closure plan R-2). Release assets on the versioned
  publication persist while the release exists, but the bundle must remain
  independently complete regardless of GitHub-side state.
- The retention location and duration are owner decisions recorded under
  OD-1/B-1 and echoed in MANIFEST `constraints.retention_*`.

## 7. What this template does NOT do

- It does not create, populate, or stage any bundle — no run evidence exists.
- It does not mark any gate PASS/PARTIAL/FAIL; the nine-gate matrix lives in
  the blocker-closure plan §3 and is unchanged.
- It does not authorize any dispatch, publication, or deployment.
- It does not contain or reference any secret value, credential-bearing URL,
  or RPC endpoint URL.
