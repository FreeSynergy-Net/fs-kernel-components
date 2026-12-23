//! `splitter` (speed): 100 moves of 4 px of the divider between a table (8 columns x 30 rows) and a detail pane, laid out headless
//! (no graphics adapter, so the numbers are build and layout time, not GPU time). `-- --nocapture` prints them: ms per move
//! (median, p95) and what ran per move. The rows: a drag draws the panes at most once per gap however many moves come, the last
//! move is drawn, a release draws the final size at once.
//!
//! Tests: an in-process pointer (press, moves, release) over the same element a window gets.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use blinc_layout::div::div;
use blinc_layout::prelude::{RenderTree, text};
use common::{Input, frame, layout_with, serial};
use fs_components_widgets::splitter::{CAP_MS, PAUSE_MS, STYLES, Splitter};
use fs_components_widgets::{Column, ColumnWidth, ListPosition, ListView, Row, RowSource};

const WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 640.0;
const COLUMNS: usize = 8;
const ROWS: usize = 30;
const MOVES: usize = 100;
const STEP: f32 = 4.0;

/// What ran: builds of the table pane, builds of the detail pane, cells the table asked of its source.
#[derive(Default)]
struct Counts {
    table: AtomicUsize,
    detail: AtomicUsize,
    cells: AtomicUsize,
}

impl Counts {
    fn take(&self) -> [usize; 3] {
        [&self.table, &self.detail, &self.cells].map(|n| n.swap(0, Ordering::Relaxed))
    }
}

struct Table(Arc<Counts>);

impl RowSource for Table {
    fn count(&self) -> usize {
        ROWS
    }

    fn rows(&self, first: usize, limit: usize) -> Result<Vec<Row>, String> {
        let rows: Vec<Row> = (first..(first + limit).min(ROWS))
            .map(|r| {
                let cells = (0..COLUMNS)
                    .map(|c| format!("package-{r}-column-{c} {}", "text ".repeat((r + c) % 5)))
                    .collect();
                Row::new(format!("k{r}"), cells)
            })
            .collect();
        self.0
            .cells
            .fetch_add(rows.len() * COLUMNS, Ordering::Relaxed);
        Ok(rows)
    }
}

struct Window {
    tree: RenderTree,
    input: Input,
    splitter: Splitter,
    counts: Arc<Counts>,
    at: (f32, f32),
}

fn window() -> Window {
    let counts = Arc::new(Counts::default());
    let splitter = Splitter::new("Divider", 60.0, 10.0, 90.0, 5.0).id("sp");
    let (table, detail) = (counts.clone(), counts.clone());
    let position = ListPosition::new();
    let ui = splitter.build(
        WIDTH,
        HEIGHT,
        move || {
            table.table.fetch_add(1, Ordering::Relaxed);
            let columns = (0..COLUMNS)
                .map(|c| Column::new(format!("Column {c}"), ColumnWidth::Share(1.0)))
                .collect();
            let list = ListView::new(columns, Arc::new(Table(table.clone())))
                .named("bench-list")
                .position(&position);
            div().child(list.build(560.0, HEIGHT))
        },
        move || {
            detail.detail.fetch_add(1, Ordering::Relaxed);
            (0..12).fold(div().flex_col(), |page, line| {
                page.child(text(format!("Detail line {line}: a record of the package")))
            })
        },
    );
    let tree = layout_with(ui, WIDTH, HEIGHT, STYLES);
    let at = Input::centre(&tree, "sp-bar");
    Window {
        tree,
        input: Input::new(),
        splitter,
        counts,
        at,
    }
}

impl Window {
    fn frame(&mut self) {
        frame(&mut self.tree, WIDTH, HEIGHT);
    }

    fn press(&mut self) {
        self.input.press_at(&mut self.tree, self.at.0, self.at.1);
        self.frame();
        self.counts.take();
    }

    fn move_by(&mut self, pixels: f32) {
        self.at.0 += pixels;
        self.input.move_to(&mut self.tree, self.at.0, self.at.1);
        self.frame();
    }

    fn release(&mut self) {
        self.input.release_at(&mut self.tree, self.at.0, self.at.1);
        self.frame();
    }
}

fn percentile(sorted: &[f64], percent: usize) -> f64 {
    sorted[(sorted.len() * percent)
        .div_ceil(100)
        .clamp(1, sorted.len())
        - 1]
}

