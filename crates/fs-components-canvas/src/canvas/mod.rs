//! The Canvas model (H-3 slice 3a).
//!
//! Pattern: Facade – declares and re-exports; the state is `state.rs`, the pointer and keys `pointer.rs`, the carrying out of a
//! command `tell.rs`, what lies under a place `finding.rs`, where a place lies on the screen `screen.rs`.

mod direction;
mod finding;
mod pointer;
mod screen;
mod state;
mod tell;

pub use direction::Direction;
pub use state::Canvas;
