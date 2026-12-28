# Quickstart & Toolchain

## Pinned Toolchain

Verify your local environment with `./scripts/check-toolchain.sh`.

| Tool | Pinned Version | Notes |
| --- | --- | --- |
| Solana CLI | `3.0.10` | Local builds and host tests (Agave CLI `v4.5.1` required for `SIMD-0500` sBPF v3 Testnet deploys) |
| Anchor | `1.2.2` | Program framework |
| Rust | `1.91.1` (stable) | Pinned via `rust-toolchain.toml` |
| Node.js | `24 LTS` | Workspace runtime |
| pnpm | `9.12.0` | Monorepo package manager |

## Repository Layout

```text
graveyield-protocol/
├── programs/
│   ├── grave-scanner/   # Anchor: 6-criteria evaluation, two-phase certification
│   └── grave-vault/     # Anchor: atomic salvage, 40/40/20 settlement, Merkle claims
├── snapshotter/         # Rust deterministic LP snapshotter & Merkle tree builder
├── sdk/                 # TypeScript salvor SDK & Ed25519 attestation builders
├── indexer/             # Off-chain GraveScanner v2 indexer (TypeScript)
├── ops/                 # Operational services, observability, and scenarios
├── adversary/           # 15-class adversarial security test battery
├── scripts/             # Toolchain checks, fork harness, and Testnet drills
└── docs/                # Canonical living specifications & decision records
```

## Build & Test Commands

```bash
# Install workspace dependencies
pnpm install

# Build Anchor programs
anchor build

# TypeScript typecheck across all packages
pnpm -r typecheck

# Rust formatting & clippy lints
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings

# Rust host unit test suites
cargo test -p grave-scanner --lib
cargo test -p grave-vault --lib
cargo test -p grave-snapshotter

# TypeScript workspace tests (sdk, indexer, ops, adversary)
pnpm -r test

# Mainnet-fork Raydium V4 + Jupiter v6 lifecycle harness (requires Mainnet RPC)
bash scripts/build_fork_harness.sh
```

{% hint style="info" %}
**Note on `anchor test`:** The current `Anchor.toml` has no `[scripts] test` entry, so `anchor test` only compiles programs. Use the `cargo test`, `pnpm -r test`, and fork harness commands above for full test coverage.
{% endhint %}

## Canonical Specifications in Git

When any summary or published snapshot disagrees with the canonical living specifications in the repository, the living specs win in this precedence order:

1. `docs/PROTOCOL_SPEC.md`
2. `docs/whitepaper.md`
3. `docs/error_codes.md` (mirrored from `programs/*/src/errors.rs`)
4. `docs/architecture/charter-invariants.md`
