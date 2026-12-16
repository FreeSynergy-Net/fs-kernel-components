//! The way of a connector and the anchors of its ends: every direction, the screenshot case, overlapping boxes, curves found on
//! the curve, anchors that stay and that round-trip through the form.
//!
//! Pattern: Test Double – a canvas over a recording owner.

mod support;

use fs_components_canvas::{
    Anchor, AnchorPoint, Bezier, Canvas, EdgeRoute, EdgeStyles, Ends, Hit, Straight,
};
use fs_components_form::capability::Edge;
use fs_components_form::view2d::{Bounds, Span};
use support::{Owner, key, place, point, yes};

fn bounds(x: f64, y: f64, w: f64, h: f64) -> Bounds {
    Bounds::between(point(x, y), point(x + w, y + h))
}

fn flat() -> Span {
    Span::new(0.5).unwrap()
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: key(from),
        to: key(to),
        kind: fs_components_canvas::CanvasLimits::standard()
            .kind()
            .clone(),
    }
}

// ---- the anchors of a link end ----

fn auto(from: &Bounds, to: &Bounds) -> (f64, f64, f64, f64) {
    let course = Straight.course(from, to, Ends::default(), flat());
    (
        course.start().x().get(),
        course.start().y().get(),
        course.end().x().get(),
        course.end().y().get(),
    )
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn the_link_starts_on_the_border_in_every_direction() {
    let from = bounds(0.0, 0.0, 100.0, 50.0);
    for (dx, dy) in [
        (300.0, 0.0),
        (-300.0, 0.0),
        (0.0, 200.0),
        (0.0, -200.0),
        (300.0, 200.0),
        (-300.0, 200.0),
        (300.0, -200.0),
        (-300.0, -200.0),
        (30.0, 200.0),
    ] {
        let to = bounds(dx, dy, 100.0, 50.0);
        let (sx, sy, ex, ey) = auto(&from, &to);
        let on_border = |x: f64, y: f64, b: &Bounds| {
            let (min, max) = (b.min(), b.max());
            let inside = x >= min.x().get() - 1e-6
                && x <= max.x().get() + 1e-6
                && y >= min.y().get() - 1e-6
                && y <= max.y().get() + 1e-6;
            let on_edge = near(x, min.x().get())
                || near(x, max.x().get())
                || near(y, min.y().get())
                || near(y, max.y().get());
            inside && on_edge
        };
        assert!(on_border(sx, sy, &from), "start {dx},{dy}: {sx},{sy}");
        assert!(on_border(ex, ey, &to), "end {dx},{dy}: {ex},{ey}");
        assert!(sx.is_finite() && sy.is_finite() && ex.is_finite() && ey.is_finite());
    }
}

#[test]
fn the_screenshot_case_a_link_straight_down_starts_at_the_bottom_border() {
    // Build (-40,-150 200x90) to Check (-40,40 200x90): vertical, equal middles across
    let build = bounds(-40.0, -150.0, 200.0, 90.0);
    let check = bounds(-40.0, 40.0, 200.0, 90.0);
    let (sx, sy, ex, ey) = auto(&build, &check);
    assert!(near(sx, 60.0) && near(sy, -60.0), "{sx},{sy}");
    assert!(near(ex, 60.0) && near(ey, 40.0), "{ex},{ey}");
}

#[test]
fn boxes_that_overlap_or_coincide_have_an_answer_and_no_nan() {
    let a = bounds(0.0, 0.0, 100.0, 50.0);
    for b in [
        bounds(0.0, 0.0, 100.0, 50.0),
        bounds(40.0, 10.0, 100.0, 50.0),
        bounds(10.0, 5.0, 20.0, 10.0),
        bounds(0.0, 0.0, 0.0, 0.0),
    ] {
        for route in [&Straight as &dyn EdgeRoute, &Bezier::standard()] {
            let course = route.course(&a, &b, Ends::default(), flat());
            assert!(
                course
                    .points()
                    .iter()
                    .all(|p| p.x().get().is_finite() && p.y().get().is_finite())
            );
            assert!(course.points().len() >= 2);
        }
    }
    // overlapping: the link never runs past the other middle (the shorter way)
    let (sx, sy, ex, ey) = auto(&a, &bounds(40.0, 10.0, 100.0, 50.0));
    let (cx, cy) = (90.0, 35.0);
    assert!((sx - 50.0).hypot(sy - 25.0) <= (cx - 50.0f64).hypot(cy - 25.0) + 1e-6);
    assert!((ex - 90.0).hypot(ey - 35.0) <= (cx - 50.0f64).hypot(cy - 25.0) + 1e-6);
}

#[test]
fn a_fixed_end_stays_at_its_point_when_the_item_moves_and_resizes() {
    let ends = Ends {
        from: Anchor::Fixed(AnchorPoint::BottomRight),
        to: Anchor::Auto,
    };
    let target = bounds(300.0, 200.0, 100.0, 50.0);
    for from in [
        bounds(0.0, 0.0, 100.0, 50.0),
        bounds(20.0, 30.0, 140.0, 70.0),
    ] {
        let course = Straight.course(&from, &target, ends, flat());
        let corner = from.max();
        assert!(
            near(course.start().x().get(), corner.x().get())
                && near(course.start().y().get(), corner.y().get())
        );
    }
}

#[test]
fn an_auto_end_looks_at_the_fixed_point_of_the_other_end() {
    let from = bounds(0.0, 0.0, 100.0, 50.0);
    let to = bounds(300.0, 0.0, 100.0, 50.0);
    let ends = Ends {
        from: Anchor::Auto,
        to: Anchor::Fixed(AnchorPoint::TopLeft),
    };
    let course = Straight.course(&from, &to, ends, flat());
    // the line runs from the middle of `from` to the top-left corner of `to`; it leaves `from` on the right side
    assert!(near(course.start().x().get(), 100.0));
    assert!(course.start().y().get() < 25.0);
    assert!(near(course.end().x().get(), 300.0) && near(course.end().y().get(), 0.0));
}

// ---- the curve ----

#[test]
fn the_curve_leaves_the_border_straight_out_and_the_arrow_follows_the_end_tangent() {
    let from = bounds(0.0, 0.0, 100.0, 50.0);
    let to = bounds(300.0, 100.0, 100.0, 50.0);
    let course = Bezier::standard().course(&from, &to, Ends::default(), flat());
    assert!(course.points().len() > 4, "a curve is cut into pieces");
    let (first, second) = (course.points()[0], course.points()[1]);
    // leaves the right side to the right
    assert!(second.x().get() > first.x().get());
    // the heading lies left of the end (it comes in from the left side of `to`)
    assert!(course.heading().x().get() < course.end().x().get());
    // and it is a curve: a point in the middle is off the straight line
    let straight = Straight.course(&from, &to, Ends::default(), flat());
    let mid = course.points()[course.points().len() / 2];
    let line_mid = (
        f64::midpoint(straight.start().x().get(), straight.end().x().get()),
        f64::midpoint(straight.start().y().get(), straight.end().y().get()),
    );
    assert!(
        (mid.x().get() - line_mid.0).hypot(mid.y().get() - line_mid.1) < 5.0,
        "symmetric curve passes near the middle"
    );
    let quarter = course.points()[course.points().len() / 4];
    let on_line = (quarter.y().get() - straight.start().y().get())
        / (straight.end().y().get() - straight.start().y().get())
        - (quarter.x().get() - straight.start().x().get())
            / (straight.end().x().get() - straight.start().x().get());
    assert!(on_line.abs() > 0.02, "the quarter point is off the line");
}

#[test]
fn a_connector_is_found_on_the_curve_not_on_the_straight_line() {
    let owner = Owner::saying(yes);
    let c = Canvas::new(support::view(), owner.clone());
    let _ = c.renew(
        vec![
            (key("a"), place(0.0, 0.0, 100.0, 50.0, 0)),
            (key("b"), place(300.0, 200.0, 100.0, 50.0, 0)),
        ],
        vec![edge("a", "b")],
    );
    let curve = c.course_of(&edge("a", "b")).expect("a course");
    let on_curve = curve.points()[curve.points().len() / 3];
    assert!(matches!(c.found_at(on_curve), Hit::Connector(_)));
    // the middle of the straight line between the middles is off this curve
    let straight = Straight.course(
        &bounds(0.0, 0.0, 100.0, 50.0),
        &bounds(300.0, 200.0, 100.0, 50.0),
        Ends::default(),
        flat(),
    );
    let quarter = straight.points()[0];
    let at_quarter = point(
        quarter.x().get() + (straight.end().x().get() - quarter.x().get()) * 0.25,
        quarter.y().get() + (straight.end().y().get() - quarter.y().get()) * 0.25,
    );
    assert!(
        matches!(c.found_at(at_quarter), Hit::Nothing),
        "the quarter point of the straight line is not on the curve"
    );
}

#[test]
fn the_default_style_is_data_and_a_host_can_hand_another() {
    let styles = EdgeStyles::standard();
    assert_eq!(styles.default_route().style().to_string(), "bezier");
    let names: Vec<String> = styles.names().iter().map(ToString::to_string).collect();
    assert_eq!(names, ["straight", "bezier"]);
    let owner = Owner::saying(yes);
    let c = Canvas::new(support::view(), owner).with_edge_route(std::sync::Arc::new(Straight));
    let _ = c.renew(
        vec![
            (key("a"), place(0.0, 0.0, 100.0, 50.0, 0)),
            (key("b"), place(300.0, 0.0, 100.0, 50.0, 0)),
        ],
        vec![edge("a", "b")],
    );
    assert_eq!(c.course_of(&edge("a", "b")).unwrap().points().len(), 2);
}
