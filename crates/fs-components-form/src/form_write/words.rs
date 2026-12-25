//! The words of the command slots and channels: triggers, channels, argument names.
//!
//! Pattern: Value Object – the one list of the contract words.

/// The trigger words: the names of the command slots (`kind = "command"`) of the blocks, one list for the contract and the host.
pub mod trigger {
    pub use fs_components_contract::TriggerWord;
    use fs_components_contract::{TriggerWords, trigger_words};

    /// A click without a carry, Enter or Space.
    pub const ACTIVATE: &str = "activate";
    /// The context menu: right click, Shift+F10, menu key.
    pub const MENU: &str = "menu";
    /// An entry put at a place, by pointer or by keys.
    pub const DROP: &str = "drop";
    /// A new entry right here (column foot, empty calendar cell).
    pub const QUICK_ADD: &str = "quick-add";
    /// A new record from a choice list (the offer "New ..." of a `select`, also when it is empty).
    pub const CREATE: &str = "create";
    /// A double click on a row, or the key of `open` (Ctrl+Enter): open the record (edit it). Enter and a single click stay
    /// `activate`.
    pub const OPEN: &str = "open";
    /// Select an item or connector (canvas).
    pub const SELECT: &str = "select";
    /// Move one item (canvas).
    pub const MOVE: &str = "move";
    /// Move several chosen items at once (canvas).
    pub const MOVE_MANY: &str = "move-many";
    /// Resize an item (canvas).
    pub const RESIZE: &str = "resize";
    /// Change the stacking order of an item (canvas).
    pub const ORDER: &str = "order";
    /// Draw a connector between two items (canvas).
    pub const CONNECT: &str = "connect";
    /// Change or remove a connector (canvas).
    pub const CONNECTOR_EDIT: &str = "connector-edit";
    /// Put a note on the canvas.
    pub const NOTE: &str = "note";
    /// Change the view (pan, zoom, fit).
    pub const VIEW: &str = "view";
    /// Sort by a column (a press on a head: the column and the state of the cycle `none`, `ascending`, `descending`); the source sorts.
    pub const SORT: &str = "sort";
    /// Answer a message (the thread of messages): the record is the message answered.
    pub const REPLY: &str = "reply";
    /// React to a message (the thread of messages): the record is the message reacted to.
    pub const REACT: &str = "react";
    /// Send a message again that did not arrive: the record is that message.
    pub const RETRY: &str = "retry";
    /// Edit one value in place (a cell of a table or grid, slot `cell-edit`): the record, the field and the new value.
    pub const EDIT: &str = "edit";

    /// Every trigger word, each once, in kebab case: the data file `contract/triggers.toml`, read once. The constants above name
    /// words of it; a test holds each of them in the file.
    #[must_use]
    pub fn all() -> &'static TriggerWords {
        trigger_words()
    }
}

/// The channel words a base state struct sends on ([`FormWrite::send`](super::FormWrite::send)).
pub mod channel {
    /// A value was changed.
    pub const CHANGE: &str = "change";
}

/// The argument words of the command slots, as the contract's `args` write them, and of the channel [`channel::CHANGE`].
pub mod arg {
    /// The column (group) an entry goes into.
    pub const COLUMN: &str = "column";
    /// The lane (second grouping) an entry goes into.
    pub const LANE: &str = "lane";
    /// The entry it goes before.
    pub const BEFORE: &str = "before";
    /// The changed value as a whole (a changed part goes by the name of the part).
    pub const VALUE: &str = "value";
    /// The sort state a column goes to (`none`, `ascending`, `descending`).
    pub const STATE: &str = "state";
}
