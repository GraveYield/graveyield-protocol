// SPDX-License-Identifier: Apache-2.0
//
// See programs/grave-scanner/src/instructions/mod.rs for the rationale on
// `#[allow(ambiguous_glob_reexports)]`. Anchor 0.32.x's `#[program]` macro
// required the glob form (still required under 1.2.2) to bring each
// instruction's auto-generated CPI/client helper modules into scope.

#[allow(ambiguous_glob_reexports)]
pub use claim_lp_proceeds::*;
#[allow(ambiguous_glob_reexports)]
pub use emergency_pause::*;
#[allow(ambiguous_glob_reexports)]
pub use governance::*;
#[allow(ambiguous_glob_reexports)]
pub use initialize::*;
#[allow(ambiguous_glob_reexports)]
pub use salvage_pool::*;
#[allow(ambiguous_glob_reexports)]
pub use sweep_dust::*;
#[allow(ambiguous_glob_reexports)]
pub use update_protocol_config::*;
#[allow(ambiguous_glob_reexports)]
pub use withdraw_protocol_treasury::*;

pub mod claim_lp_proceeds;
pub mod emergency_pause;
pub mod governance;
pub mod initialize;
pub mod salvage_pool;
pub mod sweep_dust;
pub mod update_protocol_config;
pub mod withdraw_protocol_treasury;
