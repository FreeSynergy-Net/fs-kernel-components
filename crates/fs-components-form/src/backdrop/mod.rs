//! The background layer of a canvas: nothing, a grid, a picture (H-3, slice 2).
//!
//! Pattern: Strategy – the port [`Backdrop`] with the kinds [`NoBackdrop`], [`Grid`], [`PictureBackdrop`]; a new kind (a map's
//! tile source, later) is a new object. A backdrop only PLANS what lies behind the items, in pixels ([`Drawn`]); the host
//! draws it with the colours and the picture of its theme, so no drawing and no icon is here.

mod drawn;
mod grid;
mod name;
mod none;
mod picture;
mod port;

pub use drawn::{Drawn, Line, Placed};
pub use grid::Grid;
pub use name::{BackdropName, PictureName};
pub use none::NoBackdrop;
pub use picture::PictureBackdrop;
pub use port::Backdrop;
