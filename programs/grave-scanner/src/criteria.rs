// SPDX-License-Identifier: Apache-2.0
//
// Shared 6-criterion derelict-pool evaluator. Used by both
// `evaluate_pool_phase_1` and `evaluate_pool_phase_2` so that the
// definition of "derelict" lives in exactly one place.
//
// Inputs are pre-extracted by the calling handler (via the `adapters`
// module for AMM-specific account layouts and locker introspection).
// This module is a pure function over those inputs — no I/O, no
// `Clock::get` — which makes it cheaply testable and audit-friendly.
//
// Spec reference: GraveYield Whitepaper v4.0.1 §3, Combined Tech Doc
// v3.0.1 §3.5.

use anchor_lang::prelude::*;

use crate::constants::MIN_EPOCH_CONFIRMATION;
use crate::errors::GraveScannerError;

// =====================================================================
// Bitmap layout for the six criteria. The full mask is 0b0011_1111 = 0x3F.
// EligibilityAnchor and EligibilityCert both store an 8-bit bitmap field.
// =====================================================================

pub const CRITERION_INACTIVITY: u8 = 1 << 0; //         0x01 — Criterion 1
pub const CRITERION_PRICE_COLLAPSE: u8 = 1 << 1; //     0x02 — Criterion 2
pub const CRITERION_MIN_TVL: u8 = 1 << 2; //            0x04 — Criterion 3
pub const CRITERION_LP_NOT_BURNED: u8 = 1 << 3; //      0x08 — Criterion 4
pub const CRITERION_NO_LOCK: u8 = 1 << 4; //            0x10 — Criterion 5
pub const CRITERION_EPOCH_CONFIRMED: u8 = 1 << 5; //    0x20 — Criterion 6

/// All six criteria satisfied. v4.0 mask is `0b00111111`.
pub const ALL_CRITERIA_MASK: u8 = CRITERION_INACTIVITY
    | CRITERION_PRICE_COLLAPSE
    | CRITERION_MIN_TVL
    | CRITERION_LP_NOT_BURNED
    | CRITERION_NO_LOCK
    | CRITERION_EPOCH_CONFIRMED;

// =====================================================================
// Pure inputs and thresholds. No Anchor accounts; trivially unit-testable.
// =====================================================================

/// Inputs collected by the instruction handler before evaluation.
///
/// Price fields use Q64.64 fixed-point representation — `quote_per_base`
/// = `(quote_reserve as u128) << 64 / (base_reserve as u128)`. The
/// `current_tvl_lamports` is the residual WSOL quote-side value of the pool
/// expressed in lamports (v1.0 enforces WSOL quote; stable-quote pools are
/// v1.1 scope).
#[derive(Clone, Copy, Debug)]
pub struct CriteriaInputs {
    /// Last on-chain swap timestamp (unix seconds).
    pub last_swap_unix_ts: i64,
    /// Current on-chain time (unix seconds).
    pub current_unix_ts: i64,
    /// Recorded launch price as quote-per-base in Q64.64.
    pub launch_price_q64x64: u128,
    /// Current pool price as quote-per-base in Q64.64.
    pub current_price_q64x64: u128,
    /// Total residual TVL of the pool in WSOL lamports (v1.0; non-WSOL quote
    /// pools are v1.1 scope).
    pub current_tvl_lamports: u64,
    /// Outstanding LP token supply.
    pub lp_supply: u64,
    /// LP tokens currently locked in any external locker contract.
    pub lp_locked_amount: u64,
    /// Current Solana epoch.
    pub current_epoch: u64,
    /// `EligibilityAnchor.first_eligible_epoch` — required only for Phase 2.
    pub anchor_first_eligible_epoch: Option<u64>,
}

/// Thresholds extracted from `ProtocolConfig`. Passed by value so the
/// evaluator does not need an Anchor `Account` reference.
#[derive(Clone, Copy, Debug)]
pub struct CriteriaThresholds {
    pub inactivity_seconds: u64,
    pub price_collapse_bps: u16,
    pub min_tvl_lamports: u64,
    pub lp_burn_dust_threshold: u64,
}

