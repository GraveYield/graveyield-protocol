// SPDX-License-Identifier: Apache-2.0
//
// PendingConfigUpdate — singleton timelock queue PDA for GraveVault
// (`GOV-001` / P1.7 / OD-4 Option A / DR-015).
//
// Created by `queue_config_update` (validating params fail-fast before
// queueing), executed after `Clock::unix_timestamp >= eta` by
// `execute_config_update` (only if `proposer == cfg.authority`, preventing
// stale proposals from crossing an authority transfer), and closed (rent
// refunded to `authority`) on execute or `cancel_config_update`.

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

    /// Earliest Unix timestamp at which `execute_config_update` may run
    /// (`queued_at + cfg.timelock_seconds.max(MIN_TIMELOCK_SECONDS)`).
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
        // + (3 + 3 + 3 + 9 + 3 + 9 + 9 + 33 + 3) (Option fields)
        // + 1 (bump) = 132 bytes max allocation.
        let expected_params_space = 3 + 3 + 3 + 9 + 3 + 9 + 9 + 33 + 3;
        let expected_total = 8 + 32 + 8 + 8 + expected_params_space + 1;
        assert_eq!(8 + PendingConfigUpdate::INIT_SPACE, expected_total);

        let rec = PendingConfigUpdate {
            proposer: Pubkey::new_from_array([0x11; 32]),
            queued_at: 1_700_000_000,
            eta: 1_700_259_200,
            params: UpdateProtocolConfigParams {
                lp_holder_share_bps: Some(4_000),
                salvor_share_bps: Some(4_500),
                protocol_share_bps: Some(1_500),
                max_priority_fee_ceiling_lamports: Some(500_000_000),
                max_slippage_bps: Some(300),
                jupiter_dust_threshold_lamports: Some(666_666),
                timelock_seconds: Some(259_200),
                snapshot_oracle: Some(Pubkey::new_from_array([0x22; 32])),
                min_lp_burn_bps: Some(100),
            },
            bump: 253,
        };
        let bytes = borsh::to_vec(&rec).expect("borsh serialize");
        let decoded = PendingConfigUpdate::try_from_slice(&bytes).expect("borsh deserialize");
        assert_eq!(decoded.proposer, rec.proposer);
        assert_eq!(decoded.queued_at, rec.queued_at);
        assert_eq!(decoded.eta, rec.eta);
        assert_eq!(decoded.params, rec.params);
        assert_eq!(decoded.bump, rec.bump);
    }
}
