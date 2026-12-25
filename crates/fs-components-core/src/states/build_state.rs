//! `BuildState`: the one way a state model of `fs-components-form` (empty, partial) becomes an element.
//!
//! Pattern: Adapter (extension trait). The models of `fs-components-form` hold the data and name no toolkit type; this trait is
//! the drawing over them, one implementation per model, so a caller writes `notice.build()` for either.

use blinc_layout::div::Div;

/// A state model that can draw itself as a block of this toolkit.
pub trait BuildState {
    /// The element.
    fn build(&self) -> Div;
}
