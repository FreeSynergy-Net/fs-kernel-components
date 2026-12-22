//! The places of the tiles a map keeps: loading, ready, failed.
//!
//! Pattern: State per tile ([`Slot`]) in a bounded cache ([`Kept`]) – the oldest finished tiles go when there are too
//! many or they take too much memory. Time is a value given in (never read here), so every rule can be tried without
//! waiting.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use crate::limits::Limits;
use crate::model::TileGeometry;
use crate::tiles::TileId;

pub(crate) enum Slot {
    Loading {
        token: u64,
        since: Duration,
    },
    /// The tile, the number it was finished under, and its size in bytes.
    Ready(Option<Arc<TileGeometry>>, u64, usize),
    Failed(Duration, u64),
}

#[derive(Default)]
pub(crate) struct Kept {
    pub(crate) slots: HashMap<TileId, Slot>,
    /// Finished tiles, oldest first, with the number they were finished under.
    order: VecDeque<(TileId, u64)>,
    /// Requests alive: the ones that gave up their place and have not come back are counted too.
    pub(crate) in_flight: usize,
    /// Requests started since the last draw began.
    pub(crate) started: usize,
    counter: u64,
}

impl Kept {
    /// The bytes of the decoded tiles that are kept.
    pub(crate) fn bytes(&self) -> usize {
        self.slots
            .values()
            .map(|s| match s {
                Slot::Ready(_, _, size) => *size,
                _ => 0,
            })
            .sum()
    }

    pub(crate) fn loading(&self) -> usize {
        self.slots
            .values()
            .filter(|s| matches!(s, Slot::Loading { .. }))
            .count()
    }

    pub(crate) fn ready(&self) -> usize {
        self.slots
            .values()
            .filter(|s| matches!(s, Slot::Ready(..)))
            .count()
    }

    /// A new draw begins: it may start requests again.
    pub(crate) fn new_frame(&mut self) {
        self.started = 0;
    }

    /// Whether one more request may start now (per draw and alive at once).
    pub(crate) fn has_room(&self, limits: Limits) -> bool {
        self.started < limits.tile_requests_per_frame && self.in_flight < limits.tiles_in_flight
    }

    /// A request for `id` starts at `now`; the number says which request an answer belongs to.
    pub(crate) fn begin(&mut self, id: TileId, now: Duration) -> u64 {
        self.counter += 1;
        let token = self.counter;
        self.slots.insert(id, Slot::Loading { token, since: now });
        self.in_flight += 1;
        self.started += 1;
        token
    }

    /// Time passes: a fetch over the time limit fails, a failure old enough is forgotten (so it is asked for again).
    /// Returns whether something changed.
    pub(crate) fn sweep(&mut self, now: Duration, limits: Limits) -> bool {
        let mut timed_out = Vec::new();
        let before = self.slots.len();
        self.slots.retain(|id, slot| match slot {
            Slot::Loading { since, .. } if now.saturating_sub(*since) >= limits.load_timeout => {
                timed_out.push(*id);
                false
            }
            Slot::Failed(at, _) => now.saturating_sub(*at) < limits.retry_after,
            _ => true,
        });
        let changed = self.slots.len() != before;
        for id in timed_out {
            self.counter += 1;
            let number = self.counter;
            self.slots.insert(id, Slot::Failed(now, number));
            self.order.push_back((id, number));
        }
        changed
    }

    /// A tile is finished: it takes the place of what is in the slot and the oldest go if there are too many.
    pub(crate) fn finish(
        &mut self,
        id: TileId,
        token: u64,
        done: impl FnOnce(u64) -> Slot,
        most: (usize, usize),
    ) {
        if !matches!(self.slots.get(&id), Some(Slot::Loading { token: t, .. }) if *t == token) {
            return; // given up (timed out or no longer wanted): the late answer is thrown away
        }
        self.counter += 1;
        let number = self.counter;
        self.slots.insert(id, done(number));
        self.order.push_back((id, number));
        while self.order.len() > most.0 || (self.order.len() > 1 && self.bytes() > most.1) {
            let Some((old, number)) = self.order.pop_front() else {
                break;
            };
            let same = match self.slots.get(&old) {
                Some(Slot::Ready(_, n, _) | Slot::Failed(_, n)) => *n == number,
                _ => false,
            };
            if same {
                self.slots.remove(&old);
            }
        }
    }
}
