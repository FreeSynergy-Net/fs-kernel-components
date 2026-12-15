//! The kit rows run against the holders of this crate.
//!
//! Pattern: Template Method – the rows are the kit's; this file only supplies the holders.

use fs_components_canvas::kit::check_viewport;
use fs_components_canvas::{
    Bounds, Extent, FakeHolder, Limits, NoViewport, Offset, Point, Steps, View2d, ViewHolder,
    ViewOrder, Viewport,
};

fn fresh() -> View2d {
    View2d::new(Extent::new(800.0, 600.0).unwrap(), Limits::standard())
}

#[test]
fn view_holder_passes_the_kit() {
    check_viewport(&ViewHolder::new(fresh())).unwrap();
}

#[test]
fn fake_holder_passes_the_kit_and_remembers_orders() {
    let fake = FakeHolder::new(fresh());
    check_viewport(&fake).unwrap();
    let told = fake.told();
    assert!(matches!(told.first(), Some(ViewOrder::Pan(_))));
    assert!(matches!(told.last(), Some(ViewOrder::Fit(points)) if points.is_empty()));
    assert_eq!(told.len(), 7);
}

#[test]
fn a_holder_without_a_view_fails_the_kit() {
    let fault = check_viewport(&NoViewport::new(fresh())).unwrap_err();
    assert!(fault.to_string().contains("pan-then-reverse"));
}

#[test]
fn bounds_keep_the_centre_inside() {
    let bounds = Bounds::between(
        Point::new(-10.0, -10.0).unwrap(),
        Point::new(10.0, 10.0).unwrap(),
    );
    let holder = ViewHolder::new(fresh().bounded(Some(bounds)));
    let view = holder.pan(Offset::new(1000.0, 1000.0).unwrap()).unwrap();
    assert!(bounds.contains(view.centre()));
}

#[test]
fn one_point_fits_at_the_single_point_scale() {
    let holder = ViewHolder::new(fresh());
    let at = Point::new(3.0, 4.0).unwrap();
    let view = holder.fit(&[at]).unwrap();
    assert_eq!(view.scale(), Limits::standard().single_point());
    assert_eq!(view.centre(), at);
    // two steps in and two out give the scale back (inside the limits)
    holder.zoom(Steps::new(2)).unwrap();
    assert_eq!(holder.zoom(Steps::new(-2)).unwrap().scale(), view.scale());
}
