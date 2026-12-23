//! What a widget does with an action word, and the port an object action goes out through.
//!
//! Pattern: Command (receiver) + Port with a Null Object – [`Acts`] is the receiver of the UI-local words; [`ObjectActions`] is the
//! port through which a word of the family `object-action` starts the BOUND WORKFLOW (the host wires it to the same `ActionBar` and
//! starter the button uses), so a key can never skip what the button does (the confirm step of `object.delete.*` included).

use crate::key::Handled;
use fs_kernel_types::contract_name::CommandWord;

/// A widget that acts on the navigation words of its kind.
pub trait Acts {
    /// Act on `word`; say whether it was used. The default answers No: a widget handles only the words it names.
    fn act(&mut self, word: CommandWord) -> Handled {
        let _ = word;
        false
    }
}

/// Starts the workflow bound to an object-action word (the row of buttons of the same object is the usual implementor).
pub trait ObjectActions: Send + Sync {
    /// Start the workflow bound to `word`; say whether one was started (a word that is not offered, or locked, starts nothing).
    fn start(&self, word: &CommandWord) -> Handled {
        let _ = word;
        false
    }
}

/// Pattern: Null Object – no object behind the keys: an object-action word starts nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoObjectActions;

impl ObjectActions for NoObjectActions {}