/// Phase tag — Phase 1 stamps `first_eligible_epoch`, Phase 2 enforces the
/// multi-epoch confirmation gap.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    One,
    Two,
}

// =====================================================================
// Evaluator.
// =====================================================================

/// Evaluate all six derelict-pool criteria. Returns the criteria bitmap
/// when every criterion passes; otherwise returns `Err(PoolNotEligible)`
/// (or a more specific error for the multi-epoch path).
///
/// The evaluator short-circuits on the first miss for both deterministic
/// gas cost and clearer audit traces. Callers that want to write a
/// partial bitmap (e.g. for off-chain diagnostics) should call the
/// per-criterion helpers directly.
pub fn evaluate(
    inputs: &CriteriaInputs,
    thresholds: &CriteriaThresholds,
    phase: Phase,
) -> Result<u8> {
    let mut bitmap: u8 = 0;

    // Criterion 1 — inactivity.
    require!(
        inputs.current_unix_ts >= inputs.last_swap_unix_ts,
        GraveScannerError::InvalidClock
    );
    let elapsed_seconds = u128::try_from(
        i128::from(inputs.current_unix_ts)
            .checked_sub(i128::from(inputs.last_swap_unix_ts))
            .ok_or(GraveScannerError::MathOverflow)?,
    )
    .map_err(|_| GraveScannerError::MathOverflow)?;
    require!(
        elapsed_seconds >= u128::from(thresholds.inactivity_seconds),
        GraveScannerError::PoolNotEligible
    );
    bitmap |= CRITERION_INACTIVITY;

    // Criterion 2 — price collapse.
    require!(
        inputs.launch_price_q64x64 > 0,
        GraveScannerError::LaunchPriceNotFound
    );
    let drop_bps = compute_drop_bps(inputs.launch_price_q64x64, inputs.current_price_q64x64)?;
    require!(
        drop_bps >= thresholds.price_collapse_bps,
        GraveScannerError::PoolNotEligible
    );
    bitmap |= CRITERION_PRICE_COLLAPSE;

    // Criterion 3 — residual TVL.
    require!(
        inputs.current_tvl_lamports >= thresholds.min_tvl_lamports,
        GraveScannerError::PoolNotEligible
    );
    bitmap |= CRITERION_MIN_TVL;

    // Criterion 4 — LP supply not burned to dust.
    //
    // Strict ">" so that a `lp_burn_dust_threshold` of 0 still rejects
    // pools whose LP supply has been entirely incinerated (LP supply == 0
    // is unambiguously "burned").
    require!(
        inputs.lp_supply > thresholds.lp_burn_dust_threshold,
        GraveScannerError::PoolNotEligible
    );
    bitmap |= CRITERION_LP_NOT_BURNED;

    // Criterion 5 — no LP tokens locked.
    require!(
        inputs.lp_locked_amount == 0,
        GraveScannerError::PoolNotEligible
    );
    bitmap |= CRITERION_NO_LOCK;

    // Criterion 6 — multi-epoch confirmation.
    match phase {
        Phase::One => {
            // Phase 1 stamps `first_eligible_epoch = current_epoch`. The
            // confirmation requirement is structurally satisfied by the
            // epoch stamp itself; the gap is enforced at Phase 2.
            bitmap |= CRITERION_EPOCH_CONFIRMED;
        }
        Phase::Two => {
            let anchor_epoch = inputs
                .anchor_first_eligible_epoch
                .ok_or(GraveScannerError::AnchorNotFound)?;
            let elapsed_epochs = inputs.current_epoch.saturating_sub(anchor_epoch);
            require!(
                elapsed_epochs >= MIN_EPOCH_CONFIRMATION,
                GraveScannerError::EpochConfirmationPending
            );
            bitmap |= CRITERION_EPOCH_CONFIRMED;
        }
    }

    require!(
        bitmap == ALL_CRITERIA_MASK,
        GraveScannerError::PoolNotEligible
    );
    Ok(bitmap)
}

