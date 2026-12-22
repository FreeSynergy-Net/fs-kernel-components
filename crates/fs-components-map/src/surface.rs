//! The map as a screen of the window shell: position, markers and tiles kept outside the element.
//!
//! Pattern: Strategy consumer + Observer — the caller gives two traits ([`MapData`]: the markers and what happens when one
//! is chosen; `fs_tiles::TileSource`: the vector tiles) and a host `Drive` that runs the futures that ask for tiles (a few at once, with
//! time limits: see `loader`; the draw never waits), decoded once and kept; when one arrives the view draws again
//! (`Live`, the observer of the widgets). Pan and zoom change the kept position and draw again.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_app::{Element, Surface};
use fs_components_core::drive::Drive;
use fs_components_widgets::live::Live;
use fs_tiles::TileSource;

use crate::fetch::zoom_range;
#[allow(deprecated)]
use crate::legacy::TileBytes;
use crate::legacy::{BytesSource, InlineDrive};
use crate::limits::Limits;
use crate::loader::Loader;
use crate::model::Marker;
use crate::position::MapPosition;
use crate::stopwatch::{Stopwatch, SystemStopwatch};
use crate::tiles::needed_tiles;
use crate::widget::{MapView, MapViewLabels};

/// What the map shows besides tiles.
pub trait MapData: Send + Sync {
    /// The markers now; asked at every draw, so it must be quick.
    fn markers(&self) -> Vec<Marker>;
    /// A marker was chosen (by its key).
    fn picked(&self, key: &str);
}

/// The map as a [`Surface`]; cheap to clone, every clone is the same map.
#[derive(Clone)]
pub struct MapSurface(Arc<Inner>);

struct Inner {
    name: String,
    labels: MapViewLabels,
    data: Arc<dyn MapData>,
    tiles: Option<Arc<dyn TileSource>>,
    drive: Arc<dyn Drive>,
    limits: Limits,
    watch: Arc<dyn Stopwatch>,
    position: Mutex<MapPosition>,
    loader: Loader,
    live: Live,
}

impl Inner {
    fn rebuild_loader(&mut self) {
        self.loader = Loader::new(
            self.limits,
            self.live,
            Arc::clone(&self.drive),
            Arc::clone(&self.watch),
        );
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl MapSurface {
    /// A map named `name` (element ids begin with it), starting at `start`, with tiles from `tiles` (if it has any).
    /// The futures that ask for tiles are run by `drive`; the map never blocks and starts no thread of its own.
    pub fn from_source(
        name: impl Into<String>,
        labels: MapViewLabels,
        data: Arc<dyn MapData>,
        tiles: Option<Arc<dyn TileSource>>,
        drive: Arc<dyn Drive>,
        start: MapPosition,
    ) -> Self {
        let live = Live::new();
        let limits = Limits::default();
        let watch: Arc<dyn Stopwatch> = Arc::new(SystemStopwatch::start());
        Self(Arc::new(Inner {
            name: name.into(),
            labels,
            data,
            tiles,
            loader: Loader::new(limits, live, Arc::clone(&drive), Arc::clone(&watch)),
            drive,
            limits,
            watch,
            position: Mutex::new(start),
            live,
        }))
    }

    /// A map over the old tile trait.
    #[deprecated(
        since = "0.14.0",
        note = "use MapSurface::from_source with an fs_tiles::TileSource and a Drive"
    )]
    #[allow(deprecated)]
    pub fn new(
        name: impl Into<String>,
        labels: MapViewLabels,
        data: Arc<dyn MapData>,
        tiles: Option<Arc<dyn TileBytes>>,
        start: MapPosition,
    ) -> Self {
        let tiles = tiles.map(|t| Arc::new(BytesSource::new(t)) as Arc<dyn TileSource>);
        Self::from_source(name, labels, data, tiles, Arc::new(InlineDrive), start)
    }

    /// The same map with other time and size limits for loading tiles (call it first, before the map is cloned).
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.0) {
            inner.limits = limits;
            inner.rebuild_loader();
        }
        self
    }

    /// The same map with another clock for its time limits (call it first, before the map is cloned).
    #[must_use]
    pub fn with_stopwatch(mut self, watch: Arc<dyn Stopwatch>) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.0) {
            inner.watch = watch;
            inner.rebuild_loader();
        }
        self
    }

    /// Where the map looks now.
    #[must_use]
    pub fn position(&self) -> MapPosition {
        *lock(&self.0.position)
    }

    /// Look somewhere else and draw again.
    pub fn go_to(&self, position: MapPosition) {
        *lock(&self.0.position) = position;
        self.0.live.refresh_now();
    }

    /// Draw again (the markers changed).
    pub fn refresh(&self) {
        self.0.live.refresh_now();
    }

    /// The source does not answer: so many fetches hang that no tile can be asked for until one comes back. The
    /// map has no words of its own; a program shows "the source does not answer" while this is true.
    #[must_use]
    pub fn source_stalled(&self) -> bool {
        self.0.loader.stalled()
    }

    /// How many fetches hold a place now.
    #[must_use]
    pub fn tiles_loading(&self) -> usize {
        self.0.loader.loading()
    }

    /// How many tiles are decoded and kept.
    #[must_use]
    pub fn tiles_kept(&self) -> usize {
        self.0.loader.ready()
    }

    /// How many requests are alive now, the ones that gave up their place and have not come back included (never above
    /// [`Limits::tiles_in_flight`]).
    #[must_use]
    pub fn tiles_in_flight(&self) -> usize {
        self.0.loader.in_flight()
    }

    /// How many bytes the kept tiles take in memory (an estimate, bounded by [`crate::Limits::most_bytes`]).
    #[must_use]
    pub fn tiles_kept_bytes(&self) -> usize {
        self.0.loader.ready_bytes()
    }

    fn view(&self, width: f32, height: f32) -> impl Element + use<> {
        let position = self.position();
        let mut shown = Vec::new();
        if let Some(source) = &self.0.tiles {
            let (low, high) = zoom_range(&**source, self.0.limits);
            let needed =
                needed_tiles(position, f64::from(width), f64::from(height), low, high).tiles;
            // What is no longer needed gives up its place, before the places are handed out again.
            self.0
                .loader
                .retarget(&needed.iter().map(|n| n.id).collect::<Vec<_>>());
            for needed in needed {
                if let Some(t) = self.0.loader.get(source, needed.id) {
                    shown.push((needed, t));
                }
            }
        }
        let (on_move, on_pick) = (self.clone(), Arc::clone(&self.0.data));
        let attribution = self
            .0
            .tiles
            .as_ref()
            .and_then(|t| t.terms().attribution().map(ToString::to_string));
        MapView::new(self.0.name.clone(), position, self.0.labels.clone())
            .tiles(shown)
            .attribution(attribution)
            .markers(self.0.data.markers())
            .on_change(Arc::new(move |p| on_move.go_to(p)))
            .on_pick(Arc::new(move |k| on_pick.picked(k)))
            .build(width, height)
    }
}

impl Surface for MapSurface {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        let me = self.clone();
        Box::new(self.0.live.region("map", move || me.view(width, height)))
    }

    fn styles(&self) -> String {
        crate::STYLES.to_owned()
    }
}
