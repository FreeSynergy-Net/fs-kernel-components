//! The registry of components.
//!
//! Pattern: Registry – widget -> package, built on the one registry type (`fs_kernel_registry::Registry`); filled only through
//! [`ComponentSource`]s; a duplicate is refused, an unknown widget is `None` (Null Object), never another package.

use std::collections::BTreeSet;

use fs_kernel_registry::{Keyed, Registry};
use fs_kernel_types::CheckedName;

use super::{Component, ComponentRefused, ComponentSource, WidgetName};

/// One registered package under its widget (the registry type keys by `&str`).
struct Entry<P> {
    widget: WidgetName,
    package: P,
}

impl<P> Keyed for Entry<P> {
    fn key(&self) -> &str {
        self.widget.as_str()
    }
}

/// Pattern: Registry – which package draws which widget.
pub struct ComponentRegistry<P> {
    entries: Registry<Entry<P>>,
}

impl<P> Default for ComponentRegistry<P> {
    fn default() -> Self {
        Self {
            entries: Registry::new(),
        }
    }
}

impl<P: Component> ComponentRegistry<P> {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A registry filled by `sources`, in order.
    ///
    /// # Errors
    /// [`ComponentRefused`] of the first source that brings a package the registry refuses.
    pub fn from_sources(sources: &[&dyn ComponentSource<P>]) -> Result<Self, ComponentRefused> {
        let mut registry = Self::new();
        for source in sources {
            registry.fill(*source)?;
        }
        Ok(registry)
    }

    /// Take the packages of `source`: all of them or, when one is refused, none of them.
    ///
    /// # Errors
    /// [`ComponentRefused::Taken`]: a widget is already registered (or the source names it twice).
    pub fn fill(&mut self, source: &dyn ComponentSource<P>) -> Result<&mut Self, ComponentRefused> {
        let mut staged = Vec::new();
        let mut seen = BTreeSet::new();
        for package in source.packages() {
            let widget = package.widget();
            if self.entries.get(widget.as_str()).is_some() || !seen.insert(widget.clone()) {
                return Err(ComponentRefused::Taken(widget));
            }
            staged.push(Entry { widget, package });
        }
        for entry in staged {
            let widget = entry.widget.clone();
            self.entries
                .insert(Box::new(entry))
                .map_err(|_| ComponentRefused::Taken(widget))?;
        }
        Ok(self)
    }

    /// The package that draws `widget`; `None` = no component brings one (the host says so, it never takes another package).
    #[must_use]
    pub fn package_of(&self, widget: &WidgetName) -> Option<&P> {
        self.entries.get(widget.as_str()).map(|e| &e.package)
    }

    /// Every widget that has a component, in name order.
    pub fn widgets(&self) -> impl Iterator<Item = &WidgetName> {
        self.entries.iter().map(|e| &e.widget)
    }

    /// Every package, in widget order.
    pub fn packages(&self) -> impl Iterator<Item = &P> {
        self.entries.iter().map(|e| &e.package)
    }

    /// How many components.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
