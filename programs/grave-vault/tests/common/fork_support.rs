// SPDX-License-Identifier: Apache-2.0
//
// fork_support — shared fixture-loading + skip-integrity plumbing for the
// seven fork-integration suites under programs/grave-vault/tests/.
//
// WHY THIS MODULE EXISTS (test-infrastructure audit, 2026-11): every suite
// carried its own copy of `add_elf()` / `load_manifest()`, and the copies
// had drifted into a verification-integrity bug: a missing REQUIRED fixture
// printed "SKIP" and then returned `required` — i.e. reported success — so
// the suite booted a genesis with programs silently absent and failed later
// with misleading errors (e.g. `vault initialize failed:
// TransactionError(ProgramAccountNotFound)`), or worse, green-lit a suite
// that never executed its assertions.
//
// THE TWO WORKFLOWS this module keeps apart:
//
//   Workflow A — ordinary workspace testing (`cargo test --workspace`):
//     No fork fixtures are required, no network is touched. A suite whose
//     fork fixtures are genuinely absent SKIPS with a loud `SKIP:` banner
//     and a normal return (documented fixture-less behavior). A CORRUPT
//     manifest (present but unparseable) and a present-but-UNREADABLE
//     manifest (any filesystem error other than NotFound) are broken local
//     fixture states, not absence — both fail loudly in both workflows.
//     The same classification applies to program ELFs in `add_elf_from`:
//     only NotFound means absence there too — an existing-but-unreadable
//     ELF (EISDIR, EACCES, EIO, ...) is a broken fixture state and fails
//     loudly for required AND optional registrations alike.
//
//   Workflow B — explicit fork-harness testing (`scripts/build_fork_harness.sh`):
//     The script exports GRAVEYIELD_FORK_HARNESS=1 and verifies every
//     prerequisite before running the suites. Under that flag a missing
//     required fixture FAILS the suite (`harness_skip` panics) instead of
//     skipping, so the harness can never report success while a suite
//     silently skipped its actual assertions.
//
// Optional fixture configurations (e.g. the manifest's `orientation_pool`
// section, which the fetcher writes only when an inverted-orientation pool
// could be loaded from mainnet) stay skippable in BOTH workflows, but the
// skip prints a banner so the harness log always shows what did NOT run.
#![allow(deprecated)]
// bpf_loader facade re-export
// Each of the eight consuming targets (seven suites + the regression target)
// uses a different subset of this plumbing, so some items are always
// unused per target. The allow is scoped to this module only.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use serde_json::Value;
use solana_program_test::ProgramTest;
use solana_sdk::{account::Account, bpf_loader, pubkey::Pubkey};

/// Set to exactly "1" by `scripts/build_fork_harness.sh` for the explicit
/// fork-harness run (Workflow B). Any other value — including absent —
/// means ordinary workspace mode (Workflow A).
pub const HARNESS_ENV: &str = "GRAVEYIELD_FORK_HARNESS";

/// True when the suite runs under the explicit fork harness.
pub fn harness_mode() -> bool {
    matches!(std::env::var(HARNESS_ENV).as_deref(), Ok("1"))
}

/// The failure side of `skip_or_fail!`: under the explicit harness a
/// required-fixture skip is a test FAILURE with an actionable message;
/// this is what makes silent skips impossible in Workflow B.
pub fn harness_skip(reason: &str) -> ! {
    panic!(
        "FORK-HARNESS FAILURE: {reason}. scripts/build_fork_harness.sh must not report success \
         while required fork tests skip — build/fetch the fixtures or fix the harness first."
    )
}

/// Skip-integrity gate for test bodies (Workflow A vs B). Expands to a
/// loud `SKIP:` + `return` in ordinary workspace mode, and to a test
/// FAILURE under the explicit fork harness. Only for fns returning `()`;
/// helpers that must propagate absence use `Option` + `?` instead.
macro_rules! skip_or_fail {
    ($($arg:tt)*) => {
        if crate::fork_support::harness_mode() {
            crate::fork_support::harness_skip(&format!($($arg)*));
        } else {
            eprintln!("SKIP: {}", format!($($arg)*));
            return;
        }
    };
}

/// The suite fixture directory (gitignored; populated by
/// `scripts/build_fork_harness.sh` = build + fetch).
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// The fork fixture manifest, or None when it is genuinely ABSENT
/// (fixture-less workspace run — the caller decides skip vs fail).
///
/// A present-but-unparseable manifest is NEVER mapped to None: a truncated
/// or hand-edited manifest.json must fail loudly in both workflows instead
/// of masquerading as "fixtures absent" and silently skipping the suite.
/// The same holds for a present-but-unreadable manifest: `ErrorKind::
/// NotFound` alone means absence; any other filesystem error (EISDIR,
/// EACCES, EIO, ...) is a broken fixture state and panics with the path
/// and the underlying error.
pub fn load_manifest() -> Option<Value> {
    load_manifest_from(&fixtures_dir())
}

