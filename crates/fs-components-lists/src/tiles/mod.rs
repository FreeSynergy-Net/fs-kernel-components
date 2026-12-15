//! The tiles as a kind of the list (H-2, package W7): the trait `Tiles`, its entry and the 2D focus of its tiles.
//!
//! Pattern: Facade – declares and re-exports. There is no older tiles view in this crate (the old `tile-grid` view lives in
//! `fs-components-widgets` and stays there: Strangler Fig); the 2D rule of the keyboard is [`FocusShape`](fs_components_form::focus_shape::FocusShape),
//! which the grid will share.

mod component;
mod kind;
mod mounted;

pub use component::TilesComponent;
pub use kind::{MountedTiles, Tiles};
