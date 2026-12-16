//! The registry of components.
//!
//! Pattern: Registry – widget -> package and view, built on the one registry type (`fs_kernel_registry::Registry`); filled only
//! through [`ComponentSource`]s; a duplicate is refused, a missing view is `None` (Null Object), never another view.

use std::collections::BTreeSet;
use std::sync::Arc;

use fs_kernel_registry::{Keyed, Registry};
use fs_types::CheckedName;

use crate::form_view::BlincFormView;

use super::{ComponentPackage, ComponentRefused, ComponentSource, WidgetName};

/// One registered component: its widget, its package and the view the package made.
struct Entry {
    widget: WidgetName,
    package: Arc<dyn ComponentPackage>,
    view: Box<dyn BlincFormView>,
}

impl Keyed for Entry {
    fn key(&self) -> &str {
        self.widget.as_str()
    }
}

/// Pattern: Registry – which component draws which widget.
#[derive(Default)]
pub struct ComponentRegistry {
    entries: Registry<Entry>,
}

impl ComponentRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A registry filled by `sources`, in order.
    ///
    /// # Errors
    /// [`ComponentRefused`] of the first source that brings a package the registry refuses.
    pub fn from_sources(sources: &[&dyn ComponentSource]) -> Result<Self, ComponentRefused> {
        let mut registry = Self::new();
        for source in sources {
            registry.fill(*source)?;
        }
        Ok(registry)
    }

    /// Take the packages of `source`: all of them or, when one is refused, none of them.
    ///
    /// # Errors
    /// [`ComponentRefused::Taken`]: a widget is already registered (or the source names it twice);
    /// [`ComponentRefused::Mismatch`]: a package and its view name different widgets.
    pub fn fill(&mut self, source: &dyn ComponentSource) -> Result<&mut Self, ComponentRefused> {
        let mut staged = Vec::new();
        let mut seen = BTreeSet::new();
        for package in source.packages() {
            let widget = package.widget();
            let view = package.view();
            if view.widget() != widget.as_str() {
                return Err(ComponentRefused::Mismatch {
                    package: widget,
                    view: view.widget().to_owned(),
                });
            }
            if self.entries.get(widget.as_str()).is_some() || !seen.insert(widget.clone()) {
                return Err(ComponentRefused::Taken(widget));
            }
            staged.push(Entry {
                widget,
                package,
                view,
            });
        }
        for entry in staged {
            let widget = entry.widget.clone();
            self.entries
                .insert(Box::new(entry))
                .map_err(|_| ComponentRefused::Taken(widget))?;
        }
        Ok(self)
    }

    /// The view that draws `widget`; `None` = no component brings one (the host says so, it never takes another view).
    #[must_use]
    pub fn view_of(&self, widget: &WidgetName) -> Option<&dyn BlincFormView> {
        self.entries.get(widget.as_str()).map(|e| &*e.view)
    }

    /// The package of `widget`.
    #[must_use]
    pub fn package_of(&self, widget: &WidgetName) -> Option<&dyn ComponentPackage> {
        self.entries.get(widget.as_str()).map(|e| &*e.package)
    }

    /// Every widget that has a component, in name order.
    pub fn widgets(&self) -> impl Iterator<Item = &WidgetName> {
        self.entries.iter().map(|e| &e.widget)
    }

    /// Every package, in widget order.
    pub fn packages(&self) -> impl Iterator<Item = &dyn ComponentPackage> {
        self.entries.iter().map(|e| &*e.package)
    }

    /// Every view, in widget order.
    pub fn views(&self) -> impl Iterator<Item = &dyn BlincFormView> {
        self.entries.iter().map(|e| &*e.view)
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
