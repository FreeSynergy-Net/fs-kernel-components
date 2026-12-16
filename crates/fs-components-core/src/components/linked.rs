//! The packages compiled in.
//!
//! Pattern: Strategy (kind of [`ComponentSource`]) – the crates the program links; the composition root names them, once.

use std::sync::Arc;

use super::{ComponentPackage, ComponentSource};

/// Pattern: Strategy – the packages of the crates compiled in. The list is given by the composition root (`fs_components::standard`),
/// never kept here.
pub struct LinkedComponents {
    packages: Vec<Arc<dyn ComponentPackage>>,
}

impl LinkedComponents {
    /// The compiled-in packages.
    #[must_use]
    pub fn new(packages: Vec<Arc<dyn ComponentPackage>>) -> Self {
        Self { packages }
    }
}

impl ComponentSource for LinkedComponents {
    fn packages(&self) -> Vec<Arc<dyn ComponentPackage>> {
        self.packages.clone()
    }
}
