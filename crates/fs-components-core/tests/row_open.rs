//! The gesture `open` on a record row: a double click (two clicks on the same row within the interval) and Ctrl+Enter, against a host
//! that records what it was asked to fire.
//!
//! Pattern: none (tests). The clock is a fake, so the time is set by the test.
//!
//! Mutants (each must turn a test red):
//! - the second click fires `activate` again -> `a_double_click_fires_open_once_and_activate_once`
//! - a click on another row counts as the second -> `two_clicks_on_different_rows_are_no_double_click`
//! - the interval is a literal -> `the_interval_is_data_and_changes_the_result`
//! - Ctrl+Enter is `activate` -> `ctrl_enter_fires_open_and_enter_stays_activate`
#![allow(clippy::pedantic)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_core::keys::{Key, KeyEvent};
use fs_components_core::row_commands::{
    ClickClock, ClickInterval, DoubleClick, FireRow, IntervalError, Outcome, RowCommands,
};

/// A clock the test moves.
#[derive(Default)]
struct Clock(AtomicU64);

impl Clock {
    fn pass(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::Relaxed);
    }
}

impl ClickClock for Clock {
    fn since_start(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::Relaxed))
    }
}

/// A host that binds the triggers in `bound` and logs every fire.
struct Host {
    bound: Vec<&'static str>,
    log: Mutex<Vec<String>>,
}

impl FormWrite for Host {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire(&self, g: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        if self.bound.contains(&g.trigger) {
            Ok(())
        } else {
            Err(WriteRefused::unbound(g.trigger))
        }
    }
    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        _a: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.may_fire(g, record)?;
        self.log
            .lock()
            .unwrap()
            .push(format!("{} {}", g.trigger, record.unwrap_or("-")));
        Ok(WriteDone::default())
    }
}

struct Table {
    host: Arc<Host>,
    clock: Arc<Clock>,
    clicks: DoubleClick,
    fire: Arc<FireRow>,
}

impl Table {
    fn new(bound: Vec<&'static str>) -> Self {
        let host = Arc::new(Host {
            bound,
            log: Mutex::default(),
        });
        let clock = Arc::new(Clock::default());
        let clicks = DoubleClick::new(clock.clone(), ClickInterval::standard());
        let fire = Arc::new(FireRow::new(host.clone(), Arc::new(|c: &str| c.to_owned())));
        Self {
            host,
            clock,
            clicks,
            fire,
        }
    }

    fn row(&self, n: usize) -> RowCommands {
        RowCommands::new(format!("t-row-{n}"), format!("p{n}"), self.fire.clone())
            .with_clicks(self.clicks.clone())
    }

    fn log(&self) -> Vec<String> {
        self.host.log.lock().unwrap().clone()
    }
}

fn all() -> Vec<&'static str> {
    vec![trigger::ACTIVATE, trigger::OPEN, trigger::MENU]
}

#[test]
fn a_double_click_fires_open_once_and_activate_once() {
    let t = Table::new(all());
    assert_eq!(t.row(2).click(), Outcome::Activated);
    t.clock.pass(200);
    assert_eq!(t.row(2).click(), Outcome::Opened);
    assert_eq!(t.log(), ["activate p2", "open p2"]);
}

#[test]
fn a_single_click_only_activates_and_a_third_click_starts_again() {
    let t = Table::new(all());
    assert_eq!(t.row(2).click(), Outcome::Activated);
    assert_eq!(t.log(), ["activate p2"]);
    t.clock.pass(200);
    t.row(2).click();
    t.clock.pass(100);
    // the second click was used up: this one is a first click again
    assert_eq!(t.row(2).click(), Outcome::Activated);
    assert_eq!(t.log(), ["activate p2", "open p2", "activate p2"]);
}

#[test]
fn two_clicks_on_different_rows_are_no_double_click() {
    let t = Table::new(all());
    t.row(1).click();
    t.clock.pass(100);
    assert_eq!(t.row(2).click(), Outcome::Activated);
    assert_eq!(t.log(), ["activate p1", "activate p2"]);
}

#[test]
fn a_slow_second_click_is_a_first_click() {
    let t = Table::new(all());
    t.row(1).click();
    t.clock.pass(5_000);
    assert_eq!(t.row(1).click(), Outcome::Activated);
    assert_eq!(t.log(), ["activate p1", "activate p1"]);
}

#[test]
fn the_interval_is_data_and_changes_the_result() {
    let data = ClickInterval::parse("double_click_ms = 100").unwrap();
    assert_eq!(data.time(), Duration::from_millis(100));
    let t = Table::new(all());
    t.row(1).click();
    t.clock.pass(300);
    // 300 ms is a double click by the default (500) ...
    assert_eq!(t.row(1).click(), Outcome::Opened);
    // ... and none with the person's 100 ms
    t.row(1).click();
    t.clock.pass(300);
    assert_eq!(t.row(1).with_double_click(data).click(), Outcome::Activated);
    assert_eq!(ClickInterval::standard().time(), Duration::from_millis(500));
}

#[test]
fn a_bad_interval_text_is_refused() {
    for text in ["", "double_click_ms = 0", "double_click_ms = \"x\"", "= ="] {
        assert_eq!(
            ClickInterval::parse(text),
            Err(IntervalError::NoInterval),
            "{text}"
        );
    }
}

#[test]
fn a_host_without_an_open_action_does_nothing_on_a_double_click() {
    let t = Table::new(vec![trigger::ACTIVATE]);
    t.row(2).click();
    t.clock.pass(100);
    t.row(2).click();
    assert_eq!(t.log(), ["activate p2"]);
    let mut ctrl = KeyEvent::new(Key::Enter);
    ctrl.ctrl = true;
    t.row(2).key_press(&ctrl);
    assert_eq!(t.log(), ["activate p2"]);
}

#[test]
fn ctrl_enter_fires_open_and_enter_stays_activate() {
    let t = Table::new(all());
    let mut ctrl = KeyEvent::new(Key::Enter);
    ctrl.ctrl = true;
    assert_eq!(t.row(3).key_press(&ctrl), Outcome::Opened);
    assert_eq!(
        t.row(3).key_press(&KeyEvent::new(Key::Enter)),
        Outcome::Activated
    );
    assert_eq!(t.log(), ["open p3", "activate p3"]);
    // Alt+Enter is "Properties" elsewhere: not ours; Shift+Ctrl+Enter neither
    let mut alt = KeyEvent::new(Key::Enter);
    alt.alt = true;
    assert_eq!(t.row(3).key_press(&alt), Outcome::Nothing);
    ctrl.shift = true;
    assert_eq!(t.row(3).key_press(&ctrl), Outcome::Nothing);
}
