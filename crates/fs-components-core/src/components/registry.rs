//! The registry of Blinc components.
//!
//! Pattern: Registry – the registry of the std-only standard, over the package that makes a Blinc view.

use std::sync::Arc;

use super::{ComponentPackage, StyleSheet, WidgetName, WordKey};

/// Pattern: Registry – widget -> package, packages shared (`Arc`) so a source can hand out its list again.
pub type ComponentRegistry = fs_kernel_components::ComponentRegistry<Arc<dyn ComponentPackage>>;

/// Pattern: Strategy – a source of Blinc packages.
pub type PackageSource = dyn fs_kernel_components::ComponentSource<Arc<dyn ComponentPackage>>;

/// Pattern: Extension trait – what forms ask the registry about the sheets and words of its packages (the registry type itself
/// lives in the std-only crate and knows no sheet).
///
/// CSS order is the cascade: a package sheet must not depend on its place among the sheets, so its selectors are scoped by its widget.
pub trait PackageAssets {
    /// The sheets of the packages of these widgets, each once, in the order of the registry (widget name order); a widget with no
    /// package or a package with no sheet adds nothing.
    fn sheets_of(&self, widgets: &[WidgetName]) -> Vec<&StyleSheet>;

    /// The word keys of every registered package, each once, in the order of the registry.
    fn word_keys(&self) -> Vec<&WordKey>;
}

impl PackageAssets for ComponentRegistry {
    fn sheets_of(&self, widgets: &[WidgetName]) -> Vec<&StyleSheet> {
        let mut out: Vec<&StyleSheet> = Vec::new();
        for package in self.packages().filter(|p| widgets.contains(&p.widget())) {
            if let Some(sheet) = package.sheet() {
                if !out.contains(&sheet) {
                    out.push(sheet);
                }
            }
        }
        out
    }

    fn word_keys(&self) -> Vec<&WordKey> {
        let mut out: Vec<&WordKey> = Vec::new();
        for key in self.packages().flat_map(|p| p.words()) {
            if !out.contains(&key) {
                out.push(key);
            }
        }
        out
    }
}
