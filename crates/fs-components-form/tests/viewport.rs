//! The viewport rows, and what a holder answers.
//!
//! Pattern: Template Method – the rows are the kit's; this file supplies the holders and the Told answers.

use fs_components_form::capability::{Capabilities, Viewing, Viewport};
use fs_components_form::component::{Mounted, check_viewport};
use fs_components_form::view2d::{Bounds, Extent, Limits, Offset, Point, Steps, View2d};
use fs_kernel_decision::Ruling;

fn fresh() -> View2d {
    View2d::new(Extent::new(800.0, 600.0).unwrap(), Limits::standard())
}

/// A holder that does nothing but keep the state.
struct Holder(Viewing);

impl Mounted for Holder {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities {
            viewport: Some(self),
            ..Capabilities::NONE
        }
    }
}

impl Viewport for Holder {
    fn viewport(&self) -> &Viewing {
        &self.0
    }
}

#[test]
fn a_holder_passes_the_kit() {
    assert_eq!(check_viewport(&Holder(Viewing::new(fresh()))), []);
}

#[test]
fn a_holder_without_a_view_fails_the_kit_and_says_no() {
    let none = Holder(Viewing::none(fresh()));
    assert_ne!(check_viewport(&none), []);
    assert!(matches!(
        none.pan(Offset::new(1.0, 1.0).unwrap()),
        Ruling::No(_)
    ));
}

#[test]
fn unchanged_is_told() {
    let holder = Holder(Viewing::new(fresh()));
    assert!(matches!(
        holder.pan(Offset::default()),
        Ruling::Yes(fs_components_form::capability::Done::Unchanged)
    ));
    assert!(matches!(
        holder.zoom_by(Steps::new(1)),
        Ruling::Yes(fs_components_form::capability::Done::Changed)
    ));
}

#[test]
fn a_fit_the_limits_stop_says_partial() {
    let holder = Holder(Viewing::new(fresh()));
    // 100 000 units across cannot show in 800 pixels at the smallest scale
    let far = [
        Point::new(-50_000.0, 0.0).unwrap(),
        Point::new(50_000.0, 0.0).unwrap(),
    ];
    assert!(matches!(holder.fit(&far), Ruling::NotYet(_)));
    assert_eq!(holder.view().scale(), Limits::standard().min());
    let near = [
        Point::new(-10.0, 0.0).unwrap(),
        Point::new(10.0, 5.0).unwrap(),
    ];
    assert!(matches!(holder.fit(&near), Ruling::Yes(_)));
}

#[test]
fn fit_of_nothing_and_one_point() {
    let holder = Holder(Viewing::new(fresh()));
    assert!(matches!(holder.fit(&[]), Ruling::NotYet(_)));
    let at = Point::new(3.0, 4.0).unwrap();
    assert!(matches!(holder.fit(&[at]), Ruling::Yes(_)));
    assert_eq!(holder.view().scale(), Limits::standard().single_point());
    assert_eq!(holder.view().centre(), at);
}

#[test]
fn bounds_limit_only_the_centre() {
    let bounds = Bounds::between(
        Point::new(-10.0, -10.0).unwrap(),
        Point::new(10.0, 10.0).unwrap(),
    );
    let holder = Holder(Viewing::new(fresh().bounded(Some(bounds))));
    let _told = holder.pan(Offset::new(1000.0, 1000.0).unwrap());
    assert!(bounds.contains(holder.view().centre()));
    let before = holder.view().scale();
    let _told = holder.zoom_by(Steps::new(3));
    assert_ne!(holder.view().scale(), before);
}

#[test]
fn view_state_is_handed_over() {
    let from = Viewing::new(fresh());
    let _told = from.pan(Offset::new(5.0, 6.0).unwrap());
    let _told = from.zoom_by(Steps::new(2));
    let to = Viewing::new(fresh());
    let _told = to.take_over(&from.keep());
    assert_eq!(to.view(), from.view());
}
