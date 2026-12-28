# Network Deployments

## Solana Testnet — Scope A (Active)

Both `grave_scanner` and `grave_vault` (`v1.1.0`, compiled with `--features testnet --arch v3` for `SIMD-0500` sBPF v3 compatibility) are deployed and independently verified on Solana Testnet.

| Parameter | Verified Value |
| --- | --- |
| **Cluster** | Solana Testnet (`https://api.testnet.solana.com`) |
| **Genesis Hash** | `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY` |
| **Verification Slot (`B-RO`)** | `481381338` |
| **Live 0-Byte Rent Floor** | `329,600` lamports |

### Program IDs & On-Chain Accounts

| Component | Address |
| --- | --- |
| `grave_scanner` Program ID | `HdQCYsmsBunyhDjEadwREY9enkp8iLGETYpPgkT1DdcG` |
| `grave_scanner` `ProtocolConfig` PDA | `EHwVwAVLPYq8SLq2QJ8mNxj4swgYW1wJRutRB2h2jqzh` |
| `grave_vault` Program ID | `5hsG8qUiRv1hhYo9L9eLPXB1nH4MXpiHUjjASftqMH5o` |
| `grave_vault` `ProtocolConfig` PDA | `FQoNzCwZGefowtR8mTBJWvygLtQegTDE6YnU4RuBjYPR` |
| `protocol_treasury` PDA | `5zreeAZHd15UPdRUPjgAGA7Mi5trHvHff71Q2sCUE8oM` |
| Governance Authority (Testnet) | `8zFoYgqbjaPhg73H51dM9WJjromkSkrDdQsHMPZkRJzW` |

### Verified ELF Byte Parity (sBPF v3)

| Program | ELF Size | SHA-256 Digest |
| --- | --- | --- |
| `grave_scanner` | `352,824` bytes | `5121e3db024ae7dcdaa266c94c04895f187e76dcf48c56980295e50eb1dddd10` |
| `grave_vault` | `444,992` bytes | `bb89c1316f70a3e5affb0523df1893500411eedfdb111f2e2731b6188b1874ab` |

### Mainnet-Parity Configuration on Testnet

* **Scanner:** `inactivitySeconds = 7,776,000` (90d), `priceCollapseBps = 9,900` (99%), `minTvlLamports = 500,000,000` (0.5 SOL), `anchorStalenessSeconds = 1,209,600` (14d), `lpBurnDustThreshold = 1,000`, `certTtlSeconds = 3,600` (1h), `timelockSeconds = 259,200` (72h).
* **Vault:** `lpHolderShareBps = 4,000` (40%), `salvorShareBps = 4,000` (40%), `protocolShareBps = 2,000` (20%), `maxSlippageBps = 300` (3%), `minLpBurnBps = 100` (1%), `jupiterDustThresholdLamports = 666,666`, `timelockSeconds = 259,200` (72h).

{% hint style="info" %}
**Scope A Boundary:** External AMM/router programs (`raydium_v4`, `jupiter_v6`, `openbook_v1`, `uncx_locker`) are not executable on Solana Testnet (`0/4` executable). Full Raydium V4 + Jupiter v6 CPI salvage is verified on Mainnet-fork bytecode.
{% endhint %}

## Solana Mainnet-Beta

**Status:** Locked (`OD-6` / `KEYS-003`). Mainnet deployment requires completion of Phase 4.5 Testnet governance & soak exit gates, Squads v4 multisig custody setup, and independent external security audits.
