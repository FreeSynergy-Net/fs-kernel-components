//! Pattern: none (test). `DrawCtx` carries the clock: the system clock without a host, the injected one when the host says so.

use std::sync::Arc;

use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, PlaceInfo};
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::today::{days_of, noon_of};
use fs_components_styles::StyleId;
use fs_kernel_types::{FixedClock, Utc};
use fs_kernel_words::Locale;

fn input() -> FormInput {
    FormInput {
        form: "x@1.0.0".to_owned(),
        rows: Vec::new(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx() -> DrawCtx {
    DrawCtx::new(
        PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
}

#[test]
fn without_a_host_clock_the_context_reads_the_system_clock() {
    // 2026-01-01 is day 20454; the system clock of any machine running this is later.
    assert!(ctx().today_days() >= 20_454, "{}", ctx().today_days());
}

#[test]
fn an_injected_fixed_clock_gives_its_day_whatever_the_system_says() {
    let c = ctx().with_clock(Arc::new(FixedClock::at(noon_of(20_402))));
    assert_eq!(c.today_days(), 20_402);
    assert_eq!(c.clock.now().millis(), (20_402 * 86_400 + 43_200) * 1000);
}

#[test]
fn the_day_before_1970_rounds_down_not_towards_zero() {
    assert_eq!(days_of(Utc::from_millis(-1_000)), -1);
    assert_eq!(days_of(Utc::from_millis(86_399_000)), 0);
    assert_eq!(days_of(Utc::from_millis(86_400_000)), 1);
}