/// `load_manifest` against an explicit directory (injection seam for the
/// regression tests).
///
/// Error classification (do not weaken — pinned by fork_support_regression):
///   - `ErrorKind::NotFound` only: None (genuinely absent fixtures);
///   - any other filesystem error: loud panic with path + underlying error;
///   - invalid JSON: loud "is corrupt" panic (never absence);
///   - valid JSON: Some(manifest).
pub fn load_manifest_from(dir: &Path) -> Option<Value> {
    let path = dir.join("manifest.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "SKIP: fork fixtures not found at {} — run scripts/build_fork_harness.sh (builds the program ELFs and fetches the mainnet fixtures)",
                path.display()
            );
            return None;
        }
        Err(e) => panic!(
            "FORK-FIXTURE BROKEN: {} cannot be read: {e} — a present-but-unreadable fixture state \
             must never masquerade as \"fixtures absent\"; fix the manifest (its mount, \
             permissions, or the file itself) before running the fork suites",
            path.display()
        ),
    };
    match serde_json::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => panic!(
            "fork fixture manifest at {} is corrupt: {e} — re-run scripts/fetch_v4_fork_fixtures.mjs",
            path.display()
        ),
    }
}

/// Register a fixture ELF as an executable program account under `id`.
///
/// Returns true IFF the ELF was read and registered. A genuinely ABSENT
/// file (NotFound) is never reported as success: it prints one explicit
/// line per registration (distinguishing required from optional) and
/// returns false. The CALLER decides between skip and failure via
/// `skip_or_fail!` — this function only refuses to fabricate a success.
/// A present-but-unreadable file is NOT absence: it fails loudly (see
/// `add_elf_from`).
pub fn add_elf(pt: &mut ProgramTest, file: &str, id: Pubkey, required: bool) -> bool {
    add_elf_from(&fixtures_dir(), pt, file, id, required)
}

/// `add_elf` against an explicit directory (injection seam for the
/// regression tests). Same registration shape the suites always used
/// (bpf_loader-owned executable account).
///
/// Error classification (do not weaken — pinned by fork_support_regression):
///   - `ErrorKind::NotFound` only: the file is genuinely absent — print the
///     required/optional line and return false (the caller decides skip vs
///     fail via `skip_or_fail!`);
///   - any other filesystem error (EISDIR, EACCES, EIO, ...): loud panic
///     with path + underlying error, for required AND optional fixtures —
///     a present-but-unreadable fixture must never masquerade as absent.
pub fn add_elf_from(
    dir: &Path,
    pt: &mut ProgramTest,
    file: &str,
    id: Pubkey,
    required: bool,
) -> bool {
    let path = dir.join(file);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if required {
                eprintln!("FORK-FIXTURE MISSING (required): {file} ({e})");
            } else {
                eprintln!("SKIP: optional fixture {file} absent ({e})");
            }
            return false;
        }
        Err(e) => panic!(
            "FORK-FIXTURE BROKEN: {} cannot be read: {e} — a present-but-unreadable fixture \
             must never masquerade as absent; only ErrorKind::NotFound means absence. Fix the \
             fixture (its mount, permissions, or the file itself) before running the fork suites",
            path.display()
        ),
    };
    pt.add_account(
        id,
        Account {
            lamports: 1,
            data: bytes,
            owner: bpf_loader::id(),
            executable: true,
            rent_epoch: u64::MAX,
        },
    );
    true
}

/// Registers EVERY required ELF and returns false if ANY of them is
/// missing, so a genesis is only ever built with the complete program set.
/// Every missing file is named explicitly. This replaces the pre-audit
/// pattern where only some registrations were checked and unchecked ones
/// silently produced an incomplete genesis.
pub fn required_elfs_registered(pt: &mut ProgramTest, reqs: &[(&str, Pubkey)]) -> bool {
    required_elfs_registered_from(&fixtures_dir(), pt, reqs)
}

/// `required_elfs_registered` against an explicit directory (injection
/// seam for the regression tests).
pub fn required_elfs_registered_from(
    dir: &Path,
    pt: &mut ProgramTest,
    reqs: &[(&str, Pubkey)],
) -> bool {
    let mut missing: Vec<&str> = Vec::new();
    for (file, id) in reqs {
        if !add_elf_from(dir, pt, file, *id, true) {
            missing.push(file);
        }
    }
    if !missing.is_empty() {
        eprintln!(
            "FORK-FIXTURE: required program ELF(s) missing: {} — an incomplete genesis would fail later with misleading errors; refusing to boot",
            missing.join(", ")
        );
        return false;
    }
    true
}

