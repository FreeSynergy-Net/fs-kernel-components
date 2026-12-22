//! What the canvas reports to the form side.
//!
//! Pattern: Value Object (Command Message) – a slot word and named arguments, as objects; the wire edge turns the text into
//! objects once. It names no module command: the layout's `[[action]]` rows map the slot to a command in the forms host.

use fs_components_form::component::CommandSlot;
use fs_kernel_types::contract_name::CheckedName;

use crate::{ArgName, CanvasCommand};

/// Pattern: Value Object – the text of one argument as the form action receives it (the consumer parses it into its exact
/// object; the canvas never decides what it means).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgValue(String);

impl ArgValue {
    /// The text, for the wire.
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object – one named argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportArg {
    name: ArgName,
    value: ArgValue,
}

impl ReportArg {
    /// The name.
    #[must_use]
    pub fn name(&self) -> &ArgName {
        &self.name
    }

    /// The value.
    #[must_use]
    pub fn value(&self) -> &ArgValue {
        &self.value
    }
}

/// Pattern: Value Object – "this slot, with these arguments".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotReport {
    slot: CommandSlot,
    arguments: Vec<ReportArg>,
}

impl SlotReport {
    /// The report of a command: its slot and the arguments of its payload.
    ///
    /// # Panics
    /// Never: the argument words are fixed words of this crate, held by a test.
    #[must_use]
    pub fn of(command: &CanvasCommand) -> Self {
        Self::with(command, command.payload().arguments())
    }

    /// The report of a command with arguments the binding built (for example the whole new frame of a moved item).
    ///
    /// # Panics
    /// Never: the argument words are fixed words of this crate, held by a test.
    #[must_use]
    pub(crate) fn with(command: &CanvasCommand, arguments: Vec<(&'static str, String)>) -> Self {
        Self {
            slot: command.slot().clone(),
            arguments: arguments
                .into_iter()
                .map(|(name, value)| ReportArg {
                    name: ArgName::parse(name).expect("a fixed argument word"),
                    value: ArgValue(value),
                })
                .collect(),
        }
    }

    /// The slot word.
    #[must_use]
    pub fn slot(&self) -> &CommandSlot {
        &self.slot
    }

    /// The arguments, in order.
    #[must_use]
    pub fn arguments(&self) -> &[ReportArg] {
        &self.arguments
    }

    /// The first argument named `name`.
    #[must_use]
    pub fn argument(&self, name: &str) -> Option<&ArgValue> {
        self.arguments
            .iter()
            .find(|arg| arg.name.as_str() == name)
            .map(ReportArg::value)
    }
}
