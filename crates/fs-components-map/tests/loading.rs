//! Fetching tiles: a hanging source gives up its place, what is no longer wanted gives up its place, a failure is not
//! kept for good, the requests of a draw and the requests alive are bounded, and the draw never waits.
//!
//! Pattern: none (tests). The source answers, hangs or fails on demand; the host runs the futures when the test says
//! so and the clock is set by the test.

mod common;
mod loading_support;

use std::collections::HashSet;
use std::sync::Arc;

use common::serial;
use fs_components_app::Surface;
use fs_components_map::{Limits, MapPosition, TileId};
use loading_support::*;

fn clock() -> Arc<TestClock> {
    Arc::default()
}

#[test]
fn the_draw_asks_for_tiles_but_never_waits_for_them() {
    let _g = serial();
    let source = Scripted::new(Mode::Answer);
    let s = surface(&source, limits(5000, 60_000, 256), 0.0, &clock());
    let _ = s.build(100.0, 100.0);
    assert_eq!(source.asked(), 0, "the draw only hands the future over");
    assert_eq!(s.tiles_loading(), 1);
    run_all();
    assert_eq!(source.asked(), 1);
    assert_eq!(s.tiles_kept(), 1, "the answer is kept when it comes");
}

#[test]
fn at_most_the_requests_of_one_draw_start_and_no_more_than_in_flight_stay_alive() {
    let _g = serial();
    let source = Scripted::new(Mode::Hang);
    let s = surface(&source, limits(60_000, 60_000, 256), 5.0, &clock());
    let per_draw = Limits::default().tile_requests_per_frame;
    let alive = Limits::default().tiles_in_flight;
    draw(&s);
    assert_eq!(source.asked(), per_draw, "no fifth while one draw");
    for _ in 0..4 {
        draw(&s);
        assert!(s.tiles_in_flight() <= alive);
    }
    assert_eq!(
        source.asked(),
        alive,
        "no request past the cap while they hang"
    );
    assert!(
        source
            .most_running
            .load(std::sync::atomic::Ordering::SeqCst)
            <= alive
    );
    source.release();
    run_all();
    assert_eq!(s.tiles_in_flight(), 0, "they came back");
}

#[test]
fn a_hanging_source_gives_up_its_places_after_the_time() {
    let _g = serial();
    let (source, clock) = (Scripted::new(Mode::Hang), clock());
    let s = surface(&source, limits(150, 60_000, 256), 5.0, &clock);
    draw(&s);
    assert_eq!(s.tiles_loading(), 4);
    clock.advance(200);
    let before = source.asked();
    draw(&s);
    assert!(
        source.asked() > before,
        "the places came back: others are asked"
    );
    source.release();
    run_all();
    assert_eq!(s.tiles_in_flight(), 0);
}

#[test]
fn a_late_answer_of_a_tile_that_gave_up_its_place_is_thrown_away() {
    let _g = serial();
    let (source, clock) = (Scripted::new(Mode::Hang), clock());
    let s = surface(
        &source,
        Limits {
            tiles_in_flight: 4,
            ..limits(150, 60_000, 256)
        },
        5.0,
        &clock,
    );
    draw(&s);
    clock.advance(200);
    draw(&s); // the four gave up; four are alive, so no new request starts
    assert_eq!(s.tiles_loading(), 0);
    source.release();
    run_all();
    assert_eq!(s.tiles_kept(), 0, "the answers came too late");
}

#[test]
fn a_tile_that_is_no_longer_wanted_gives_up_its_place() {
    let _g = serial();
    let source = Scripted::new(Mode::Hang);
    let s = surface(&source, limits(60_000, 60_000, 256), 5.0, &clock());
    draw(&s);
    let first: HashSet<TileId> = source.asked.lock().unwrap().iter().copied().collect();
    assert_eq!(first.len(), 4);
    // the view goes far away: the places are free at once, without waiting for the time limit
    s.go_to(MapPosition::new(-120.0, -33.0, 5.0));
    draw(&s);
    assert!(
        source
            .asked
            .lock()
            .unwrap()
            .iter()
            .any(|t| !first.contains(t))
    );
    assert!(s.tiles_loading() <= 4, "only the new view holds places");
}

#[test]
fn a_failure_is_not_kept_for_good_it_is_asked_again_after_the_time() {
    let _g = serial();
    let (source, clock) = (Scripted::new(Mode::Fail), clock());
    let s = surface(&source, limits(5000, 700, 256), 0.0, &clock);
    draw_small(&s);
    let once = source.asked();
    assert_eq!(once, 1);
    clock.advance(60);
    draw_small(&s);
    assert_eq!(source.asked(), once, "not again at once");
    source.set(Mode::Answer);
    clock.advance(700);
    draw_until(&s, "the tile arrived after the retry", || {
        s.tiles_kept() > 0
    });
    assert_eq!(source.asked(), once + 1, "asked once more");
}

#[test]
fn no_such_tile_is_kept_for_good() {
    let _g = serial();
    let (source, clock) = (Scripted::new(Mode::Missing), clock());
    let s = surface(&source, limits(5000, 50, 256), 0.0, &clock);
    draw_small(&s);
    assert_eq!(s.tiles_kept(), 1);
    let asked = source.asked();
    clock.advance(10_000);
    draw_small(&s);
    assert_eq!(
        source.asked(),
        asked,
        "an answer of 'none' is not asked again"
    );
}

#[test]
fn a_source_that_never_answers_stalls_the_map_and_says_so_until_it_comes_back() {
    let _g = serial();
    let (source, clock) = (Scripted::new(Mode::Hang), clock());
    let s = surface(&source, limits(40, 60_000, 256), 5.0, &clock);
    assert!(!s.source_stalled());
    draw_until(&s, "the requests hang", || s.source_stalled());
    clock.advance(100); // the places are given up, the requests are still alive
    for _ in 0..3 {
        draw(&s);
    }
    assert!(s.source_stalled());
    assert_eq!(
        source.asked(),
        Limits::default().tiles_in_flight,
        "no request past the cap"
    );
    source.release();
    run_all();
    assert!(!s.source_stalled());
}
