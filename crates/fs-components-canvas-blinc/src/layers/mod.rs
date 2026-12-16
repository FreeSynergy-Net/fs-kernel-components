//! The layers of a canvas, bottom to top.
//!
//! Pattern: Facade – declares the layers; each is a pure function from the model, the style and the strokes to an element.

mod backdrop;
mod cards;
mod lines;
mod links;
mod overlay;
mod toolbar;

pub(crate) use backdrop::backdrop;
pub(crate) use cards::{Ways, cards};
pub(crate) use links::{drawn, links};
pub(crate) use overlay::overlay;
pub(crate) use toolbar::toolbar;
