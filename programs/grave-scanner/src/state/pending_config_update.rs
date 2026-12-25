// SPDX-License-Identifier: Apache-2.0
//
// PendingConfigUpdate — singleton timelock queue PDA for GraveScanner
// (`GOV-001` / P1.7 / OD-4 Option A / DR-015).

use anchor_lang::prelude::*;

use crate::constants::PENDING_CONFIG_UPDATE_SEED;
use crate::instructions::update_protocol_config::UpdateProtocolConfigParams;

#[account]
#[derive(InitSpace)]
pub struct PendingConfigUpdate {
    /// Authority that queued the update. Must still match `cfg.authority`
    /// at execution time (`Unauthorized` otherwise).
    pub proposer: Pubkey,

    /// Unix timestamp when the update was queued.
    pub queued_at: i64,

    /// Earliest Unix timestamp at which `execute_config_update` may run.
    pub eta: i64,

    /// Validated parameter patch to apply atomically on execute.
    pub params: UpdateProtocolConfigParams,

    /// Bump for `[b"pending_config_update"]`.
    pub bump: u8,
}

impl PendingConfigUpdate {
    pub const SEED: &'static [u8] = PENDING_CONFIG_UPDATE_SEED;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_config_update_layout_and_roundtrip() {
        // 8 (disc) + 32 (proposer) + 8 (queued_at) + 8 (eta)
        // + (9 + 3 + 9 + 9 + 9 + 9 + 33 + 33 + 9) (Option fields)
        // + 1 (bump) = 180 bytes max allocation.
        let expected_params = 9 + 3 + 9 + 9 + 9 + 9 + 33 + 33 + 9;
        assert_eq!(
            8 + PendingConfigUpdate::INIT_SPACE,
            8 + 32 + 8 + 8 + expected_params + 1
        );

        let rec = PendingConfigUpdate {
            proposer: Pubkey::new_from_array([0x33; 32]),
            queued_at: 1_700_000_000,
            eta: 1_700_259_200,
            params: UpdateProtocolConfigParams {
                inactivity_seconds: Some(7_776_000),
                price_collapse_bps: Some(9_900),
                min_tvl_lamports: Some(500_000_000),
                anchor_staleness_seconds: Some(518_400),
                lp_burn_dust_threshold: Some(1_000),
                cert_ttl_seconds: Some(3_600),
                activity_oracle: Some(Pubkey::new_from_array([0x44; 32])),
                launch_price_oracle: Some(Pubkey::new_from_array([0x55; 32])),
                timelock_seconds: Some(259_200),
            },
            bump: 252,
        };
        let bytes = borsh::to_vec(&rec).expect("borsh serialize");
        let decoded = PendingConfigUpdate::try_from_slice(&bytes).expect("borsh deserialize");
        assert_eq!(decoded.proposer, rec.proposer);
        assert_eq!(decoded.params, rec.params);
        assert_eq!(decoded.bump, rec.bump);
    }
}