// =====================================================================
// Raydium AMM v4 "stale pnl mark" settlement (fork-test determinism)
// =====================================================================
//
// WHY: every suite that exercises a real V4 withdraw (salvage_pool's
// withdraw leg) boots genesis from the byte-for-byte mainnet pool /
// target_orders fixtures. V4's withdraw calls `calc_take_pnl`
// unconditionally (the ONLY status that skips it is exactly
// WithdrawOnly=3), and that function FAILS with CalcPnlError (custom
// error 37, "P&L calculation error.") whenever
//
//   (pc_vault - need_take_pnl_pc) * (coin_vault - need_take_pnl_coin)
//       < restore(calc_pnl_x) * restore(calc_pnl_y)          (raw amounts)
//
// i.e. whenever the pool's CURRENT vault product K has dropped below the
// K snapshot recorded in `target_orders.calc_pnl_x/y`. On mainnet this is
// a real, recurring transient: LP burns shrink the vault product while
// the calc_pnl mark only moves on the next swap / deposit / withdraw_pnl
// settlement. During such a window EVERY withdraw on the pool reverts,
// and because the fixtures are fetched live at the start of each CI run,
// the failure lands on a different run nondeterministically
// (fork-harness CI job 140886613649: raydium_v4_fork
// real_v4_withdraw_burns_lp_and_settles_40_40_20 failed with
// TransactionError Custom(37) for exactly this reason — while the same
// code, minutes earlier in job 46113461505, passed against a healthy
// snapshot).
//
// WHAT: this helper replicates the V4 condition exactly (the offsets
// below were verified against the live pool 58oQChx… and its
// CZza3Ej4… target orders on 2026-11-28) and, when the captured fixture
// exhibits the stale mark, settles it in memory the way a mainnet
// settlement would have: calc_pnl_x/y are rewritten to the current
// ex-need_take vault amounts in V4's normalized-decimal space. With the
// last mark equal to the current values, V4's pnl math takes the
// `diff == 0` branch: nothing is taken, the withdraw totals are
// untouched, and the withdraw proceeds with the full pro-rata payout —
// economics identical to the healthy-path run.
//
// The fixture FILES stay byte-for-byte mainnet; the settlement happens in
// test memory before genesis, and it prints a loud banner so the harness
// log always shows when a stale mark was settled. Healthy snapshots are
// passed through completely untouched.
//
// RESIDUAL RISK (documented, not fixed here): a real salvor hitting this
// window on mainnet gets CalcPnlError 37 as well; the production
// mitigation is to retry after a mainnet settlement has updated the
// pool's mark. That is salvage-protocol behavior, deliberately outside
// this test-infrastructure fix.

// Offsets are pub: the dedicated stale-PNL fidelity tests assert against
// the exact settlement-affected byte ranges (P125-02).
pub const V4_AMM_STATUS_OFF: usize = 0;
pub const V4_AMM_COIN_DECIMALS_OFF: usize = 32;
pub const V4_AMM_PC_DECIMALS_OFF: usize = 40;
pub const V4_AMM_SYS_DECIMAL_VALUE_OFF: usize = 120;
pub const V4_AMM_NEED_TAKE_PNL_COIN_OFF: usize = 192;
pub const V4_AMM_NEED_TAKE_PNL_PC_OFF: usize = 200;
pub const V4_TARGET_CALC_PNL_X_OFF: usize = 1024;
pub const V4_TARGET_CALC_PNL_Y_OFF: usize = 1040;
/// SPL token account layout: the `amount` field.
const V4_TOKEN_ACCOUNT_AMOUNT_OFF: usize = 64;
/// `AmmStatus::WithdrawOnly` — the ONLY status for which V4's withdraw
/// skips the `calc_take_pnl` check entirely.
const V4_STATUS_WITHDRAW_ONLY: u64 = 3;

fn v4_read_u64(data: &[u8], off: usize, what: &str, acct: &str) -> u64 {
    let end = off + 8;
    assert!(
        data.len() >= end,
        "FORK-FIXTURE: {acct} data is {} bytes, too short to read {what} at offset {off} — broken fixture state, refusing to guess",
        data.len()
    );
    u64::from_le_bytes(data[off..end].try_into().unwrap())
}

fn v4_read_u128(data: &[u8], off: usize, what: &str, acct: &str) -> u128 {
    let end = off + 16;
    assert!(
        data.len() >= end,
        "FORK-FIXTURE: {acct} data is {} bytes, too short to read {what} at offset {off} — broken fixture state, refusing to guess",
        data.len()
    );
    u128::from_le_bytes(data[off..end].try_into().unwrap())
}

/// Replicates V4's `restore_decimal`: normalized-space value → raw token
/// amount (floored).
fn v4_restore_decimal(val: u128, native_decimals: u32, sys_decimal_value: u128) -> u128 {
    val.checked_mul(10u128.checked_pow(native_decimals).unwrap_or_else(|| {
        panic!("FORK-FIXTURE: 10^{native_decimals} overflows u128 — corrupt amm decimals field")
    }))
    .expect("FORK-FIXTURE: restore_decimal overflow — corrupt amm fixture")
        / sys_decimal_value
}

