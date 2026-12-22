//! The time the guard goes by.
//!
//! Pattern: Strategy (`fs_kernel_types::Monotonic`, injectable, so tests need no waiting). The clock is the one of the kernel types;
//! this file holds only the delays and the reading in milliseconds.

use fs_kernel_types::Monotonic;

/// How long a new or changed question keeps Allow disarmed (provisional).
pub const ARM_DELAY_MS: u64 = 700;
/// The least delay that can be asked for: arming cannot be switched off.
pub const MIN_DELAY_MS: u64 = 300;

/// The milliseconds `clock` has run since it started.
pub(super) fn elapsed_ms(clock: &dyn Monotonic) -> u64 {
    u64::try_from(clock.elapsed().as_millis()).unwrap_or(u64::MAX)
}
