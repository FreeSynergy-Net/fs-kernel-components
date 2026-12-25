//! One button of the row.
//!
//! Pattern: Value Object - a word, its label, its icon, and whether it can be pressed or why not.

use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::{CommandWord, WorkflowName};
use fs_kernel_words::Common;

use fs_kernel_types::IconName;

/// Can the button be pressed?
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ButtonState {
    /// Yes: a press starts this workflow.
    Free(WorkflowName),
    /// No, shown disabled; the name of the text object that says why.
    Disabled(ObjectName),
}

/// One button.
#[derive(Clone, Debug)]
pub struct ActionButton {
    word: CommandWord,
    label: Common,
    icon: IconName,
    state: ButtonState,
}

impl ActionButton {
    pub(crate) fn new(
        word: CommandWord,
        label: Common,
        icon: IconName,
        state: ButtonState,
    ) -> Self {
        Self {
            word,
            label,
            icon,
            state,
        }
    }

    /// The word; the key of the button.
    #[must_use]
    pub fn word(&self) -> &CommandWord {
        &self.word
    }

    /// The label, a shared text.
    #[must_use]
    pub fn label(&self) -> &Common {
        &self.label
    }

    /// The icon, by name.
    #[must_use]
    pub fn icon(&self) -> &IconName {
        &self.icon
    }

    /// Free or locked, with the workflow or the reason.
    #[must_use]
    pub fn state(&self) -> &ButtonState {
        &self.state
    }

    /// The reason as a text reference, when the button is locked.
    #[must_use]
    pub fn reason(&self) -> Option<Common> {
        match &self.state {
            ButtonState::Disabled(reason) => Some(Common::new(reason.clone())),
            ButtonState::Free(_) => None,
        }
    }

    /// Is it disabled with a reason (drawn, but a press does nothing)?
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        matches!(self.state, ButtonState::Disabled(_))
    }
}