/// Replicates V4's `normalize_decimal_v2`: raw token amount →
/// normalized-space value (floored).
fn v4_normalize_decimal(val: u128, native_decimals: u32, sys_decimal_value: u128) -> u128 {
    val.checked_mul(sys_decimal_value)
        .expect("FORK-FIXTURE: normalize_decimal overflow — corrupt amm fixture")
        / 10u128.checked_pow(native_decimals).unwrap_or_else(|| {
            panic!("FORK-FIXTURE: 10^{native_decimals} overflows u128 — corrupt amm decimals field")
        })
}

/// The stale-PNL condition of a captured V4 snapshot (PURE diagnostic —
/// never mutates anything). P125-02: shared fork-test setup uses this to
/// DECIDE and REPORT; it never rewrites captured state as a side effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V4StalePnlStatus {
    /// AmmStatus == WithdrawOnly(3): V4's withdraw skips calc_take_pnl
    /// entirely, so a stale mark cannot fail the withdraw.
    WithdrawOnly,
    /// current vault K >= recorded calc_pnl K: a real withdraw proceeds.
    Healthy,
    /// current vault K < recorded calc_pnl K: EVERY real V4 withdraw on
    /// this snapshot reverts with CalcPnlError 37 — a real,
    /// production-relevant failure condition of the captured state.
    Stale { current_k: u128, recorded_k: u128 },
}

/// Pure, non-mutating evaluation of the V4 CalcPnlError-37 condition on a
/// captured snapshot (pool + target_orders + both vaults). Panics loudly
/// on fixture states that could never have come from the fetcher
/// (truncated accounts, need_take above the vault balance, zero system
/// decimal value): those are broken fixture states, and guessing would
/// only move the failure somewhere less diagnosable.
pub fn stale_v4_pnl_mark_status(
    pool: &Account,
    target_orders: &Account,
    coin_vault: &Account,
    pc_vault: &Account,
) -> V4StalePnlStatus {
    let status = v4_read_u64(&pool.data, V4_AMM_STATUS_OFF, "status", "pool.bin");
    if status == V4_STATUS_WITHDRAW_ONLY {
        return V4StalePnlStatus::WithdrawOnly;
    }

    let coin_decimals = v4_read_u64(
        &pool.data,
        V4_AMM_COIN_DECIMALS_OFF,
        "coin_decimals",
        "pool.bin",
    );
    let pc_decimals = v4_read_u64(
        &pool.data,
        V4_AMM_PC_DECIMALS_OFF,
        "pc_decimals",
        "pool.bin",
    );
    let sys_decimal_value = v4_read_u64(
        &pool.data,
        V4_AMM_SYS_DECIMAL_VALUE_OFF,
        "sys_decimal_value",
        "pool.bin",
    );
    assert!(
        sys_decimal_value > 0,
        "FORK-FIXTURE: pool.bin sys_decimal_value is zero — not a valid Raydium v4 amm account"
    );

    let need_take_coin = v4_read_u64(
        &pool.data,
        V4_AMM_NEED_TAKE_PNL_COIN_OFF,
        "need_take_pnl_coin",
        "pool.bin",
    );
    let need_take_pc = v4_read_u64(
        &pool.data,
        V4_AMM_NEED_TAKE_PNL_PC_OFF,
        "need_take_pnl_pc",
        "pool.bin",
    );

    let coin_vault_amount = v4_read_u64(
        &coin_vault.data,
        V4_TOKEN_ACCOUNT_AMOUNT_OFF,
        "amount",
        "coin_vault.bin",
    );
    let pc_vault_amount = v4_read_u64(
        &pc_vault.data,
        V4_TOKEN_ACCOUNT_AMOUNT_OFF,
        "amount",
        "pc_vault.bin",
    );
    assert!(
        coin_vault_amount >= need_take_coin && pc_vault_amount >= need_take_pc,
        "FORK-FIXTURE: need_take_pnl (coin={need_take_coin}, pc={need_take_pc}) exceeds the vault balances (coin={coin_vault_amount}, pc={pc_vault_amount}) — broken fixture state; V4's own checked_sub would reject this withdraw too"
    );
    let total_coin_without_take_pnl = coin_vault_amount - need_take_coin;
    let total_pc_without_take_pnl = pc_vault_amount - need_take_pc;

    let calc_pnl_x = v4_read_u128(
        &target_orders.data,
        V4_TARGET_CALC_PNL_X_OFF,
        "calc_pnl_x",
        "target_orders.bin",
    );
    let calc_pnl_y = v4_read_u128(
        &target_orders.data,
        V4_TARGET_CALC_PNL_Y_OFF,
        "calc_pnl_y",
        "target_orders.bin",
    );

    // V4's exact CalcPnlError condition, in raw token amounts:
    //   pool_pc * pool_coin >= restore(calc_pnl_x) * restore(calc_pnl_y)
    let current_k = (total_pc_without_take_pnl as u128)
        .checked_mul(total_coin_without_take_pnl as u128)
        .expect("FORK-FIXTURE: vault product overflows u128 — corrupt fixture");
    let recorded_k = v4_restore_decimal(calc_pnl_x, pc_decimals as u32, sys_decimal_value as u128)
        .checked_mul(v4_restore_decimal(
            calc_pnl_y,
            coin_decimals as u32,
            sys_decimal_value as u128,
        ))
        .expect("FORK-FIXTURE: recorded pnl product overflows u128 — corrupt fixture");

    if current_k >= recorded_k {
        V4StalePnlStatus::Healthy
    } else {
        V4StalePnlStatus::Stale {
            current_k,
            recorded_k,
        }
    }
}