/// Compute price drop in basis points. Both inputs are Q64.64 fixed-point.
/// Returns 0 if the current price has risen above launch (pool re-floated),
/// capped at 10_000.
///
/// Formula: `floor((launch - current) * 10_000 / launch)`.
pub fn compute_drop_bps(launch_q64x64: u128, current_q64x64: u128) -> Result<u16> {
    if current_q64x64 >= launch_q64x64 {
        return Ok(0);
    }
    let delta = launch_q64x64
        .checked_sub(current_q64x64)
        .ok_or(GraveScannerError::MathOverflow)?;
    let scaled = delta
        .checked_mul(10_000u128)
        .ok_or(GraveScannerError::MathOverflow)?;
    let bps = scaled
        .checked_div(launch_q64x64)
        .ok_or(GraveScannerError::MathOverflow)?;
    if bps > 10_000 {
        return Ok(10_000);
    }
    u16::try_from(bps).map_err(|_| GraveScannerError::MathOverflow.into())
}

// =====================================================================
// Unit tests. These are pure-Rust and do not hit Anchor's account model,
// so they run on `cargo test` without `solana-test-validator`.
// =====================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn default_thresholds() -> CriteriaThresholds {
        CriteriaThresholds {
            inactivity_seconds: 90 * 24 * 60 * 60,
            price_collapse_bps: 9_900,
            min_tvl_lamports: 500_000_000,
            lp_burn_dust_threshold: 1_000,
        }
    }

    /// Inputs for a "perfect derelict pool": all six criteria comfortably pass.
    fn passing_inputs() -> CriteriaInputs {
        CriteriaInputs {
            last_swap_unix_ts: 0,
            current_unix_ts: 100 * 24 * 60 * 60, // 100 days idle
            launch_price_q64x64: 1u128 << 64,    // 1.0 in Q64.64
            current_price_q64x64: 1u128 << 56,   // ≈ 1/256 = 99.6% drop
            current_tvl_lamports: 1_000_000_000,
            lp_supply: 1_000_000,
            lp_locked_amount: 0,
            current_epoch: 1_000,
            anchor_first_eligible_epoch: Some(998),
        }
    }

    #[test]
    fn evaluate_phase_one_all_pass_returns_full_mask() {
        let inputs = passing_inputs();
        let bitmap = evaluate(&inputs, &default_thresholds(), Phase::One).unwrap();
        assert_eq!(bitmap, ALL_CRITERIA_MASK);
        assert_eq!(bitmap, 0x3F);
    }

    #[test]
    fn evaluate_phase_two_with_sufficient_epoch_gap_passes() {
        let inputs = passing_inputs();
        let bitmap = evaluate(&inputs, &default_thresholds(), Phase::Two).unwrap();
        assert_eq!(bitmap, ALL_CRITERIA_MASK);
    }

    /// Helper: assert that `err` is the expected `GraveScannerError`.
    /// Compares the on-chain error code number rather than the full debug
    /// string, since `error_origin` differs based on call site.
    fn assert_err(err: anchor_lang::error::Error, expected: GraveScannerError) {
        match err {
            anchor_lang::error::Error::AnchorError(e) => {
                let expected_code: u32 = expected.into();
                assert_eq!(
                    e.error_code_number, expected_code,
                    "got error {} ({}), expected {}",
                    e.error_code_number, e.error_name, expected_code
                );
            }
            other => panic!("expected AnchorError, got {other:?}"),
        }
    }

    #[test]
    fn criterion_one_rejects_recently_active_pool() {
        let mut inputs = passing_inputs();
        inputs.last_swap_unix_ts = inputs.current_unix_ts - (10 * 24 * 60 * 60); // 10 days
        let err = evaluate(&inputs, &default_thresholds(), Phase::One).unwrap_err();
        assert_err(err, GraveScannerError::PoolNotEligible);
    }

    #[test]
    fn criterion_two_rejects_pool_below_collapse_threshold() {
        let mut inputs = passing_inputs();
        // current price = launch / 2 → 50% drop, well below 99% threshold.
        inputs.current_price_q64x64 = inputs.launch_price_q64x64 / 2;
        assert!(evaluate(&inputs, &default_thresholds(), Phase::One).is_err());
    }

    #[test]
    fn criterion_two_treats_floor_at_zero_as_full_drop() {
        let mut inputs = passing_inputs();
        inputs.current_price_q64x64 = 0;
        let bitmap = evaluate(&inputs, &default_thresholds(), Phase::One).unwrap();
        assert_eq!(bitmap, ALL_CRITERIA_MASK);
    }

    #[test]
    fn criterion_two_rejects_pool_that_re_floated() {
        let mut inputs = passing_inputs();
        // Current price > launch — Criterion 2 returns 0 bps drop.
        inputs.current_price_q64x64 = inputs.launch_price_q64x64 * 2;
        assert!(evaluate(&inputs, &default_thresholds(), Phase::One).is_err());
    }

    /// Roadmap 1.3 "zero/near-zero values": a zero launch price can never
    /// define a collapse baseline. The Phase 1.3 attestation path rejects
    /// zero at record time (`InvalidLaunchPrice`, 6032); this evaluator
    /// check is the second, independent layer.
    #[test]
    fn criterion_two_rejects_zero_launch_price() {
        let mut inputs = passing_inputs();
        inputs.launch_price_q64x64 = 0;
        let err = evaluate(&inputs, &default_thresholds(), Phase::One).unwrap_err();
        assert_err(err, GraveScannerError::LaunchPriceNotFound);
    }

    /// Roadmap 1.3 "extreme price cases": the minimum representable
    /// non-zero Q64.64 price (1) is handled exactly — total collapse to
    /// zero passes at the clamp ceiling, any current ≥ launch fails.
    #[test]
    fn compute_drop_bps_handles_minimum_representable_price() {
        assert_eq!(compute_drop_bps(1, 0).unwrap(), 10_000);
        assert_eq!(compute_drop_bps(1, 1).unwrap(), 0);
        assert_eq!(compute_drop_bps(1, 2).unwrap(), 0);
    }

    /// Roadmap 1.3 "extreme price cases": a large-but-representable price
    /// (2^100 Q64.64 — far beyond any real reserve ratio) still computes
    /// an exact 10_000 bps drop with no overflow.
    #[test]
    fn compute_drop_bps_handles_large_representable_price() {
        let launch = 1u128 << 100;
        assert_eq!(compute_drop_bps(launch, 0).unwrap(), 10_000);
        assert_eq!(compute_drop_bps(launch, launch / 4).unwrap(), 7_500);
    }

    /// Roadmap 1.3 "extreme price cases": the absolute maximum price
    /// representable by real u64 vault reserves (`u64::MAX << 64`) makes
    /// the `delta × 10_000` intermediate overflow u128. The failure is
    /// FAIL-CLOSED (`MathOverflow` revert — never a false pass). This is
    /// a documented v1.0 boundary (spec §6.4): pools launched above a
    /// ~2^114.6 Q64.64 quote-per-base ratio cannot complete C2 evaluation
    /// and are uncertifiable, not mis-certifiable.
    #[test]
    fn compute_drop_bps_beyond_real_reserve_scale_fails_closed() {
        let launch = (u64::MAX as u128) << 64;
        assert_eq!(
            compute_drop_bps(launch, 0).unwrap_err(),
            GraveScannerError::MathOverflow.into()
        );
        // Just below the overflow boundary the math stays exact: the
        // largest safe launch price is one where delta × 10_000 fits
        // u128, i.e. launch ≤ u128::MAX / 10_000.
        let max_safe = u128::MAX / 10_000;
        assert_eq!(compute_drop_bps(max_safe, 0).unwrap(), 10_000);
        // One unit above the safe boundary overflows again.
        assert_eq!(
            compute_drop_bps(max_safe + 1, 0).unwrap_err(),
            GraveScannerError::MathOverflow.into()
        );
    }

    #[test]
    fn criterion_three_rejects_pool_below_min_tvl() {
        let mut inputs = passing_inputs();
        inputs.current_tvl_lamports = 100_000_000; // 0.1 SOL — below 0.5 SOL threshold
        assert!(evaluate(&inputs, &default_thresholds(), Phase::One).is_err());
    }

    #[test]
    fn criterion_four_rejects_pool_with_burned_lp() {
        let mut inputs = passing_inputs();
        inputs.lp_supply = 0;
        assert!(evaluate(&inputs, &default_thresholds(), Phase::One).is_err());
    }

    #[test]
    fn criterion_five_rejects_pool_with_locked_lp() {
        let mut inputs = passing_inputs();
        inputs.lp_locked_amount = 1;
        assert!(evaluate(&inputs, &default_thresholds(), Phase::One).is_err());
    }

    #[test]
    fn criterion_six_rejects_phase_two_inside_confirmation_gap() {
        let mut inputs = passing_inputs();
        inputs.current_epoch = 999; // anchor at 998 → only 1 epoch elapsed
        let err = evaluate(&inputs, &default_thresholds(), Phase::Two).unwrap_err();
        assert_err(err, GraveScannerError::EpochConfirmationPending);
    }

    #[test]
    fn criterion_six_rejects_phase_two_without_anchor_epoch() {
        let mut inputs = passing_inputs();
        inputs.anchor_first_eligible_epoch = None;
        let err = evaluate(&inputs, &default_thresholds(), Phase::Two).unwrap_err();
        assert_err(err, GraveScannerError::AnchorNotFound);
    }

    #[test]
    fn compute_drop_bps_at_99_percent() {
        let launch = 1u128 << 64;
        let current = launch / 100;
        let bps = compute_drop_bps(launch, current).unwrap();
        // 99% drop = 9_900 bps, allowing for floor rounding.
        assert!((9_899..=9_900).contains(&bps), "got {bps} bps");
    }

    #[test]
    fn compute_drop_bps_at_zero_current() {
        let bps = compute_drop_bps(1u128 << 64, 0).unwrap();
        assert_eq!(bps, 10_000);
    }

    #[test]
    fn compute_drop_bps_returns_zero_when_current_above_launch() {
        let bps = compute_drop_bps(1u128 << 64, 2u128 << 64).unwrap();
        assert_eq!(bps, 0);
    }
}

