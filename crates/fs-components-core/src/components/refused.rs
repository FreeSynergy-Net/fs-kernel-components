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
    /// The package names one widget and its view another: one of the two is wrong.
    Mismatch {
        /// What the package says.
        package: WidgetName,
        /// What its view says (as the view wrote it: it may not even be a name).
        view: String,
    },
}

impl fmt::Display for ComponentRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taken(widget) => write!(f, "component-widget-taken: {widget}"),
            Self::Mismatch { package, view } => {
                write!(
                    f,
                    "component-widget-mismatch: package {package}, view {view}"
                )
            }
        }
    }
}

impl std::error::Error for ComponentRefused {}