/// Settles a stale Raydium v4 pnl mark in the in-memory `target_orders`
/// fixture copy when the captured mainnet snapshot exhibits the
/// CalcPnlError-37 transient described above. Returns true when the mark
/// was rewritten (stale snapshot), false when the snapshot is healthy (or
/// the pool is in WithdrawOnly status, where V4 skips the check anyway).
///
/// P125-02 NOTE: this primitive is NOT part of fixture loading and is
/// never invoked by shared setup on untouched state. Shared suites that
/// need a settled pool use the EXPLICIT, NAMED
/// `post_settlement_v4_pool_fixture` builder below (which records and
/// reports exactly what it rewrote); the captured state's UNTOUCHED
/// behavior is covered by the dedicated stale-PNL tests in
/// `raydium_v4_fork.rs`.
pub fn settle_stale_v4_pnl_mark(
    pool: &Account,
    target_orders: &mut Account,
    coin_vault: &Account,
    pc_vault: &Account,
) -> bool {
    let (coin_decimals, pc_decimals, sys_decimal_value) =
        match stale_v4_pnl_mark_status(pool, target_orders, coin_vault, pc_vault) {
            V4StalePnlStatus::WithdrawOnly | V4StalePnlStatus::Healthy => return false,
            V4StalePnlStatus::Stale { .. } => (
                v4_read_u64(
                    &pool.data,
                    V4_AMM_COIN_DECIMALS_OFF,
                    "coin_decimals",
                    "pool.bin",
                ),
                v4_read_u64(
                    &pool.data,
                    V4_AMM_PC_DECIMALS_OFF,
                    "pc_decimals",
                    "pool.bin",
                ),
                v4_read_u64(
                    &pool.data,
                    V4_AMM_SYS_DECIMAL_VALUE_OFF,
                    "sys_decimal_value",
                    "pool.bin",
                ),
            ),
        };

    let need_take_coin = v4_read_u64(
        &pool.data,
        V4_AMM_NEED_TAKE_PNL_COIN_OFF,
        "need_take_pnl_coin",
        "pool.bin",
    );
    let need_take_pc = v4_read_u64(
        &pool.data,
        V4_AMM_NEED_TAKE_PNL_PC_OFF,
        "need_take_pnl_pc",
        "pool.bin",
    );
    let coin_vault_amount = v4_read_u64(
        &coin_vault.data,
        V4_TOKEN_ACCOUNT_AMOUNT_OFF,
        "amount",
        "coin_vault.bin",
    );
    let pc_vault_amount = v4_read_u64(
        &pc_vault.data,
        V4_TOKEN_ACCOUNT_AMOUNT_OFF,
        "amount",
        "pc_vault.bin",
    );
    let total_coin_without_take_pnl = coin_vault_amount - need_take_coin;
    let total_pc_without_take_pnl = pc_vault_amount - need_take_pc;

    // Stale mark. Settle it the way a mainnet swap / withdraw_pnl
    // settlement would have: mark := current ex-need_take vault amounts,
    // in V4's normalized-decimal space. With last == current, V4's pnl
    // branch computes a zero diff, takes nothing, and leaves the withdraw
    // totals exactly as they were.
    let settled_x = v4_normalize_decimal(
        total_pc_without_take_pnl as u128,
        pc_decimals as u32,
        sys_decimal_value as u128,
    );
    let settled_y = v4_normalize_decimal(
        total_coin_without_take_pnl as u128,
        coin_decimals as u32,
        sys_decimal_value as u128,
    );
    let x_end = V4_TARGET_CALC_PNL_X_OFF + 16;
    let y_end = V4_TARGET_CALC_PNL_Y_OFF + 16;
    assert!(
        target_orders.data.len() >= y_end,
        "FORK-FIXTURE: target_orders data is {} bytes, too short for the calc_pnl fields — broken fixture state",
        target_orders.data.len()
    );
    target_orders.data[V4_TARGET_CALC_PNL_X_OFF..x_end].copy_from_slice(&settled_x.to_le_bytes());
    target_orders.data[V4_TARGET_CALC_PNL_Y_OFF..y_end].copy_from_slice(&settled_y.to_le_bytes());
    true
}

