# OD-2 Provider Infrastructure Independence Attestation Request — Request A (Helius)

- **Artifact ID:** `GY-D5-TRACK-B-OD2-ART-01`
- **Package ID:** `GY-D5-TRACK-B-OD2-2026-12-10` (manifest: [`MANIFEST.json`](MANIFEST.json))
- **Decision ID:** `OD-2 / BL-02`
- **Governing Allocation Record:** `GY-D5-TRACK-B-001` ([`rpc-provider-allocation.md`](../../rpc-provider-allocation.md))
- **Prepared Date:** 2026-12-10 (UTC+8)
- **Evidence Classification:** `derived` (prepared attestation request; not provider-issued evidence)
- **Submission Status:** **PREPARED — NOT YET TRANSMITTED** — Transmission was held because the available connected account was not the authorized GraveYield project account. Owner transmission through the authorized project account remains pending.
- **Provider Response Status:** **NO RESPONSE RECEIVED** (`UNVERIFIED`)
- **Target Provider:** Helius (`Helius Blockchain Technologies Inc.`)
- **Verified Official Channels:**
  - Technical / Account Email Support: `support@helius.xyz` (source: https://www.helius.dev/docs/support/contact-support)
  - Enterprise / Security Escalation Portal: https://www.helius.dev/contact (source: https://www.helius.dev/contact)
  - Dashboard Chat Support: Helius Developer plan and higher dashboard (if applicable to the owner's existing account)
- **Allocated Role:** Solana Mainnet-Beta snapshot producer (`SNAPSHOTTER_RPC_URL` — secret name only; no URL, API key, or credentials disclosed).
- **Authorization Boundary:** This request seeks technical infrastructure documentation only. It does not authorize plan upgrades, billing commitments, new accounts, or contractual modifications.

---

## Ready-to-Send Request Text (Request A — Helius)

**To:** Helius Technical, Infrastructure, Security, or Enterprise Support (`support@helius.xyz`)  
**From:** GraveYield Protocol Project Owner (authorized GraveYield project account)  
**Subject:** Technical Attestation Request — Solana Mainnet-Beta RPC Infrastructure Independence (GraveYield Protocol)

Hello Helius Infrastructure / Security / Enterprise Support Team,

GraveYield Protocol uses Helius Solana Mainnet-Beta JSON-RPC services (standard Solana JSON-RPC read methods: `getAccountInfo`, `getProgramAccounts`, and `getTokenSupply` at `finalized` commitment) for our deterministic LP-holder snapshot producer. As part of our operational acceptance controls, we pair Helius (producer) with a separate commercial provider, **Alchemy** (`Alchemy Insights, Inc.`), as our independent state revalidation RPC provider.

To document and verify whether our producer and revalidation read paths rely on genuinely independent underlying infrastructure (rather than merely separate brands or endpoints), we respectfully request a brief written technical statement from an authorized Helius representative addressing the following points for the **Helius Solana Mainnet-Beta RPC service**:

1. **Operating / Legal Entity:** The legal or operating entity responsible for providing the Helius Solana Mainnet-Beta RPC service.
2. **RPC Node Operation:** Whether Helius operates its own Solana RPC nodes (bare-metal or self-managed) or relies on third-party RPC node operators for Solana Mainnet-Beta JSON-RPC traffic.
3. **Hosting / Cloud Infrastructure:** The primary categories or providers of hosting, bare-metal, datacenter, or cloud infrastructure supporting Helius Solana Mainnet-Beta RPC nodes and API ingress (without requiring disclosure of confidential internal topology).
4. **Material Subcontractors / Upstream RPC Dependencies:** Any material infrastructure subcontractors, upstream RPC providers, or shared data-source dependencies in the Solana Mainnet-Beta JSON-RPC read path.
5. **Independence Relative to Alchemy:** To the extent Helius can determine, whether Helius shares Solana RPC node operators, upstream RPC infrastructure, or critical read-path dependencies with **Alchemy** (`Alchemy Insights, Inc.`).
6. **Failure-Domain Separation:** Whether Helius can substantiate independent operational failure domains for its Solana Mainnet-Beta RPC service (e.g., independent node fleet, routing, and failover).
7. **Known Common-Mode Failure Risks:** Any known common-mode failure risks relevant to Solana Mainnet-Beta JSON-RPC reads (beyond the shared Solana Mainnet-Beta consensus cluster and Agave/Solana validator client software).
8. **Scope & Limitations:** The scope of the response (e.g., shared vs. dedicated RPC tiers, geographic regions) and any material limitations on what Helius can attest.
9. **Effective Date:** The effective date of the information provided.
10. **Authorized Representative:** The name, title, or accountable function of the Helius representative issuing the written response.

**Confidentiality & Scope Note:** We do not require disclosure of proprietary internal architecture, private IP addresses, or confidential security configurations—only high-level infrastructure categories and dependency statements reasonably necessary to evaluate operational independence. For security hygiene, we have intentionally omitted our API keys and endpoint URLs from this correspondence (we can verify our project/account ID via our authenticated dashboard or follow-up if needed).

Thank you for your time and assistance.

Best regards,  
GraveYield Protocol — Project Owner
