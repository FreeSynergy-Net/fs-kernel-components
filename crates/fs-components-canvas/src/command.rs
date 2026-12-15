//! An order of the canvas.
//!
//! Pattern: Command (value object) – it names the SLOT (never a board command name) and carries its data; whoever receives
//! it decides. A slot can only be one of the set in `data/slots.toml`: [`crate::Slots`] makes every command.

use fs_components_form::component::CommandSlot;

use crate::Payload;

/// Pattern: Command – "this slot, with this".
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasCommand {
    slot: CommandSlot,
    payload: Payload,
}

impl CanvasCommand {
    /// Only [`crate::Slots`] makes commands, so the slot is always one of the set.
    pub(crate) fn new(slot: CommandSlot, payload: Payload) -> Self {
        Self { slot, payload }
    }

    /// The slot it is sent from.
    #[must_use]
    pub fn slot(&self) -> &CommandSlot {
        &self.slot
    }

    /// What it carries.
    #[must_use]
    pub fn payload(&self) -> &Payload {
        &self.payload
    }
}
