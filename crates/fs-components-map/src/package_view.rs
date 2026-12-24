//! The view of the widget `map`: a [`MapSurface`] made from what the host gives (the tile port of the package and the drive of the draw context).
//!
//! Pattern: Port + Null Object consumer – the source comes through the tile port of the package ([`crate::MapPackage::with_tiles`]); with none (`NoTilePort`) the view still draws
//! the markers and says `map.no-source`, never an empty area and never a hidden failure.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_components_app::Surface;
use fs_components_core::{form_view::BlincFormView, form_view::BlincMounted};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, FormView, Mounted, said_or};
use fs_kernel_mf2::{Mf2Texts, Source, language_files};

use crate::tile_port::TilePort;
use crate::{MapData, MapPosition, MapSurface, MapViewLabels, Marker};

/// The widget this package is.
pub(crate) const WIDGET: &str = "map";

/// The key of the notice that says no source is set.
const NO_SOURCE: &str = "map.no-source";

/// The two language files of the package; `map.no-source` is in both (`tests/package.rs`).
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// The channels of a record the map reads: where it is, and the word beside it.
const LONGITUDE: &str = "lon";
const LATITUDE: &str = "lat";
const LABEL: &str = "label";

/// The view of the widget `map` (Abstract Factory product of [`crate::MapPackage`]).
pub(crate) struct MapFormView {
    tiles: Arc<dyn TilePort>,
}

impl MapFormView {
    pub(crate) fn new(tiles: Arc<dyn TilePort>) -> Self {
        Self { tiles }
    }
}

impl FormView for MapFormView {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for MapFormView {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let markers = Arc::new(FormMarkers(Mutex::new(markers_of(&input))));
        let source = self.tiles.source();
        let notice = source.is_none().then(|| {
            let own = Mf2Texts::new(TEXTS, &ctx.locale).plain(NO_SOURCE);
            said_or((ctx.say)(NO_SOURCE), NO_SOURCE, &own)
        });
        let surface = MapSurface::from_source(
            WIDGET,
            MapViewLabels::default(),
            Arc::clone(&markers) as Arc<dyn MapData>,
            source,
            ctx.drive(),
            MapPosition::world(),
        );
        Box::new(MountedMap {
            surface,
            markers,
            notice,
        })
    }
}

/// The markers of the records now; replaced by [`Mounted::refresh`].
struct FormMarkers(Mutex<Vec<Marker>>);

impl MapData for FormMarkers {
    fn markers(&self) -> Vec<Marker> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn picked(&self, _key: &str) {}
}

/// A record with a longitude and a latitude is a marker; one without is left out.
fn markers_of(input: &FormInput) -> Vec<Marker> {
    input
        .rows
        .iter()
        .filter_map(|row| {
            let lon = row.get(LONGITUDE)?.parse().ok()?;
            let lat = row.get(LATITUDE)?.parse().ok()?;
            let mut marker = Marker::new(row.key.clone(), lon, lat);
            marker.label = row.get(LABEL).map(str::to_owned);
            Some(marker)
        })
        .collect()
}

/// The map that stays over a rebuild of the page.
struct MountedMap {
    surface: MapSurface,
    markers: Arc<FormMarkers>,
    /// The sentence "no source is set", when the host gave none.
    notice: Option<String>,
}

impl Mounted for MountedMap {
    fn refresh(&self, input: FormInput) {
        *self
            .markers
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = markers_of(&input);
        self.surface.refresh();
    }
}

impl BlincMounted for MountedMap {
    fn build(&self, width: f32, height: f32) -> Div {
        let mut column = div().flex_col().w(width).h(height);
        if let Some(sentence) = &self.notice {
            column = column.child(text(sentence.clone()));
        }
        column.child(self.surface.build(width, height))
    }
}
