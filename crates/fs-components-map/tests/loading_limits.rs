//! The limits of loading are data: the shipped file reads, both counts are held between 1 and the ceiling, a bad row
//! keeps the last-resort value.
//!
//! Pattern: none (tests).

use std::time::Duration;

use fs_components_map::{CEILING_REQUESTS, Limits, MOST_KEPT, MOST_KEPT_BYTES};

#[test]
fn the_shipped_file_reads() {
    let shipped = Limits::from_text(include_str!("../data/limits.toml"));
    assert_eq!(shipped, Limits::default());
    assert_eq!(shipped.tile_requests_per_frame, 4);
    assert_eq!(shipped.tiles_in_flight, 8);
    assert_eq!(shipped.load_timeout, Duration::from_secs(20));
    assert_eq!(shipped.retry_after, Duration::from_secs(30));
    assert_eq!(shipped.most_kept, MOST_KEPT);
    assert_eq!(shipped.most_bytes, MOST_KEPT_BYTES);
}

#[test]
fn a_count_below_one_or_above_the_ceiling_is_held() {
    let low = Limits::from_text("tiles_in_flight = 0\ntile_requests_per_frame = 0");
    assert_eq!((low.tiles_in_flight, low.tile_requests_per_frame), (1, 1));
    let high = Limits::from_text("tiles_in_flight = 1000\ntile_requests_per_frame = 1000");
    assert_eq!(high.tiles_in_flight, CEILING_REQUESTS);
    assert_eq!(high.tile_requests_per_frame, CEILING_REQUESTS);
    assert_eq!(CEILING_REQUESTS, 64);
    let by_hand = Limits {
        tiles_in_flight: 0,
        tile_requests_per_frame: usize::MAX,
        ..Limits::default()
    }
    .clamped();
    assert_eq!(
        (by_hand.tiles_in_flight, by_hand.tile_requests_per_frame),
        (1, 64)
    );
}

#[test]
fn a_missing_or_bad_row_keeps_the_last_resort_value() {
    let bad = Limits::from_text("tiles_in_flight = \"many\"\ntile_requests_per_frame = -3");
    assert_eq!((bad.tiles_in_flight, bad.tile_requests_per_frame), (8, 4));
    let nothing = Limits::from_text("this is not toml [");
    assert_eq!(nothing, Limits::default());
}
