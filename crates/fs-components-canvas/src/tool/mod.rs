//! The tools of a canvas (`UsesTools`): select, connector, note, frame (one per declared kind).
//!
//! Pattern: Strategy – the trait [`Tool`], one object per kind, a [`Toolbox`] holding them; a new tool (rect, ellipse, path,
//! text) is a new object and nothing existing changes. A tool gets pointer events in WORLD coordinates and answers with
//! commands naming a slot; it holds no item data and never changes an item itself.

mod connector;
mod context;
mod frame;
mod frame_identity;
mod gesture;
mod identity;
mod note;
mod overlay;
mod pointer;
mod port;
mod select;
mod toolbox;

pub use connector::ConnectorTool;
pub use context::ToolContext;
pub use frame::FrameTool;
pub use identity::ToolIdentity;
pub use note::NoteTool;
pub use overlay::Overlay;
pub use pointer::{Button, Phase, Pointer};
pub use port::Tool;
pub use select::SelectTool;
pub use toolbox::Toolbox;
