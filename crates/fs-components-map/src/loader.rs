//! Fetching and keeping tiles: places, time limits, what is no longer wanted, what failed.
//!
//! Pattern: Object pool with a lease (a place is held while a tile is asked for) + State per tile ([`Slot`]). The draw
//! never waits: a tile that is not here is asked for by a future that the host runs (`Drive`), and the view draws
//! again when it arrives.
//! * At most [`Limits::tile_requests_per_frame`] requests start per draw, and at most [`Limits::tiles_in_flight`]
//!   are alive (a source that never answers cannot be stopped, but it cannot fill the machine either).
//! * A fetch that takes longer than [`Limits::load_timeout`] gives up its place: the tile is `Failed` and tried again
//!   after [`Limits::retry_after`]; the late answer is thrown away. There is no watchdog: the check happens at the
//!   next draw, against the stopwatch the loader was given.
//! * When [`Limits::tiles_in_flight`] requests hang, no tile is asked for until one comes back: [`Loader::stalled`].
//! * A tile that is no longer needed (the view moved) gives up its place at the next draw.
//! * `Ok(None)` (no such tile) is kept for good; an error or bytes that do not decode are kept as `Failed` and asked
//!   for again after [`Limits::retry_after`], so a bad moment of the network is no "there is none" for ever.
//! * At most [`Limits::most_kept`] tiles and [`Limits::most_bytes`] bytes of them are kept; the oldest go.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_components_form::drive::Drive;
use fs_components_widgets::live::Live;
use fs_tiles::TileSource;

use crate::fetch::{Answer, fetch};
use crate::limits::Limits;
use crate::model::TileGeometry;
use crate::slots::{Kept, Slot};
use crate::stopwatch::Stopwatch;
use crate::tiles::TileId;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The tiles of one map.
pub(crate) struct Loader {
    kept: Arc<Mutex<Kept>>,
    limits: Limits,
    live: Live,
    drive: Arc<dyn Drive>,
    watch: Arc<dyn Stopwatch>,
}

impl Loader {
    pub(crate) fn new(
        limits: Limits,
        live: Live,
        drive: Arc<dyn Drive>,
        watch: Arc<dyn Stopwatch>,
    ) -> Self {
        Self {
            kept: Arc::default(),
            limits: limits.clamped(),
            live,
            drive,
            watch,
        }
    }

    /// How many fetches hold a place.
    pub(crate) fn loading(&self) -> usize {
        lock(&self.kept).loading()
    }

    /// How many tiles are decoded and kept.
    pub(crate) fn ready(&self) -> usize {
        lock(&self.kept).ready()
    }

    /// The bytes of the decoded tiles that are kept (what `TileGeometry::memory` says of each).
    pub(crate) fn ready_bytes(&self) -> usize {
        lock(&self.kept).bytes()
    }

    /// How many requests are alive, the ones that gave up their place and have not come back included.
    pub(crate) fn in_flight(&self) -> usize {
        lock(&self.kept).in_flight
    }

    /// A draw begins with the tiles that the view needs: the others give up their place, time is taken into account
    /// (`sweep`), and new requests may start again.
    pub(crate) fn retarget(&self, wanted: &[TileId]) {
        let wanted: HashSet<TileId> = wanted.iter().copied().collect();
        let mut kept = lock(&self.kept);
        kept.new_frame();
        kept.slots
            .retain(|id, slot| !matches!(slot, Slot::Loading { .. }) || wanted.contains(id));
        kept.sweep(self.watch.elapsed(), self.limits);
    }

    /// No tile can be asked for at the moment because [`Limits::tiles_in_flight`] requests hang: the source does not
    /// answer. A caller that has words for it ("the source does not answer") shows them while this is true.
    pub(crate) fn stalled(&self) -> bool {
        lock(&self.kept).in_flight >= self.limits.tiles_in_flight
    }

    /// The tile if it is here; if not, start asking for it (when there is a place) and say nothing yet.
    pub(crate) fn get(
        &self,
        source: &Arc<dyn TileSource>,
        id: TileId,
    ) -> Option<Arc<TileGeometry>> {
        let mut kept = lock(&self.kept);
        match kept.slots.get(&id) {
            Some(Slot::Ready(t, ..)) => return t.clone(),
            Some(Slot::Loading { .. } | Slot::Failed(..)) => return None,
            None => {}
        }
        if !kept.has_room(self.limits) {
            return None;
        }
        let token = kept.begin(id, self.watch.elapsed());
        drop(kept);
        let (source, store, live, watch) = (
            Arc::clone(source),
            Arc::clone(&self.kept),
            self.live,
            Arc::clone(&self.watch),
        );
        let most = (self.limits.most_kept, self.limits.most_bytes);
        self.drive.spawn(Box::pin(async move {
            let answer = fetch(source, id).await;
            let mut kept = lock(&store);
            kept.in_flight = kept.in_flight.saturating_sub(1);
            kept.finish(
                id,
                token,
                |n| match answer {
                    Answer::Tile(tile) => {
                        let size = tile.as_ref().map_or(0, |t| t.memory());
                        Slot::Ready(tile, n, size)
                    }
                    Answer::Failed => Slot::Failed(watch.elapsed(), n),
                },
                most,
            );
            drop(kept);
            live.refresh();
        }));
        None
    }
}
