//! A window and a picture of the canvas.
//!
//! Pattern: Facade – the window (`window.rs`) and the picture without a window (`picture.rs`) over one `CanvasWidget`.

mod error;
mod picture;
mod window;

pub use error::ShellError;
pub use picture::{Picture, Step, snapshot};
pub use window::{Options, launch};
