# Track B OD-3 Disposition Record (2026-12-16)

- **Decision / Precondition / Blocker:** `OD-3` / `RC-0.5` / `B-4` (`BL-05`)
- **Governing Decision Record:** [`GY-D5-OD3-SINK-LEDGER-001.md`](../../../../decisions/GY-D5-OD3-SINK-LEDGER-001.md) (`DR-010`)
- **Governed Ledger Artifact:** [`gy-sink-ledger-fishin-wsol-2026-12-16-v1.json`](gy-sink-ledger-fishin-wsol-2026-12-16-v1.json)
- **Exact Byte Length / SHA-256:** `297` bytes · `14c63bafbdffac4cb1844f467ee7d1c724cfffdd0f72311eb0ddc6e4ca1b9603`
- **Disposition:** **`OWNER-CLOSED`** (`D-04-D` owner approval + fresh-context independent-agent `CONCUR` attestation recorded on 2026-12-16; canonical on `main` upon PR merge)

## Summary

All `7` FISHIN/WSOL LP token accounts (`5812953404769` raw LP tokens at finalized slot `482034599`) are initialized canonical ATAs owned by on-curve System Program (`11111111111111111111111111111111`) EOAs (`executable: false`, `data_len: 0` at finalized slot `482097268`), with zero GraveYield protocol/treasury affiliation, zero burn/incinerator addresses, and zero PDAs. The explicit-empty governed ledger (`entries: []`) satisfies `gy.sink-ledger.v1` and `D-04-D`.

## Non-Authorization Boundary

`GY-OPS-RB-05` locker screening (`RC-0.7` / `BL-06`) and `OD-5` dispatch authorization (`RC-0.8`) remain open. `GY_CLAIMS_ACTIONABILITY_GATE=OFF` and D5 remains **`0 of 9` gates passed (`NOT READY`)**.
