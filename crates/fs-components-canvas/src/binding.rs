//! The port to whatever owns the items.
//!
//! Pattern: Strategy (with a Null Object) – the form binding sends the slot to the module's command and answers with `Told`; the
//! canvas knows no command name and no module.

use fs_components_form::capability::Told;
use fs_components_form::state::Reason;

use crate::{CanvasCommand, FrameKindDecl};

/// Pattern: Strategy – what the canvas tells the owner of the items; the owner decides (Yes / No / `NotYet`).
pub trait Binding: Send + Sync {
    /// The command of a slot, for the owner to carry out. `Yes` = done (the canvas shows it), `No` = refused (the canvas
    /// shows the reason and changes nothing), `NotYet` = under way.
    fn send(&self, command: &CanvasCommand) -> Told;

    /// The kinds of frame this owner can make (`rect`, `ellipse`, `line` ...), each with its rule; one frame tool per kind
    /// goes into the toolbox. Default: none.
    fn frame_kinds(&self) -> Vec<FrameKindDecl> {
        Vec::new()
    }
}

/// Pattern: Null Object – nobody owns the items: every order is refused (no say).
pub struct NoBinding;

impl Binding for NoBinding {
    fn send(&self, _command: &CanvasCommand) -> Told {
        Told::No(Reason::no_say())
    }
}