// =====================================================================
// Phase 12 adversary tests (host-only) — the deliberate-attack battery.
// Roadmap Phase 12: "prove that GraveYield refuses to act when its
// assumptions aren't satisfied." Each test names the attack class it
// pins (ADV-* ids, catalogued in docs/ADVERSARY.md) and asserts the
// exact on-chain error code the attack reverts with.
// =====================================================================
#[cfg(test)]
mod adversary_tests {
    use super::*;

    fn assert_code(err: anchor_lang::error::Error, expected: GraveScannerError) {
        match err {
            anchor_lang::error::Error::AnchorError(e) => {
                let expected_code: u32 = expected.into();
                assert_eq!(
                    e.error_code_number, expected_code,
                    "attack must revert {} ({})",
                    expected_code, e.error_name
                );
            }
            other => panic!("expected AnchorError, got {other:?}"),
        }
    }

    fn thresholds() -> CriteriaThresholds {
        CriteriaThresholds {
            inactivity_seconds: 90 * 24 * 60 * 60,
            price_collapse_bps: 9_900,
            min_tvl_lamports: 500_000_000,
            lp_burn_dust_threshold: 1_000,
        }
    }

    /// A "perfect derelict pool" — local copy of the base suite's helper
    /// (the sibling `mod tests` is a separate scope).
    fn passing_inputs() -> CriteriaInputs {
        CriteriaInputs {
            last_swap_unix_ts: 0,
            current_unix_ts: 100 * 24 * 60 * 60,
            launch_price_q64x64: 1u128 << 64,
            current_price_q64x64: 1u128 << 56,
            current_tvl_lamports: 1_000_000_000,
            lp_supply: 1_000_000,
            lp_locked_amount: 0,
            current_epoch: 1_000,
            anchor_first_eligible_epoch: Some(998),
        }
    }

