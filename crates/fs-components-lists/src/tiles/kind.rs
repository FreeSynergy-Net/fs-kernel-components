//! The trait of the tiles kind.
//!
//! Pattern: Composite (widget kind) – see [`Tiles`].

use fs_components_core::flat::FlatCtx;
use fs_components_form::capability::Told;
use fs_components_form::focus_shape::{Columns, FocusShape};

use crate::list::{List, MountedList};

/// Pattern: Composite (widget kind) – a list whose items stand in rows of tiles: it extends [`List`] and adds the 2D focus (up
/// and down move by a row). The tiles are drawn by the list, never by the kind.
pub trait Tiles: List {
    /// Mount; the handle IS a mounted list plus the focus of its tiles.
    fn mount_tiles(&self, model: Self::Model, ctx: FlatCtx) -> Box<dyn MountedTiles<Self::Model>>;
}

/// Pattern: Template Method (instance) – mounted tiles: a mounted list whose keyboard moves over rows of tiles and parks its aim.
pub trait MountedTiles<M>: MountedList<M> {
    /// The 2D focus of the tiles.
    fn focus(&self) -> &FocusShape;

    /// Tell how many tiles stand in a row (the room decides, the host tells).
    fn arrange(&self, columns: Columns) -> Told {
        self.focus().arrange(columns)
    }
}
