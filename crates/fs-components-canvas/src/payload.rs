//! What a command carries.
//!
//! Pattern: Value Object – a closed set of the shapes of data a slot can carry; the SLOT is the name, this is the content.
//! The match over it stands in ONE place (`Canvas::tell`).

use fs_components_form::capability::Edge;
use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Bounds, Offset};

use crate::{Ends, Frame, Placement, Stacking, Target};

/// Pattern: Value Object – the content of a [`crate::CanvasCommand`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Payload {
    /// Select exactly these (none = clear the selection).
    Pick(Vec<Target>),
    /// Select every item that lies whole inside the box (a rubber band).
    Within(Bounds),
    /// Move these items by a step.
    Move {
        /// The items.
        items: Vec<ItemKey>,
        /// The step, in world units.
        by: Offset,
    },
    /// Move the far corner of an item by a step.
    Resize {
        /// The item.
        item: ItemKey,
        /// The step, in world units.
        by: Offset,
    },
    /// Bring an item to the front or send it to the back.
    Order {
        /// The item.
        item: ItemKey,
        /// Which way.
        to: Stacking,
    },
    /// Connect two items.
    Connect {
        /// From.
        from: ItemKey,
        /// To.
        to: ItemKey,
        /// Where the two ends are held (`Auto` = the engine picks).
        ends: Ends,
    },
    /// Change a connector (label, arrow end).
    Connector {
        /// The connector.
        edge: Edge,
        /// Where its ends are held.
        ends: Ends,
    },
    /// A new note here (the module creates the value and answers its key).
    Note(Placement),
    /// A new shape drawn with a frame tool (the module creates the value and answers its key).
    Frame(Frame),
    /// Open or offer the menu of a target.
    About(Target),
    /// Move the view by a step in world units.
    Pan(Offset),
}