    /// ADV-TS-01 (fake timestamps): a clock regression — "current" time
    /// BEFORE the attested last swap — is refused before any criterion
    /// runs. An attacker cannot backdate a pool into eligibility by
    /// submitting a last_swap_ts from the future.
    #[test]
    fn adv_ts01_clock_regression_refused_invalid_clock() {
        let mut inputs = passing_inputs();
        inputs.last_swap_unix_ts = inputs.current_unix_ts + 60;
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::InvalidClock);
    }

    /// ADV-AP-02 (active pools): the inactivity window boundary is
    /// exact — one second short of the window is still an active pool
    /// and is refused; exactly at the window is the first eligible
    /// instant.
    #[test]
    fn adv_ap02_active_pool_boundary_is_exact() {
        let mut inputs = passing_inputs();
        let win = thresholds().inactivity_seconds as i64;
        inputs.last_swap_unix_ts = inputs.current_unix_ts - (win - 1);
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);

        inputs.last_swap_unix_ts = inputs.current_unix_ts - win;
        assert_eq!(evaluate(&inputs, &thresholds(), Phase::One).unwrap(), 0x3F);
    }

    /// ADV-FD-03 (fake-derelict pools): a pool with no price history can
    /// never be certified, even when every other criterion looks
    /// satisfied — the zero launch price (6002) is an independent
    /// refusal layer, and criterion ordering puts inactivity first so a
    /// fake-derelict pool that is ALSO still active reads as not-eligible
    /// (6001) rather than leaking the deeper signal.
    #[test]
    fn adv_fd03_zero_launch_price_refused_and_ordering_pinned() {
        // Dead-shaped but unpriceable → 6002 LaunchPriceNotFound.
        let mut inputs = passing_inputs();
        inputs.launch_price_q64x64 = 0;
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::LaunchPriceNotFound);

        // Fake-dead AND still-active → 6001 (C1 short-circuits first).
        let mut active = inputs;
        active.last_swap_unix_ts = active.current_unix_ts - 60;
        let err = evaluate(&active, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);
    }

    /// ADV-DS-04 (dust): the C4 boundary is strict — an LP supply
    /// exactly at the dust threshold is burned-to-dust and refused;
    /// one unit above is the first salvageable supply. A zero
    /// threshold still refuses a fully incinerated (zero-supply) pool.
    #[test]
    fn adv_ds04_dust_boundary_is_strict() {
        let mut inputs = passing_inputs();
        inputs.lp_supply = thresholds().lp_burn_dust_threshold;
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);

        inputs.lp_supply = thresholds().lp_burn_dust_threshold + 1;
        assert_eq!(evaluate(&inputs, &thresholds(), Phase::One).unwrap(), 0x3F);

        let mut zero_threshold = thresholds();
        zero_threshold.lp_burn_dust_threshold = 0;
        inputs.lp_supply = 0;
        let err = evaluate(&inputs, &zero_threshold, Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);
    }

    /// ADV-EC-05 (extremely low liquidity): the C3 TVL floor is
    /// inclusive at the bottom — exactly the minimum TVL is the first
    /// salvageable pool, one lamport below is refused.
    #[test]
    fn adv_ec05_min_tvl_boundary_is_inclusive() {
        let mut inputs = passing_inputs();
        inputs.current_tvl_lamports = thresholds().min_tvl_lamports - 1;
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);

        inputs.current_tvl_lamports = thresholds().min_tvl_lamports;
        assert_eq!(evaluate(&inputs, &thresholds(), Phase::One).unwrap(), 0x3F);
    }

    /// ADV-EL-06 (extreme liquidity): there is deliberately NO upper TVL
    /// bound — a whale-sized pool satisfies C3. This test PINS that
    /// behavior: the economic rails for large pools are the slippage
    /// floor and the share split, not an eligibility cap. Flagged as
    /// FINDING F2 in docs/ADVERSARY.md for the audit to weigh.
    #[test]
    fn adv_el06_no_upper_tvl_bound_pinned() {
        let mut inputs = passing_inputs();
        inputs.current_tvl_lamports = u64::MAX;
        assert_eq!(evaluate(&inputs, &thresholds(), Phase::One).unwrap(), 0x3F);
    }

    /// ADV-MP-07 (manipulated prices): the collapse threshold is exact —
    /// a 99% drop computes exactly 9_900 bps and passes; one basis
    /// point less is refused. A re-floated pool (current == launch)
    /// reads zero drop and is refused.
    #[test]
    fn adv_mp07_collapse_boundary_is_exact() {
        let launch = 10_000u128 * (1u128 << 32);
        let mut inputs = passing_inputs();
        inputs.launch_price_q64x64 = launch;
        inputs.current_price_q64x64 = launch / 100; // 99% drop = 9_900 bps
        assert_eq!(evaluate(&inputs, &thresholds(), Phase::One).unwrap(), 0x3F);

        inputs.current_price_q64x64 = launch / 100 + 1; // 1 bp short
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);

        inputs.current_price_q64x64 = launch; // re-floated
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);
    }

    /// ADV-DC-08 (token decimals edge cases): Q64.64 math is
    /// decimals-agnostic and exact at friendly ratios — a price that
    /// halved reads exactly 5_000 bps regardless of the underlying
    /// token decimals. At the top of the representable range the math
    /// FAILS CLOSED (6004) rather than wrapping — the largest ratio a
    /// real u64-reserve pool can express is handled, and one unit more
    /// is refused, never mis-measured.
    #[test]
    fn adv_dc08_price_math_decimals_agnostic() {
        let launch = 1u128 << 64;
        assert_eq!(compute_drop_bps(launch, launch / 2).unwrap(), 5_000);
        // The largest launch price whose delta × 10_000 still fits u128.
        let max_safe = u128::MAX / 10_000;
        assert_eq!(compute_drop_bps(max_safe, max_safe / 4).unwrap(), 7_500);
        // One unit beyond: fail-closed 6004 — a fake-derelict pool cannot be
        // manufactured out of an arithmetic wrap.
        assert_eq!(
            compute_drop_bps(max_safe + 1, 0).unwrap_err(),
            GraveScannerError::MathOverflow.into()
        );
    }

    /// ADV-LK-09 (malicious LP locking): a single lamport of locked LP
    /// is enough to refuse certification — criterion 5 is a hard zero
    /// gate, not a ratio.
    #[test]
    fn adv_lk09_single_locked_lamport_refuses() {
        let mut inputs = passing_inputs();
        inputs.lp_locked_amount = 1;
        let err = evaluate(&inputs, &thresholds(), Phase::One).unwrap_err();
        assert_code(err, GraveScannerError::PoolNotEligible);
    }

    /// ADV-EP-10 (epoch manipulation): Phase 2 inside the confirmation
    /// gap is refused with the dedicated code, and the gap boundary is
    /// exact (MIN_EPOCH_CONFIRMATION epochs is the first certifiable
    /// instant).
    #[test]
    fn adv_ep10_epoch_gap_boundary_is_exact() {
        let mut inputs = passing_inputs();
        let anchor = inputs.anchor_first_eligible_epoch.unwrap();
        inputs.current_epoch = anchor + MIN_EPOCH_CONFIRMATION - 1;
        let err = evaluate(&inputs, &thresholds(), Phase::Two).unwrap_err();
        assert_code(err, GraveScannerError::EpochConfirmationPending);

        inputs.current_epoch = anchor + MIN_EPOCH_CONFIRMATION;
        assert_eq!(evaluate(&inputs, &thresholds(), Phase::Two).unwrap(), 0x3F);
    }
}

