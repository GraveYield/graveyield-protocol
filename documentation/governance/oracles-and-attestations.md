# Oracles & Attestations

GraveYield minimizes trust by verifying all off-chain evidence on-chain using Solana's native `ed25519_program` signature verification precompile. Every attestation instruction must be immediately preceded by a canonical `ed25519_program` verify instruction in the same transaction.

## Attestation Types

| Attestation | Program & Instruction | Payload Size | Freshness Check | Oracle Key Field |
| --- | --- | --- | --- | --- |
| **C1 Activity** | `grave_scanner::evaluate_pool_phase_1` & `_2` | **112 bytes** | `SlotHashes` sysvar (~512 slots) | `ProtocolConfig.activity_oracle` |
| **C2 Launch Price (`ORACLE-001`)** | `grave_scanner::record_launch_price` | **168 bytes** | None (historical fact; init-once PDA) | `ProtocolConfig.launch_price_oracle` |
| **Snapshot (`GY_SNAP1`, `DR-014`)** | `grave_vault::salvage_pool` | **192 bytes** | `SlotHashes` sysvar (~512 slots) | `ProtocolConfig.snapshot_oracle` |

## Precompile Security Checks (Fail-Closed)

For every Ed25519-verified instruction, the on-chain program inspects the Instructions sysvar and enforces:

1. **Adjacency:** The `ed25519_program` verify instruction must sit immediately before the protocol instruction (`current_index - 1`).
2. **No CPI-wrapper spoofing:** The top-level instruction at `current_index` must target `grave_scanner::ID` or `grave_vault::ID` directly.
3. **Canonical offsets:** Exactly `1` signature (`data[0] == 1`), pinned public-key and signature offsets (`16` and `48`), and exact `message_data_offset` / `message_data_size` matching the embedded attestation bytes.
4. **Signer match:** The verified public key must equal the non-zero oracle key stored in `ProtocolConfig`.
5. **Domain & pool binding:** Domain tags, `(amm_program_id, pool_address)`, token mints, and supply/price fields must match the instruction parameters and live pool accounts byte-for-byte.

## Oracle Scope (`DR-016`)

* **`ORACLE-001` is the sole v1.0 C2 mechanism.** There is **zero Pyth dependency** in the v1.0 codebase. Pyth integration is deferred to v1.1 and requires a separate specification decision before entering any production path.
* **Timelocked key rotation (`DR-015`):** Rotating `activity_oracle`, `launch_price_oracle`, or `snapshot_oracle` goes through the bytecode-enforced **72-hour timelock** (`queue_config_update` → wait `>= 259,200`s → `execute_config_update`).
