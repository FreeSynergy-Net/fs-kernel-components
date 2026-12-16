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

mod anchor;
mod anchored;
mod binding;
mod canvas;
mod channels;
mod chosen;
mod class;
mod command;
mod course;
mod fit;
mod form_binding;
mod frame;
mod frame_decl;
mod frame_rule;
mod hit;
mod items;
mod limits;
mod lock;
mod names;
mod painter;
mod payload;
mod payload_wire;
mod placement;
mod reading;
mod report;
mod route;
mod shared_reading;
mod slot_sender;
mod slots;
mod stack_order;
mod stacking;
mod target;
pub mod tool;

pub use anchor::{Anchor, AnchorPoint, AnchorRules, Ends};
pub use anchored::Anchored;
pub use binding::{Binding, NoBinding};
pub use canvas::{Canvas, Direction};
pub use channels::ChannelWords;
pub use chosen::Chosen;
pub use class::Class;
pub use command::CanvasCommand;
pub use course::Course;
pub use fit::{FitRules, Measure, Overflow, TextRole, TextSize};
pub use form_binding::CanvasFormBinding;
pub use frame::{Frame, frame_arg};
pub use frame_decl::FrameKindDecl;
pub use frame_rule::FrameRule;
pub use hit::Hit;
pub use items::{Items, Stacked};
pub use limits::CanvasLimits;
pub use names::{ArgName, EdgeStyle, FrameKind, IconName, ToolName};
pub use painter::CanvasPainter;
pub use payload::Payload;
pub use payload_wire::payload_arg;
pub use placement::{Layer, Placement};
pub use reading::{FormItem, FormReading};
pub use report::{ArgValue, ReportArg, SlotReport};
pub use route::{Bezier, EdgeRoute, EdgeStyles, Straight};
pub use shared_reading::SharedReading;
pub use slot_sender::{NoSender, SlotSender};
pub use slots::{Slots, slot};
pub use stack_order::{Band, StackOrder};
pub use stacking::Stacking;
pub use target::Target;
