//! The slots of a canvas, from data.
//!
//! Pattern: Registry (data-backed) – the set of command slot names is `data/slots.toml`; this file makes the commands, so no
//! command names a slot that is not in the set.

use fs_components_form::component::CommandSlot;
use fs_components_form::view2d::ViewProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::{CanvasCommand, Payload};
use fs_components_form::view2d::table::{bad, parse};

/// The words of the slots the canvas itself sends from (the shape of the crate; the SET is data).
pub mod slot {
    /// Pick, rubber band.
    pub const SELECT: &str = "select";
    /// Move one item.
    pub const MOVE: &str = "move";
    /// Resize one item.
    pub const RESIZE: &str = "resize";
    /// Front or back.
    pub const ORDER: &str = "order";
    /// Move a multi-selection.
    pub const MOVE_MANY: &str = "move-many";
    /// Connect two items.
    pub const CONNECT: &str = "connect";
    /// Edit a connector.
    pub const CONNECTOR_EDIT: &str = "connector-edit";
    /// A new note.
    pub const NOTE: &str = "note";
    /// A new shape from a frame tool.
    pub const CREATE: &str = "create";
    /// Open an item.
    pub const ACTIVATE: &str = "activate";
    /// The menu of a target.
    pub const MENU: &str = "menu";
    /// The view changed or is asked to.
    pub const VIEW: &str = "view";

    /// Every word above.
    pub(crate) const ALL: [&str; 12] = [
        SELECT,
        MOVE,
        RESIZE,
        ORDER,
        MOVE_MANY,
        CONNECT,
        CONNECTOR_EDIT,
        NOTE,
        CREATE,
        ACTIVATE,
        MENU,
        VIEW,
    ];
}

/// Pattern: Registry – the slots a canvas can send from.
#[derive(Clone, Debug, PartialEq)]
pub struct Slots {
    names: Vec<CommandSlot>,
}

impl Slots {
    /// The default, from `data/slots.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/slots.toml")).expect("data/slots.toml is valid")
    }

    /// The set from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming a word that is not a name or a slot of the shape that the file leaves out.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let list = table
            .get("slots")
            .and_then(|s| s.get("names"))
            .and_then(toml::Value::as_array)
            .ok_or_else(|| bad("slots.names is missing or not a list"))?;
        let mut names = Vec::new();
        for entry in list {
            let word = entry
                .as_str()
                .ok_or_else(|| bad("slots.names holds a non-word"))?;
            names.push(CommandSlot::parse(word).map_err(|e| bad(&format!("slot {word}: {e:?}")))?);
        }
        if let Some(missing) = slot::ALL
            .iter()
            .find(|word| !names.iter().any(|name| name.as_str() == **word))
        {
            return Err(bad(&format!("slots.names leaves out `{missing}`")));
        }
        Ok(Self { names })
    }

    /// Whether `slot` is one of the set.
    #[must_use]
    pub fn has(&self, slot: &CommandSlot) -> bool {
        self.names.contains(slot)
    }

    /// The command for the slot `word` carrying `payload`; `None` for a word that is not in the set.
    #[must_use]
    pub fn command(&self, word: &str, payload: Payload) -> Option<CanvasCommand> {
        let slot = self.names.iter().find(|name| name.as_str() == word)?;
        Some(CanvasCommand::new(slot.clone(), payload))
    }
}
