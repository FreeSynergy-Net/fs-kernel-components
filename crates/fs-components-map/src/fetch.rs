//! One tile asked of a source and decoded: the future the loader hands to the host.
//!
//! Pattern: Adapter – between the tile source interface (`fs_tiles::TileSource`, its own tile ids and errors) and the
//! map's own tile ids and geometry; an error of the source is only "failed" here, the log is the source's business.

use std::sync::{Arc, Mutex, PoisonError};

use fs_tiles::{TileId as WireTile, TileLimits, TileSource, Zoom};

use crate::limits::Limits;
use crate::model::TileGeometry;
use crate::mvt::decode_tile;
use crate::tiles::TileId;

/// Held while a tile is decoded: the memory of decoding is bounded by one budget for the whole process.
static DECODING: Mutex<()> = Mutex::new(());

/// What came of one request.
pub(crate) enum Answer {
    /// The tile, or `None` when the source has no such tile (that is kept for good).
    Tile(Option<Arc<TileGeometry>>),
    /// The source could not answer, or the bytes are no tile: asked for again after a while.
    Failed,
}

/// The tile of the interface that `id` names; `None` when it is outside the pyramid.
fn wire_tile(id: TileId) -> Option<WireTile> {
    let zoom = Zoom::new(id.z, &TileLimits::default()).ok()?;
    WireTile::new(zoom, id.x, id.y).ok()
}

/// Ask `source` for `id` and decode what it gives; the draw never waits for this, it is run by the host.
pub(crate) async fn fetch(source: Arc<dyn TileSource>, id: TileId) -> Answer {
    let Some(wire) = wire_tile(id) else {
        return Answer::Failed;
    };
    match source.tile(wire).await {
        Ok(Some(data)) => decode(data.as_bytes()),
        Ok(None) => Answer::Tile(None),
        Err(_) => Answer::Failed,
    }
}

fn decode(bytes: &[u8]) -> Answer {
    // One tile is decoded at a time in the whole process: requests that come back together must not take several
    // budgets (64 MiB each) at once.
    let _one_at_a_time = DECODING.lock().unwrap_or_else(PoisonError::into_inner);
    // A decoder that panics leaves the tile failed, never `Loading` for good.
    std::panic::catch_unwind(|| decode_tile(bytes).ok())
        .ok()
        .flatten()
        .map_or(Answer::Failed, |g| Answer::Tile(Some(Arc::new(g))))
}

/// The zoom levels `source` has, or from 0 to the limit's fallback when it does not say.
pub(crate) fn zoom_range(source: &dyn TileSource, limits: Limits) -> (u8, u8) {
    source
        .info()
        .map_or((0, limits.zoom_max_without_info), |info| {
            (info.zooms().min().level(), info.zooms().max().level())
        })
}