/// What `post_settlement_v4_pool_fixture` changed in the target-orders
/// account (empty when the snapshot needed no settlement).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostSettlementDelta {
    /// true when the captured snapshot exhibited the stale mark and the
    /// calc_pnl fields were rewritten; false when the snapshot was
    /// healthy/withdraw-only and NOTHING was rewritten.
    pub settled: bool,
    /// The exact byte ranges rewritten (empty when not settled): the two
    /// u128 calc_pnl fields ([1024..1040) and [1040..1056)). Pinned by
    /// fork_support_regression; the builder itself asserts no byte outside
    /// these ranges changed.
    pub changed_ranges: Vec<(usize, usize)>,
}

/// P125-02: the EXPLICIT, NAMED post-settlement fixture builder.
///
/// This is the ONLY sanctioned entry point for suites that need a settled
/// pool state, and it is deliberately loud:
///
///   * it takes captured Mainnet accounts AS LOADED (byte-for-byte) and
///     applies the settlement to the caller's `target_orders` copy;
///   * it prints a banner recording exactly which byte ranges were
///     rewritten, and states that the result is POST-SETTLEMENT
///     (explicitly normalized) state — NOT an untouched Mainnet fixture;
///   * it returns the exact `PostSettlementDelta` so a suite can assert
///     that only the expected settlement-related fields changed.
///
/// The untouched behavior of the captured Mainnet state (including the
/// CalcPnlError-37 failure the stale mark produces) is covered by the
/// dedicated untouched-state tests in `raydium_v4_fork.rs`, which never
/// invoke this builder.
pub fn post_settlement_v4_pool_fixture(
    pool: &Account,
    target_orders: &mut Account,
    coin_vault: &Account,
    pc_vault: &Account,
) -> PostSettlementDelta {
    let before = target_orders.data.clone();
    let settled = settle_stale_v4_pnl_mark(pool, target_orders, coin_vault, pc_vault);
    if !settled {
        return PostSettlementDelta {
            settled: false,
            changed_ranges: Vec::new(),
        };
    }
    // Builder contract check: the rewrite MUST be confined to the two
    // calc_pnl fields. Compute the byte-level diff and assert it, then
    // report the SEMANTIC ranges (the two u128 fields) as the delta.
    let x_end = V4_TARGET_CALC_PNL_X_OFF + 16;
    let y_end = V4_TARGET_CALC_PNL_Y_OFF + 16;
    for (i, (b, a)) in before.iter().zip(target_orders.data.iter()).enumerate() {
        if b != a {
            assert!(
                (V4_TARGET_CALC_PNL_X_OFF..x_end).contains(&i)
                    || (V4_TARGET_CALC_PNL_Y_OFF..y_end).contains(&i),
                "P125-02 CONTRACT VIOLATION: byte {i} changed outside the calc_pnl fields — the settlement touched non-settlement state"
            );
        }
    }
    let changed_ranges = vec![
        (V4_TARGET_CALC_PNL_X_OFF, x_end),
        (V4_TARGET_CALC_PNL_Y_OFF, y_end),
    ];
    eprintln!(
        "POST-SETTLEMENT FIXTURE BUILDER (P125-02): the captured Mainnet snapshot exhibits the stale \
         Raydium v4 pnl mark — calc_pnl_x/y rewritten at byte ranges {changed_ranges:?}. The resulting \
         state is POST-SETTLEMENT (explicitly normalized in memory), NOT an untouched Mainnet fixture; \
         fixture FILES remain byte-for-byte mainnet, and the untouched-state failure behavior \
         (CalcPnlError 37) is covered by the dedicated stale-PNL tests in raydium_v4_fork.rs."
    );
    PostSettlementDelta {
        settled: true,
        changed_ranges,
    }
}

/// What `synthetic_stale_v4_pool_fixture` changed in the target-orders
/// account (and whether it could establish staleness at all).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticStaleDelta {
    /// true when the calc_pnl fields were rewritten into a VERIFIED stale
    /// mark (recorded K > current K, re-confirmed by the pure diagnostic
    /// after the rewrite). false when staleness could not be established.
    pub forced_stale: bool,
    /// true when the pool is in WithdrawOnly status — V4's withdraw skips
    /// calc_take_pnl entirely, so no calc_pnl rewrite can deterministically
    /// fail that withdraw and NOTHING was rewritten (a reported fixture
    /// limitation, never a fabricated failure).
    pub withdraw_only: bool,
    /// The current vault product K (ex-need_take pc * ex-need_take coin).
    pub current_k: u128,
    /// The recorded (rewritten) calc_pnl K — strictly greater than
    /// `current_k` when `forced_stale` is true.
    pub recorded_k: u128,
    /// The exact byte ranges rewritten (empty when nothing was rewritten):
    /// the two u128 calc_pnl fields.
    pub changed_ranges: Vec<(usize, usize)>,
}

