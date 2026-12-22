//! What the loading tests share: a tile source that answers, hangs or fails on demand, a host that runs the futures
//! when the test says so, a clock the test sets, and a surface over them. Nothing sleeps.
//!
//! Pattern: none (test support).
#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use async_trait::async_trait;
use fs_components_app::Surface;
use fs_components_core::drive::Drive;
use fs_components_map::{
    Limits, MapData, MapPosition, MapSurface, MapViewLabels, Marker, Stopwatch, TileId,
};
use fs_delivery::{Attribution, Reach, SourceId, Sourced, Terms};
use fs_kernel_types::coded::Coded;
use fs_tiles::{
    SourceInfo, TileCode, TileData, TileId as WireTile, TileLimits, TileSource, Zoom, ZoomRange,
};
use mvt::{GeomEncoder, GeomType, Tile};

pub fn fixture() -> Vec<u8> {
    let mut tile = Tile::new(4096);
    let layer = tile.create_layer("roads");
    let road = GeomEncoder::new(GeomType::Linestring)
        .point(0.0, 2000.0)
        .and_then(|g| g.point(4000.0, 2100.0))
        .and_then(GeomEncoder::encode)
        .unwrap();
    tile.add_layer(layer.into_feature(road).into_layer())
        .unwrap();
    tile.to_bytes().unwrap()
}

pub struct Nothing;
impl MapData for Nothing {
    fn markers(&self) -> Vec<Marker> {
        Vec::new()
    }
    fn picked(&self, _: &str) {}
}

/// What a source does with a tile.
#[derive(Clone, Copy)]
pub enum Mode {
    Answer,
    Hang,
    Fail,
    Missing,
}

/// Waits until the test sets the flag.
struct Gate(Arc<AtomicBool>);
impl Future for Gate {
    type Output = ();
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0.load(Ordering::SeqCst) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

pub struct Scripted {
    pub mode: Mutex<Mode>,
    pub asked: Mutex<Vec<TileId>>,
    pub running: AtomicUsize,
    pub most_running: AtomicUsize,
    pub release: Arc<AtomicBool>,
    pub bytes: Vec<u8>,
    id: SourceId,
    terms: Terms,
}

impl Scripted {
    pub fn new(mode: Mode) -> Arc<Self> {
        Self::credited(mode, Some("© OpenStreetMap contributors"))
    }
    /// A source whose terms ask for `credit` to be shown (or for none).
    pub fn credited(mode: Mode, credit: Option<&str>) -> Arc<Self> {
        let mut terms = Terms::default();
        if let Some(text) = credit {
            terms = terms.with_attribution(Attribution::new(text).unwrap());
        }
        Arc::new(Self {
            mode: Mutex::new(mode),
            asked: Mutex::default(),
            running: AtomicUsize::new(0),
            most_running: AtomicUsize::new(0),
            release: Arc::default(),
            bytes: fixture(),
            id: SourceId::local("scripted").unwrap(),
            terms,
        })
    }
    pub fn set(&self, mode: Mode) {
        *self.mode.lock().unwrap() = mode;
    }
    pub fn asked(&self) -> usize {
        self.asked.lock().unwrap().len()
    }
    pub fn release(&self) {
        self.release.store(true, Ordering::SeqCst);
    }
}

impl Sourced for Scripted {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

#[async_trait]
impl TileSource for Scripted {
    async fn tile(&self, id: WireTile) -> Result<Option<TileData>, Coded<TileCode>> {
        self.asked.lock().unwrap().push(TileId {
            z: id.zoom().level(),
            x: id.x(),
            y: id.y(),
        });
        let now = self.running.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_running.fetch_max(now, Ordering::SeqCst);
        let mode = *self.mode.lock().unwrap();
        let data = || TileData::within(self.bytes.clone(), &TileLimits::default()).unwrap();
        let answer = match mode {
            Mode::Answer => Ok(Some(data())),
            Mode::Missing => Ok(None),
            Mode::Fail => Err(Coded::new(TileCode::SourceUnavailable)),
            Mode::Hang => {
                Gate(Arc::clone(&self.release)).await;
                Ok(Some(data()))
            }
        };
        self.running.fetch_sub(1, Ordering::SeqCst);
        answer
    }

    fn info(&self) -> Option<SourceInfo> {
        let limits = TileLimits::default();
        let zooms =
            ZoomRange::new(Zoom::new(0, &limits).ok()?, Zoom::new(12, &limits).ok()?).ok()?;
        Some(SourceInfo::new(zooms, None))
    }
}

thread_local! {
    static QUEUE: RefCell<Vec<Pin<Box<dyn Future<Output = ()>>>>> = const { RefCell::new(Vec::new()) };
}

/// A host that keeps the futures it is given and runs them when the test says so (one thread, as on `wasm32`).
pub struct ManualDrive;

impl Drive for ManualDrive {
    fn spawn(&self, future: Pin<Box<dyn Future<Output = ()>>>) {
        QUEUE.with(|q| q.borrow_mut().push(future));
    }
}

/// Poll every future the host holds once; what is not ready stays. Returns how many are left.
pub fn run_once() -> usize {
    let mut taken = QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()));
    let mut context = Context::from_waker(Waker::noop());
    taken.retain_mut(|f| f.as_mut().poll(&mut context).is_pending());
    QUEUE.with(|q| {
        let mut queue = q.borrow_mut();
        taken.append(&mut queue); // futures spawned while polling come after
        *queue = taken;
        queue.len()
    })
}

/// Run until nothing more can be done: what hangs stays.
pub fn run_all() -> usize {
    let mut left = run_once();
    loop {
        let again = run_once();
        if again == left {
            return again;
        }
        left = again;
    }
}

/// A clock the test sets.
#[derive(Debug, Default)]
pub struct TestClock(AtomicUsize);

impl TestClock {
    pub fn advance(&self, ms: usize) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Stopwatch for TestClock {
    fn elapsed(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::SeqCst) as u64)
    }
}

pub fn limits(timeout_ms: u64, retry_ms: u64, most_kept: usize) -> Limits {
    Limits {
        load_timeout: Duration::from_millis(timeout_ms),
        retry_after: Duration::from_millis(retry_ms),
        most_kept,
        ..Limits::default()
    }
}

pub fn surface(
    source: &Arc<Scripted>,
    limits: Limits,
    zoom: f64,
    clock: &Arc<TestClock>,
) -> MapSurface {
    MapSurface::from_source(
        "map",
        MapViewLabels::default(),
        Arc::new(Nothing),
        Some(source.clone()),
        Arc::new(ManualDrive),
        MapPosition::new(7.44, 46.95, zoom),
    )
    .with_limits(limits)
    .with_stopwatch(clock.clone())
}

/// One draw, then the host runs what the draw handed over.
pub fn draw(s: &MapSurface) {
    let _ = s.build(900.0, 700.0);
    run_all();
}

/// The same with a small view: one tile at zoom 0.
pub fn draw_small(s: &MapSurface) {
    let _ = s.build(100.0, 100.0);
    run_all();
}

/// Draw (which asks for the tiles) again and again until `ready`; no time passes, so it is bounded by rounds.
pub fn draw_until(s: &MapSurface, what: &str, mut ready: impl FnMut() -> bool) {
    for _ in 0..50 {
        draw(s);
        if ready() {
            return;
        }
    }
    panic!("gave up waiting: {what}");
}
