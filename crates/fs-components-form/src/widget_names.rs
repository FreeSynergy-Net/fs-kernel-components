//! The names of widgets that a host must know without drawing them.
//!
//! Pattern: none — plain constants; the drawing crate of a widget reads its name from here, so a crate that only asks "is this
//! block that widget?" does not depend on the drawing crate.

/// The widget of the block `select`.
pub const SELECT: &str = "Select";
