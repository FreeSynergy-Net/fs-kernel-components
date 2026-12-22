//! The straight connector.
//!
//! Pattern: Strategy (a kind of `EdgeRoute`) – a line from the border of one item to the border of the other.

use fs_components_form::view2d::{Bounds, Span};
use fs_kernel_types::contract_name::CheckedName;

use super::EdgeRoute;
use super::ends::{point, reach};
use crate::{Course, EdgeStyle, Ends};

/// The style `straight`.
pub struct Straight;

impl EdgeRoute for Straight {
    fn style(&self) -> EdgeStyle {
        EdgeStyle::parse("straight").expect("a fixed word")
    }

    fn course(&self, from: &Bounds, to: &Bounds, ends: Ends, _flatness: Span) -> Course {
        let r = reach(from, to, ends);
        Course::new(vec![point(r.start.at), point(r.end.at)], point(r.start.at))
    }
}
