//! The conformance kit of the component registry: what every source must keep.
//!
//! Pattern: Specification – one check, run by the test of every source (like the kits of the other standards).

use fs_types::CheckedName;

use super::{ComponentRefused, ComponentRegistry, ComponentSource, WidgetName};

/// Pattern: Value Object – one broken rule of the kit.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComponentFault {
    /// The source was refused although it fills an empty registry.
    Refused(ComponentRefused),
    /// A package was registered but `view_of` does not find its widget.
    NotFound(WidgetName),
    /// A second source bringing the same widget was taken (last-wins or shadowing).
    DuplicateTaken(WidgetName),
    /// A widget nobody brought has a view.
    UnknownHasView,
}

/// Runs the rules over `source`: it fills an empty registry, every widget is found, a second fill of the same source is refused
/// (two sources, one widget), and a widget nobody brought has no view. Empty answer = green.
#[must_use]
pub fn check_component_registry(source: &dyn ComponentSource) -> Vec<ComponentFault> {
    let mut faults = Vec::new();
    let mut registry = ComponentRegistry::new();
    if let Err(refused) = registry.fill(source) {
        faults.push(ComponentFault::Refused(refused));
        return faults;
    }
    for package in source.packages() {
        let widget = package.widget();
        if registry.view_of(&widget).is_none() || registry.package_of(&widget).is_none() {
            faults.push(ComponentFault::NotFound(widget));
        }
    }
    let before = registry.len();
    if let Some(first) = source.packages().first() {
        let again = registry.fill(source).err();
        if !matches!(again, Some(ComponentRefused::Taken(_))) || registry.len() != before {
            faults.push(ComponentFault::DuplicateTaken(first.widget()));
        }
    }
    if let Ok(unknown) = WidgetName::parse("Kit-no-such-widget")
        && registry.view_of(&unknown).is_some()
    {
        faults.push(ComponentFault::UnknownHasView);
    }
    faults
}
