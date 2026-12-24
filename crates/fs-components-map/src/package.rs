//! The package of the map: the widget `map` as a [`ComponentPackage`].
//!
//! Pattern: Abstract Factory – the package is the factory of the view of the widget `map`, as every component package is; the
//! registry never names this crate. Nothing is registered in a global list: a host takes [`package`] and puts it in its registry.

use std::sync::Arc;

use fs_components_core::components::{Component, ComponentPackage, WidgetName};
use fs_components_core::form_view::BlincFormView;
use fs_kernel_types::CheckedName;

use crate::package_view::{MapFormView, WIDGET};
use crate::tile_port::{NoTilePort, TilePort};

/// The package of the widget `map` (Abstract Factory of [`MapFormView`]).
#[derive(Clone)]
pub struct MapPackage {
    widget: WidgetName,
    tiles: Arc<dyn TilePort>,
}

impl std::fmt::Debug for MapPackage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapPackage")
            .field("widget", &self.widget)
            .finish_non_exhaustive()
    }
}

impl MapPackage {
    /// The same package with the tile port of the host (Dependency Injection: where the map asks for its source; [`NoTilePort`]
    /// until the host gives one).
    #[must_use]
    pub fn with_tiles(mut self, tiles: Arc<dyn TilePort>) -> Self {
        self.tiles = tiles;
        self
    }
}

/// The package of the map.
///
/// # Panics
/// Never: the widget name is a fixed, valid word.
#[must_use]
pub fn package() -> MapPackage {
    MapPackage {
        widget: WidgetName::parse(WIDGET).expect("a fixed, valid widget name"),
        tiles: Arc::new(NoTilePort),
    }
}

impl Component for MapPackage {
    fn widget(&self) -> WidgetName {
        self.widget.clone()
    }
}

impl ComponentPackage for MapPackage {
    fn view(&self) -> Box<dyn BlincFormView> {
        Box::new(MapFormView::new(Arc::clone(&self.tiles)))
    }
}
