//! `fs-components-canvas`: the model of a Canvas (H-3 slice 3a). Its own code uses no toolkit; the dependency tree reaches Blinc
//! through `fs-components-form` -> `fs-components-styles` until the std-only theme contract is split out (card, C3).
//!
//! Items with a placement, links between them, a selection over items and connectors, a viewport, a projection and a
//! backdrop (all told, never asked), and the tools (`select`, `connector`, `note`, and one frame tool per kind the owner declares) that answer pointer events in world
//! coordinates with commands naming a SLOT. The form binding maps a slot to a command; the canvas never names a board command
//! and never draws (the Blinc adapter is slice 3b).
//!
//! Pattern: Facade over a State object – this file only declares modules; each module names its own pattern.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod binding;
mod canvas;
mod chosen;
mod command;
mod frame;
mod frame_decl;
mod frame_rule;
mod hit;
mod items;
mod limits;
mod lock;
mod names;
mod payload;
mod placement;
mod slots;
mod stacking;
mod target;
pub mod tool;

pub use binding::{Binding, NoBinding};
pub use canvas::{Canvas, Direction};
pub use chosen::Chosen;
pub use command::CanvasCommand;
pub use frame::{Frame, frame_arg};
pub use frame_decl::FrameKindDecl;
pub use frame_rule::FrameRule;
pub use hit::Hit;
pub use items::Items;
pub use limits::CanvasLimits;
pub use names::{FrameKind, IconName, ToolName};
pub use payload::Payload;
pub use placement::{Layer, Placement};
pub use slots::{Slots, slot};
pub use stacking::Stacking;
pub use target::Target;
