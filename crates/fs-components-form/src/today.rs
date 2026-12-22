//! The day of a moment: the one small computation the components need beside `fs_kernel_types::Clock`.
//!
//! Pattern: Utility over a value (no clock type of its own: "now" is `fs_kernel_types::Clock`, §7a.8 define once). A component asks
//! `DrawCtx::clock` for the instant and turns it into a day here; the zone is UTC (the context knows no zone yet).

use fs_kernel_types::Utc;

/// Milliseconds in a day.
const DAY_MILLIS: i64 = 86_400_000;

/// The day of `at` in UTC, counted in days since 1970-01-01.
#[must_use]
pub fn days_of(at: Utc) -> i64 {
    at.millis().div_euclid(DAY_MILLIS)
}

/// The minute of the day of `at` in UTC (0 to 1439).
#[must_use]
pub fn minute_of_day(at: Utc) -> i64 {
    at.millis().rem_euclid(DAY_MILLIS) / 60_000
}

/// Noon UTC of the day `days` since 1970-01-01 (the moment a view pinned to a day uses; tests and pictures).
#[must_use]
pub fn noon_of(days: i64) -> Utc {
    Utc::from_millis(days * DAY_MILLIS + DAY_MILLIS / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_is_cut_at_utc_midnight_before_and_after_1970() {
        assert_eq!(days_of(Utc::from_millis(-1)), -1);
        assert_eq!(days_of(Utc::from_millis(86_399_999)), 0);
        assert_eq!(days_of(Utc::from_millis(86_400_000)), 1);
    }

    #[test]
    fn noon_is_the_middle_of_its_day() {
        assert_eq!(days_of(noon_of(20_402)), 20_402);
        assert_eq!(minute_of_day(noon_of(20_402)), 720);
    }
}
