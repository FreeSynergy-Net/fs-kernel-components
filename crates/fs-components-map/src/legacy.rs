//! The old tile trait, kept for one release over the new one.
//!
//! Pattern: Adapter (deprecated) – [`TileBytes`] is turned into a `fs_tiles::TileSource` ([`BytesSource`]) so a caller
//! that has not moved yet still works; [`InlineDrive`] runs the adapter's future where it is asked, because that future
//! is ready at once (the old call blocks the calling thread now, not a worker of the map). Gone with the next
//! breaking release.
#![allow(deprecated)]

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Waker};

use async_trait::async_trait;
use fs_components_core::drive::Drive;
use fs_delivery::{Attribution, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_tiles::{
    SourceInfo, TileCode, TileData, TileId as WireTile, TileLimits, TileSource, Zoom, ZoomRange,
};

use crate::tiles::TileId;

/// Where vector tiles come from (the old trait; blocks the thread that asks).
#[deprecated(since = "0.14.0", note = "implement fs_tiles::TileSource")]
pub trait TileBytes: Send + Sync {
    /// The uncompressed MVT of a tile; `Ok(None)` = no such tile (not an error).
    ///
    /// # Errors
    /// The reason, for the log; the tile is then left empty and asked for again after a while.
    fn tile(&self, id: TileId) -> Result<Option<Vec<u8>>, String>;
    /// Who made the data, as the source's licence asks it to be shown on the map (for OpenStreetMap:
    /// "© OpenStreetMap contributors"). Read once, when the source is taken in.
    fn attribution(&self) -> Option<String> {
        None
    }
    /// The zoom levels the source has.
    fn zoom_range(&self) -> (u8, u8) {
        (0, 14)
    }
}

/// A [`TileBytes`] as a `TileSource`.
pub struct BytesSource {
    inner: Arc<dyn TileBytes>,
    id: SourceId,
    terms: Terms,
    info: Option<SourceInfo>,
}

impl BytesSource {
    /// The adapter over `inner`; its attribution and zoom range are read now.
    ///
    /// # Panics
    /// Never: the name of the source is fixed.
    #[must_use]
    pub fn new(inner: Arc<dyn TileBytes>) -> Self {
        let mut terms = Terms::default();
        if let Some(credit) = inner.attribution().and_then(|t| Attribution::new(&t).ok()) {
            terms = terms.with_attribution(credit);
        }
        let limits = TileLimits::default();
        let (low, high) = inner.zoom_range();
        let info = Zoom::new(low, &limits)
            .and_then(|low| ZoomRange::new(low, Zoom::new(high, &limits)?))
            .ok()
            .map(|zooms| SourceInfo::new(zooms, None));
        Self {
            inner,
            id: SourceId::local("tile-bytes").expect("a fixed, valid name"),
            terms,
            info,
        }
    }
}

impl Sourced for BytesSource {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        Reach::Network
    }
}

#[async_trait]
impl TileSource for BytesSource {
    async fn tile(&self, id: WireTile) -> Result<Option<TileData>, Coded<TileCode>> {
        let own = TileId {
            z: id.zoom().level(),
            x: id.x(),
            y: id.y(),
        };
        match self.inner.tile(own) {
            Ok(Some(bytes)) => TileData::within(bytes, &TileLimits::default()).map(Some),
            Ok(None) => Ok(None),
            Err(_) => Err(Coded::new(TileCode::SourceUnavailable)),
        }
    }
    fn info(&self) -> Option<SourceInfo> {
        self.info
    }
}

/// Runs a future to its end where it is spawned. Only for futures that are ready at once (the adapter above).
pub struct InlineDrive;

impl Drive for InlineDrive {
    fn spawn(&self, mut future: Pin<Box<dyn Future<Output = ()>>>) {
        let mut context = Context::from_waker(Waker::noop());
        while future.as_mut().poll(&mut context).is_pending() {
            std::thread::yield_now();
        }
    }
}
