# OD-2 Provider Infrastructure Independence Attestation Request — Request B (Alchemy)

- **Artifact ID:** `GY-D5-TRACK-B-OD2-ART-02`
- **Package ID:** `GY-D5-TRACK-B-OD2-2026-12-10` (manifest: [`MANIFEST.json`](MANIFEST.json))
- **Decision ID:** `OD-2 / BL-02`
- **Governing Allocation Record:** `GY-D5-TRACK-B-001` ([`rpc-provider-allocation.md`](../../rpc-provider-allocation.md))
- **Prepared Date:** 2026-12-10 (UTC+8)
- **Evidence Classification:** `derived` (prepared attestation request; not provider-issued evidence)
- **Submission Status:** **PREPARED — NOT YET TRANSMITTED** — Transmission was held because the available connected account was not the authorized GraveYield project account. Owner transmission through the authorized project account remains pending.
- **Provider Response Status:** **NO RESPONSE RECEIVED** (`UNVERIFIED`)
- **Target Provider:** Alchemy (`Alchemy Insights, Inc.`)
- **Verified Official Channels:**
  - Technical / Account Email Support: `support@alchemy.com` (source: https://www.alchemy.com/blog/introducing-support-tickets)
  - Dashboard Support Widget: Alchemy Dashboard (Pylon ticketing system)
  - Security / Compliance Reference: `security@alchemy.com` (https://www.alchemy.com/security) and Alchemy Trust Center (https://trust.alchemy.com/)
- **Allocated Role:** Solana Mainnet-Beta independent state revalidation (`GY_REVALIDATION_RPC_URL` — secret name only; no URL, API key, or credentials disclosed).
- **Authorization Boundary:** This request seeks technical infrastructure documentation only. It does not authorize plan upgrades, billing commitments, new accounts, or contractual modifications.

---

## Ready-to-Send Request Text (Request B — Alchemy)

**To:** Alchemy Technical, Infrastructure, Security, or Enterprise Support (`support@alchemy.com`)  
**From:** GraveYield Protocol Project Owner (authorized GraveYield project account)  
**Subject:** Technical Attestation Request — Solana Mainnet-Beta RPC Infrastructure Independence (GraveYield Protocol)

Hello Alchemy Infrastructure / Security / Enterprise Support Team,

GraveYield Protocol uses Alchemy's Solana Mainnet-Beta JSON-RPC service (standard Solana JSON-RPC read methods: `getAccountInfo`, `getProgramAccounts`, and `getTokenSupply` at `finalized` commitment) as our independent state revalidation provider. In our operational acceptance architecture, Alchemy independently revalidates LP-holder state produced via a separate commercial provider, **Helius** (`Helius Blockchain Technologies Inc.`).

While we note Alchemy's public security documentation (referencing AWS, GCP, and Cloudflare for general cloud security), our governance controls require service-specific written confirmation for the **Alchemy Solana Mainnet-Beta RPC service**. We respectfully request a brief written technical statement from an authorized Alchemy representative addressing the following points:

1. **Operating / Legal Entity:** The legal or operating entity responsible for providing the Alchemy Solana Mainnet-Beta RPC service (e.g., Alchemy Insights, Inc.).
2. **RPC Node Operation:** Whether Alchemy operates its own Solana Mainnet-Beta RPC nodes or relies on third-party Solana RPC node operators or upstream infrastructure partners.
3. **Hosting / Cloud Infrastructure:** The primary hosting, cloud, or datacenter infrastructure providers specifically supporting Alchemy's Solana Mainnet-Beta RPC service (beyond general corporate cloud infrastructure).
4. **Material Subcontractors / Upstream RPC Dependencies:** Any material infrastructure subcontractors, upstream Solana RPC providers, or shared data-source dependencies in the Solana Mainnet-Beta JSON-RPC read path.
5. **Independence Relative to Helius:** To the extent Alchemy can determine, whether Alchemy shares Solana RPC node operators, upstream RPC infrastructure, or critical read-path dependencies with **Helius** (`Helius Blockchain Technologies Inc.`).
6. **Failure-Domain Separation:** Whether Alchemy can substantiate independent operational failure domains for its Solana Mainnet-Beta RPC service (e.g., independent node fleet, multi-region failover, and routing).
7. **Known Common-Mode Failure Risks:** Any known common-mode failure risks relevant to Solana Mainnet-Beta JSON-RPC reads (beyond the shared Solana Mainnet-Beta consensus cluster and Agave/Solana validator client software).
8. **Scope & Limitations:** The scope of the response (e.g., standard/pay-as-you-go vs. enterprise tiers, geographic regions) and any material limitations on what Alchemy can attest.
9. **Effective Date:** The effective date of the information provided.
10. **Authorized Representative:** The name, title, or accountable function of the Alchemy representative issuing the written response.

**Confidentiality & Scope Note:** We do not require disclosure of proprietary internal architecture, private IP addresses, or confidential security configurations—only high-level infrastructure categories and dependency statements reasonably necessary to evaluate operational independence. For security hygiene, we have intentionally omitted our API keys and endpoint URLs from this correspondence (we can verify our Alchemy App/Account ID via our authenticated dashboard support ticket if needed).

Thank you for your time and assistance.

Best regards,  
GraveYield Protocol — Project Owner