// =====================================================================
// Phase 7 property tests (proptest, host-only): the price-collapse
// arithmetic's boundary behavior — total inputs must produce a clamped
// bps value or a clean MathOverflow, never a panic, and the criterion's
// monotonicity must hold so a re-float can never masquerade as a
// collapse (and vice versa).
// =====================================================================
#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        // ------------------------------------------------------------
        // Totality: for ANY (launch, current) u128 pair the function
        // either returns a value in [0, 10_000] or fails with
        // MathOverflow (delta × 10⁴ overflowing u128 at the very top
        // of the range) — never panics, never returns out-of-range bps.
        // ------------------------------------------------------------
        #[test]
        fn drop_bps_total_and_clamped(launch in prop::num::u128::ANY, current in prop::num::u128::ANY) {
            match compute_drop_bps(launch, current) {
                Ok(bps) => prop_assert!(bps <= 10_000),
                Err(e) => prop_assert_eq!(e, GraveScannerError::MathOverflow.into()),
            }
        }

        // ------------------------------------------------------------
        // Re-float guard: current ≥ launch ⇒ drop = 0 (a pool that
        // recovered above its launch price is NOT derelict by C3), and
        // for current < launch the drop is monotone non-increasing as
        // current rises — no local dips can fake a fresher price.
        // Inputs are generated as price fractions of launch, so the
        // deeper-price relation holds structurally (the prop_assume
        // only filters floor-quantization collisions).
        // ------------------------------------------------------------
        #[test]
        fn drop_bps_monotone_and_refloat_guard(
            launch in 10_000u128..=u128::MAX / 10_000,
            frac_a in 0u128..10_000,
            frac_step in 1u128..=10_000,
        ) {
            // current_a = launch·frac_a/10⁴ is strictly deeper below
            // launch than current_b = launch·(frac_a+step)/10⁴.
            let frac_b = (frac_a + frac_step).min(10_000);
            let current_a = launch * frac_a / 10_000;
            let current_b = launch * frac_b / 10_000;
            prop_assume!(current_a < current_b && current_b <= launch);
            let bps_a = compute_drop_bps(launch, current_a).unwrap();
            let bps_b = compute_drop_bps(launch, current_b).unwrap();
            prop_assert!(bps_a >= bps_b, "deeper price must not report a smaller drop");
            prop_assert!(compute_drop_bps(launch, launch).unwrap() == 0);
            prop_assert!(compute_drop_bps(launch, launch + 1).unwrap() == 0);
        }

        // ------------------------------------------------------------
        // Exact boundaries: a 99% collapse reads exactly 9_900 bps (the
        // default C3 threshold, on launch values where the fraction is
        // exact), a 100% collapse reads 10_000, the smallest
        // representable drop rounds to 1 bps, and the zero launch price
        // short-circuits to 0.
        // ------------------------------------------------------------
        #[test]
        fn drop_bps_exact_boundaries(q in 1u128..=u128::MAX / 10_000 / 100) {
            let launch = 100 * q;
            prop_assert_eq!(compute_drop_bps(launch, launch / 100).unwrap(), 9_900);
            prop_assert_eq!(compute_drop_bps(launch, 0).unwrap(), 10_000);
            prop_assert_eq!(compute_drop_bps(10_000, 9_999).unwrap(), 1);
            prop_assert_eq!(compute_drop_bps(0, 0).unwrap(), 0);
        }
    }
}
