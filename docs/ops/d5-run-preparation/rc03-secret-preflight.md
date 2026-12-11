# RC-0.3 Read-Only Secret Preflight (Protocol)

- **Workflow:** `.github/workflows/rc03-secret-preflight.yml`
- **Trigger & permissions:** `workflow_dispatch` only (no inputs), `permissions: {}`.
- **Secret checked:** `SNAPSHOTTER_RPC_URL` on `GraveYield/graveyield-protocol`.
- **Checks performed:** Presence, non-empty / non-whitespace-only value, valid `http://` or `https://` URL syntax, and non-empty hostname. No network or RPC calls are made, and no secret values are printed or serialized.

## Limitations

1. **No cross-repository equality check:** GitHub Actions secrets are repository-scoped. This workflow cannot verify that `SNAPSHOTTER_RPC_URL` in `GraveYield/graveyield-protocol` is byte-for-byte identical to `SNAPSHOTTER_RPC_URL` in `GraveYield/grave-indexer`. Cross-repository equality requires a separate owner-side configuration check or explicit owner attestation.
2. **No reachability or cluster check:** URL syntax validation does not prove the endpoint is reachable or that it serves Solana Mainnet-Beta (`getGenesisHash` is not called).
3. **No infrastructure-independence check:** Provider infrastructure independence (`OD-2` / `BL-02`) is not verified here.
4. **No gate closure:** Passing this preflight does not close `RC-0.3` or authorize D5 dispatch (`OD-5`).