/// P125-02 (review follow-up): the EXPLICIT, NAMED synthetic-stale fixture
/// builder — deterministic CalcPnlError-37 evidence that does not depend
/// on the captured Mainnet snapshot happening to be stale.
///
/// Motivation: `untouched_stale_mainnet_state_surfaces_calc_pnl_error_37`
/// can only observe the real V4 failure when the CAPTURED state actually
/// exhibits the stale mark; a healthy capture (the common case) reports a
/// fixture limitation instead. This builder CONSTRUCTS the stale condition:
/// it takes the byte-for-byte captured accounts and rewrites ONLY the two
/// `calc_pnl` u128 fields in the caller's `target_orders` IN-MEMORY COPY
/// to a mark strictly above the current vault product K — the exact state
/// shape that made the real deployed V4 bytecode revert with CalcPnlError
/// 37 in fork-harness CI (job 140886613649). The real withdraw path is
/// then exercised against this state by the dedicated test in
/// `raydium_v4_fork.rs`.
///
/// Loudness and isolation contracts (same discipline as
/// `post_settlement_v4_pool_fixture`):
///
///   * the captured fixture FILES are never touched — only the caller's
///     in-memory copy is rewritten, and only inside the two calc_pnl
///     fields (asserted byte-exactly);
///   * the result is verified stale BEFORE it is returned: the pure
///     diagnostic `stale_v4_pnl_mark_status` must report
///     `Stale { recorded_k > current_k }` on the rewritten copy — if the
///     rewrite cannot establish staleness (degenerate fixture numbers),
///     the builder panics loudly instead of returning a state the test
///     would then silently mis-read;
///   * WithdrawOnly pools are reported (`withdraw_only = true`, nothing
///     rewritten): V4 skips calc_take_pnl entirely in that status, so no
///     calc_pnl rewrite can deterministically fail the withdraw — a
///     fixture limitation, reported not fabricated;
///   * deterministic and idempotent: the mark is computed from the vault
///     amounts (never from the previous mark), so repeated application
///     yields identical bytes.
pub fn synthetic_stale_v4_pool_fixture(
    pool: &Account,
    target_orders: &mut Account,
    coin_vault: &Account,
    pc_vault: &Account,
) -> SyntheticStaleDelta {
    let no_change = |withdraw_only: bool, current_k: u128| SyntheticStaleDelta {
        forced_stale: false,
        withdraw_only,
        current_k,
        recorded_k: 0,
        changed_ranges: Vec::new(),
    };

    let status = v4_read_u64(&pool.data, V4_AMM_STATUS_OFF, "status", "pool.bin");
    if status == V4_STATUS_WITHDRAW_ONLY {
        eprintln!(
            "SYNTHETIC-STALE FIXTURE BUILDER (P125-02): pool is in WithdrawOnly status — V4's \
             withdraw skips calc_take_pnl entirely, so a synthetic stale mark CANNOT \
             deterministically fail the withdraw. Nothing rewritten; the scenario is reported \
             as a fixture limitation, not fabricated."
        );
        return no_change(true, 0);
    }

    let coin_decimals = v4_read_u64(
        &pool.data,
        V4_AMM_COIN_DECIMALS_OFF,
        "coin_decimals",
        "pool.bin",
    ) as u32;
    let pc_decimals = v4_read_u64(
        &pool.data,
        V4_AMM_PC_DECIMALS_OFF,
        "pc_decimals",
        "pool.bin",
    ) as u32;
    let sys_decimal_value = v4_read_u64(
        &pool.data,
        V4_AMM_SYS_DECIMAL_VALUE_OFF,
        "sys_decimal_value",
        "pool.bin",
    ) as u128;
    assert!(
        sys_decimal_value > 0,
        "FORK-FIXTURE: pool.bin sys_decimal_value is zero — not a valid Raydium v4 amm account"
    );

    let need_take_coin = v4_read_u64(
        &pool.data,
        V4_AMM_NEED_TAKE_PNL_COIN_OFF,
        "need_take_pnl_coin",
        "pool.bin",
    );
    let need_take_pc = v4_read_u64(
        &pool.data,
        V4_AMM_NEED_TAKE_PNL_PC_OFF,
        "need_take_pnl_pc",
        "pool.bin",
    );
    let coin_vault_amount = v4_read_u64(
        &coin_vault.data,
        V4_TOKEN_ACCOUNT_AMOUNT_OFF,
        "amount",
        "coin_vault.bin",
    );
    let pc_vault_amount = v4_read_u64(
        &pc_vault.data,
        V4_TOKEN_ACCOUNT_AMOUNT_OFF,
        "amount",
        "pc_vault.bin",
    );
    assert!(
        coin_vault_amount >= need_take_coin && pc_vault_amount >= need_take_pc,
        "FORK-FIXTURE: need_take_pnl (coin={need_take_coin}, pc={need_take_pc}) exceeds the vault balances (coin={coin_vault_amount}, pc={pc_vault_amount}) — broken fixture state; V4's own checked_sub would reject this withdraw too"
    );
    let total_coin_without_take_pnl = (coin_vault_amount - need_take_coin) as u128;
    let total_pc_without_take_pnl = (pc_vault_amount - need_take_pc) as u128;
    let current_k = total_pc_without_take_pnl
        .checked_mul(total_coin_without_take_pnl)
        .expect("FORK-FIXTURE: vault product overflows u128 — corrupt fixture");

    // The synthetic stale mark: the SETTLED mark (the normalized ex-need_take
    // vault amounts — exactly what a mainnet settlement would record), with
    // BOTH sides doubled. The doubled mark restores to ≈ 2× the current
    // vault amounts on each side, so the recorded product K is ≈ 4× the
    // current K — strictly stale with a wide, rounding-proof margin. The
    // values are computed from the VAULT amounts (never from the previous
    // mark), so the builder is deterministic and idempotent.
    let stale_x = v4_normalize_decimal(total_pc_without_take_pnl, pc_decimals, sys_decimal_value)
        .checked_mul(2)
        .expect("FORK-FIXTURE: synthetic calc_pnl_x overflows u128 — corrupt fixture");
    let stale_y = v4_normalize_decimal(
        total_coin_without_take_pnl,
        coin_decimals,
        sys_decimal_value,
    )
    .checked_mul(2)
    .expect("FORK-FIXTURE: synthetic calc_pnl_y overflows u128 — corrupt fixture");

    let x_end = V4_TARGET_CALC_PNL_X_OFF + 16;
    let y_end = V4_TARGET_CALC_PNL_Y_OFF + 16;
    assert!(
        target_orders.data.len() >= y_end,
        "FORK-FIXTURE: target_orders data is {} bytes, too short for the calc_pnl fields — broken fixture state",
        target_orders.data.len()
    );
    let before = target_orders.data.clone();
    target_orders.data[V4_TARGET_CALC_PNL_X_OFF..x_end].copy_from_slice(&stale_x.to_le_bytes());
    target_orders.data[V4_TARGET_CALC_PNL_Y_OFF..y_end].copy_from_slice(&stale_y.to_le_bytes());

    // Builder contract check: the rewrite MUST be confined to the two
    // calc_pnl fields (byte-exactly, same discipline as the post-settlement
    // builder).
    for (i, (b, a)) in before.iter().zip(target_orders.data.iter()).enumerate() {
        if b != a {
            assert!(
                (V4_TARGET_CALC_PNL_X_OFF..x_end).contains(&i)
                    || (V4_TARGET_CALC_PNL_Y_OFF..y_end).contains(&i),
                "P125-02 CONTRACT VIOLATION: byte {i} changed outside the calc_pnl fields — the synthetic-stale builder touched non-calc_pnl state"
            );
        }
    }
    let changed_ranges = vec![
        (V4_TARGET_CALC_PNL_X_OFF, x_end),
        (V4_TARGET_CALC_PNL_Y_OFF, y_end),
    ];

    // VERIFIED STALENESS: the pure diagnostic must confirm the rewritten
    // copy is stale with recorded_k > current_k. A rewrite that cannot
    // establish staleness (degenerate fixture numbers where normalize/restore
    // rounding collapses the mark to zero) is a loud construction failure —
    // never a state the test would silently mis-read.
    let recorded_k = match stale_v4_pnl_mark_status(pool, target_orders, coin_vault, pc_vault) {
        V4StalePnlStatus::Stale {
            current_k: diag_current,
            recorded_k,
        } => {
            assert_eq!(
                diag_current, current_k,
                "FORK-FIXTURE: the diagnostic's current_k diverged from the builder's — inconsistent fixture reads"
            );
            assert!(
                recorded_k > current_k,
                "FORK-FIXTURE: the synthetic mark did not establish staleness (recorded K {recorded_k} <= current K {current_k}) — degenerate fixture numbers (normalize/restore rounding collapsed the mark); refusing to return a state the test would mis-read"
            );
            recorded_k
        }
        other => panic!(
            "FORK-FIXTURE: the synthetic mark must diagnose as Stale, got {other:?} — the rewrite failed to establish the CalcPnlError-37 condition"
        ),
    };

    eprintln!(
        "SYNTHETIC-STALE FIXTURE BUILDER (P125-02): a DETERMINISTIC stale Raydium v4 pnl mark was \
         constructed in the in-memory target_orders COPY — calc_pnl_x/y rewritten at byte ranges \
         {changed_ranges:?} so the recorded K {recorded_k} strictly exceeds the current vault K \
         {current_k}. The resulting state is SYNTHETIC STALE (in-memory only); fixture FILES remain \
         byte-for-byte mainnet, and the untouched-state behavior of the captured snapshot is \
         covered by the dedicated untouched-state tests in raydium_v4_fork.rs."
    );
    SyntheticStaleDelta {
        forced_stale: true,
        withdraw_only: false,
        current_k,
        recorded_k,
        changed_ranges,
    }
}
