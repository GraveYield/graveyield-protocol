# OD-2 Disposition Record — Owner Acceptance of Provider Infrastructure Residual Risk (2026-12-11)

- **Decision Identifier:** `OD-2` (`B-2` / `BL-02` / `RC-0.2`)
- **Disposition Date:** 2026-12-11 (UTC+8)
- **Authoritative Decision Record:** [`../../../../decisions/GY-D5-OD2-RESOLUTION-001.md`](../../../../decisions/GY-D5-OD2-RESOLUTION-001.md) (`DR-008` in [`../../../../DECISIONS.md`](../../../../DECISIONS.md))
- **Execution Classification:** Category A only (documentation and governance record — zero public RPC calls, zero secret readback, zero operational authorization)

## Disposition Summary

On 2026-12-11, the protocol owner explicitly resolved **`OD-2`** by accepting the residual risk that **Helius** (`SNAPSHOTTER_RPC_URL` in `GraveYield/graveyield-protocol` and `GraveYield/grave-indexer`) and **Alchemy** (`GY_REVALIDATION_RPC_URL` in `GraveYield/grave-indexer`) may share underlying infrastructure or upstream dependencies.

| Dimension | Recorded Status |
|---|---|
| `OD-2` | **`OWNER-RESOLVED`** — residual infrastructure-dependency risk accepted |
| `BL-02` | **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`** |
| Provider infrastructure independence | **`UNVERIFIED`** |
| Provider attestations | **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`** |
| Independent infrastructure assessment | **`WAIVED AS ACCEPTANCE PREREQUISITE BY OWNER DECISION`** |
| `D5` operational acceptance | **`OPEN`** at **`0/9`** gates |

## Preservation of Historical Track B `OD-2` Artifacts

The existing Track B `OD-2` package files in this directory are preserved **untouched** as historical records of the pre-waiver attestation requests prepared on 2026-12-10:

- [`MANIFEST.json`](MANIFEST.json) (`GY-D5-TRACK-B-OD2-2026-12-10`)
- [`request-a-helius-attestation.md`](request-a-helius-attestation.md) (`GY-D5-TRACK-B-OD2-ART-01` — not transmitted; 0 responses received)
- [`request-b-alchemy-attestation.md`](request-b-alchemy-attestation.md) (`GY-D5-TRACK-B-OD2-ART-02` — not transmitted; 0 responses received)

Under [`GY-D5-OD2-RESOLUTION-001.md`](../../../../decisions/GY-D5-OD2-RESOLUTION-001.md), completing and transmitting those written provider attestations and obtaining an independent infrastructure-independence assessment are **waived as prerequisites for `OD-2` acceptance** under the current D5 profile.

## Mandatory Controls Preserved

Per [`GY-D5-OD2-RESOLUTION-001.md`](../../../../decisions/GY-D5-OD2-RESOLUTION-001.md) §3, all six mandatory controls remain binding:

1. **Hostname-level endpoint-independence enforcement** (`assertRevalidationEndpointIndependence` / `revalidationEndpointIdentityKey` and `rc03-secret-preflight`) remains active.
2. **Mandatory independent-provider revalidation** via Alchemy (`GY_REVALIDATION_RPC_URL`) remains required for every D5 run before publication.
3. **Secret hygiene** prohibits reading back, printing, logging, or committing secret values, URLs, or API keys.
4. **Explicit non-misrepresentation** requires all evidence bundles and reviews to state that provider infrastructure independence is **`UNVERIFIED`** and `BL-02` is **`OWNER-ACCEPTED RESIDUAL RISK — NOT TECHNICALLY VERIFIED`**.
5. **Change control** requires re-evaluating `OD-2` upon provider replacement/rotation, correlated shared-infrastructure incidents, or scope changes beyond the current D5 profile.
6. **Non-authorization** preserves `D5` at **`0/9`** gates and leaves `OD-1`, `OD-3`, `OD-4`, `OD-5`–`OD-8`, and all public RPC/dispatch/publication actions unaffected and unauthorized.
