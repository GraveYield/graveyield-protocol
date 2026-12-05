# scripts/

Operational and development scripts for GraveYield Protocol.

| Script | Purpose |
|--------|---------|
| `copy_out_run_artifacts.sh` | D5 run-day copy-out (RC-1.2): downloads the three Actions artifacts of an authorized `claims-snapshot.yml` run with full production-identity lock-step, digest/byte-length capture, and secret-redacted log export. The credential enters only via a 0600 temporary curl config (never argv); the API endpoint is pinned to `https://api.github.com` in production (a loopback-only test override exists solely under explicit `GY_TEST_MODE=1`); the destination is fail-closed against overwrite/mixing; archives are integrity- and path-checked before extraction. See the script header for actual security properties and residual limitations. |
| `init_evidence_bundle.sh` | D5 evidence-bundle skeleton initializer (RC-1.1, evidence-bundle-template §1): placeholders only — synthesizes no artifacts. |
| `tests/copy_out_run_artifacts_test.sh` | Test battery for `copy_out_run_artifacts.sh` against `tests/fake_github_api.py` (synthetic token, local synthetic API, temporary directories): 103 assertions covering credential hygiene, endpoint pinning + test-mode gating (zero-request proofs via a request-logging server), enumerated conflict-action collisions, destination collision, workflow-identity, artifact-set, and HTTP-failure fail-closed paths. Runs in CI (`copyout-tooling-tests` job). |
| `check-toolchain.sh` | Verify pinned versions of solana, anchor, rust, node, pnpm. |
| `terminology-lint.sh` | Enforce GraveYield's canonical v4.0 vocabulary across the repo. Runs in CI. |
| `build_fork_harness.sh` | Build both programs + Jupiter stub with `cargo build-sbf`, fetch real mainnet fixtures, run all seven fork suites. Nightly in CI (`.github/workflows/fork-harness.yml`) and via the `fork-harness` PR label. |
| `fetch_v4_fork_fixtures.mjs` | Fetch + cross-validate the mainnet Raydium V4 state and program ELFs the fork suites fork against. Invoked by `build_fork_harness.sh`. |
| `devnet/deploy_devnet.sh` | Build both programs with `cargo build-sbf` and deploy them to devnet under the devnet program IDs (identity + funding gated). Runbook: [`../docs/DEVNET.md`](../docs/DEVNET.md). |
| `devnet/protocol_admin.mjs` | Devnet/rehearsal administration: ProtocolConfig initialization, emergency pause/unpause, config readback, and the full emergency-control drill (including the intruder-rejection assertion). |
| `devnet/local_rehearsal.sh` | SUPERSEDED (refuses with guidance): NS-2-era rehearsal predating the Devnet-only deploy gate and the explicit-governance-authority rules. Use `devnet/local_rehearsal_ns3.sh`. |

## Usage

```bash
# Manual toolchain check (run locally before opening a PR).
bash ./scripts/check-toolchain.sh

# Manual terminology lint.
bash ./scripts/terminology-lint.sh
```

Both scripts are also invoked by `.github/workflows/ci.yml`.

## Adding new scripts

Keep scripts:

- POSIX-compatible bash (`#!/usr/bin/env bash`) with `set -euo pipefail` at the top.
- Self-contained — no implicit dependencies on the developer's local config.
- Documented in this README with a one-line purpose.
