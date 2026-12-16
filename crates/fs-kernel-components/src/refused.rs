//! Why the registry did not take a package.
//!
//! Pattern: Value Object – the typed refusal; nothing was registered when it is given.

use std::fmt;

use super::WidgetName;

/// Pattern: Value Object – why a package was refused. The registry is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComponentRefused {
    /// A second package for the same widget (never last-wins, never shadowing).
    Taken(WidgetName),
}

impl fmt::Display for ComponentRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taken(widget) => write!(f, "component-widget-taken: {widget}"),
        }
    }
}

impl std::error::Error for ComponentRefused {}