/// The moves, `pause` apart (a pointer sends a move every few milliseconds): the wall time of each and the sum of the counters.
fn drag(window: &mut Window, pause: Duration) -> (Vec<f64>, [usize; 3]) {
    let (mut times, mut sum) = (Vec::new(), [0; 3]);
    for n in 0..MOVES {
        let step = if n % 2 == 0 { STEP } else { -STEP };
        let start = Instant::now();
        window.move_by(step);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        for (total, one) in sum.iter_mut().zip(window.counts.take()) {
            *total += one;
        }
        std::thread::sleep(pause);
    }
    times.sort_by(f64::total_cmp);
    (times, sum)
}

#[test]
fn drag_speed_of_the_divider_between_a_table_and_a_detail_pane() {
    let _g = serial();
    let mut window = window();
    window.press();
    let (times, sum) = drag(&mut window, Duration::from_millis(8));
    window.release();
    #[allow(clippy::cast_precision_loss)]
    let per = |n: usize| n as f64 / MOVES as f64;
    println!(
        "DRAG-BENCH {MOVES} moves of {STEP} px, 8 ms apart: median {:.3} ms, p95 {:.3} ms per move; per move: table builds {:.2}, detail builds {:.2}, cells asked of the source {:.1}",
        percentile(&times, 50),
        percentile(&times, 95),
        per(sum[0]),
        per(sum[1]),
        per(sum[2]),
    );
}

#[test]
fn a_drag_move_draws_at_most_the_two_panes() {
    let _g = serial();
    let mut window = window();
    window.press();
    for _ in 0..20 {
        window.move_by(STEP);
        let [table, detail, _] = window.counts.take();
        assert!(
            table <= 1 && detail <= 1,
            "{table} table, {detail} detail builds in one move"
        );
    }
    window.release();
}

#[test]
fn a_drag_without_a_pause_draws_the_contents_only_at_the_cap_and_a_move_never_builds_a_pane_twice()
{
    let _g = serial();
    let mut window = window();
    window.press();
    let start = Instant::now();
    let (mut table, mut detail) = (0, 0);
    for _ in 0..MOVES {
        window.move_by(STEP);
        let [t, d, _] = window.counts.take();
        assert!(t <= 1 && d <= 1, "{t} table, {d} detail builds in one move");
        (table, detail) = (table + t, detail + d);
        std::thread::sleep(Duration::from_millis(8));
    }
    let most = usize::try_from(start.elapsed().as_millis() / u128::from(CAP_MS)).unwrap() + 1;
    assert!(
        table <= most && detail <= most,
        "{table} + {detail} builds, the cap allows {most} each"
    );
    println!("DRAG-BUILDS per drag of {MOVES} moves: table {table}, detail {detail}");
}

#[test]
fn after_a_pause_the_panes_are_drawn_once_at_the_size_they_have() {
    let _g = serial();
    let mut window = window();
    window.press();
    for _ in 0..10 {
        window.move_by(STEP);
    }
    assert_eq!(
        window.counts.take()[..2],
        [0, 0],
        "nothing is drawn while the pointer moves"
    );
    std::thread::sleep(Duration::from_millis(PAUSE_MS + 150));
    window.frame();
    let [table, detail, _] = window.counts.take();
    assert_eq!(
        (table, detail),
        (1, 1),
        "the contents catch up once, in the pause"
    );
    let first = window.tree.query_by_id("sp-first").expect("the first pane");
    let width = window.tree.get_bounds(first).expect("laid out").width;
    #[allow(clippy::cast_possible_truncation)]
    let expected = (WIDTH - 8.0) * (window.splitter.position() / 100.0) as f32;
    assert!(
        (width - expected).abs() < 0.6,
        "the catch-up does not move the divider: {width} vs {expected}"
    );
    window.release();
    std::thread::sleep(Duration::from_millis(PAUSE_MS + 100));
    window.frame();
    let [table, detail, _] = window.counts.take();
    assert_eq!(
        (table, detail),
        (1, 1),
        "the release draws once, no pause draw follows it"
    );
}

#[test]
fn a_release_draws_the_final_size_at_once() {
    let _g = serial();
    let mut window = window();
    window.press();
    for _ in 0..10 {
        window.move_by(STEP);
    }
    window.release();
    let first = window.tree.query_by_id("sp-first").expect("the first pane");
    let width = window.tree.get_bounds(first).expect("laid out").width;
    #[allow(clippy::cast_possible_truncation)]
    let expected = (WIDTH - 8.0) * (window.splitter.position() / 100.0) as f32;
    assert!(
        (width - expected).abs() < 0.6,
        "pane {width} px, divider says {expected} px"
    );
}
