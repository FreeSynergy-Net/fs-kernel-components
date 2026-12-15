//! The canvas over a fake in-memory board: a few cards, a note and connectors, no store.
//!
//! Pattern: Strategy (a `CanvasSource` and a `Binding`) – shows that the canvas needs nothing but the two traits; the board here
//! says Yes to every order, as a module that owns the items would.
//!
//! `cargo run -p fs-components-canvas-blinc --example canvas` opens a window (tools: select, connector, note; wheel zooms,
//! middle button pans); `... --example canvas -- --snapshot out.png` writes a picture instead (no window).

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_canvas::{
    Binding, Canvas, CanvasCommand, CanvasLimits, Layer, Payload, Placement, Stacking, ToolName,
};
use fs_components_canvas_blinc::{
    CanvasSource, CanvasWidget, Face, Options, Picture, Reading, Step, launch, snapshot,
};
use fs_components_core::icon_named::set_icon_theme;
use fs_components_core::icon_theme::{IconTheme, default_base_dirs};
use fs_components_form::capability::{Done, Edge, Told};
use fs_components_form::component::ItemKey;
use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
use fs_components_form::view2d::{Extent, Limits, Pixel, Point, Span, View2d};
use fs_kernel_decision::Ruling;
use fs_types::contract_name::CheckedName;
use fs_types::{BasicValue, Reference};

const SAMPLE: &str = include_str!("canvas.toml");

/// One item of the board.
struct Entry {
    key: ItemKey,
    face: Face,
    place: Placement,
}

/// The owner of the items: what the module behind the canvas would be.
struct Board {
    entries: Mutex<Vec<Entry>>,
    edges: Mutex<Vec<Edge>>,
    next_note: Mutex<u32>,
}

fn key_of(id: &str) -> ItemKey {
    ItemKey::Record(Reference::parse(&format!("https://example.org/board/{id}")).expect("an IRI"))
}

fn number(table: &toml::Table, name: &str) -> f64 {
    table
        .get(name)
        .and_then(toml::Value::as_float)
        .expect("a number in the sample")
}

fn text<'a>(table: &'a toml::Table, name: &str) -> &'a str {
    table
        .get(name)
        .and_then(toml::Value::as_str)
        .expect("a text in the sample")
}

fn place_of(table: &toml::Table, layer: i32) -> Placement {
    Placement::new(
        Point::new(number(table, "x"), number(table, "y")).expect("finite"),
        Span::new(number(table, "width")).expect("a size"),
        Span::new(number(table, "height")).expect("a size"),
        Layer::new(layer),
    )
}

impl Board {
    fn from_sample() -> Self {
        let sample: toml::Table = SAMPLE.parse().expect("the sample is TOML");
        let rows = |name: &str| -> Vec<toml::Table> {
            sample
                .get(name)
                .and_then(toml::Value::as_array)
                .map(|rows| rows.iter().filter_map(|r| r.as_table().cloned()).collect())
                .unwrap_or_default()
        };
        let mut entries = Vec::new();
        for card in rows("card") {
            entries.push(Entry {
                key: key_of(text(&card, "id")),
                face: Face::card(text(&card, "title")).with_body(text(&card, "body")),
                place: place_of(&card, 0),
            });
        }
        for note in rows("note") {
            entries.push(Entry {
                key: key_of(text(&note, "id")),
                face: Face::note(text(&note, "text")),
                place: place_of(&note, 1),
            });
        }
        let kind = CanvasLimits::standard().kind().clone();
        let edges = rows("link")
            .iter()
            .map(|link| Edge {
                from: key_of(text(link, "from")),
                to: key_of(text(link, "to")),
                kind: kind.clone(),
            })
            .collect();
        Self {
            entries: Mutex::new(entries),
            edges: Mutex::new(edges),
            next_note: Mutex::new(1),
        }
    }

    fn change(&self, item: &ItemKey, to: impl FnOnce(&Placement) -> Option<Placement>) -> Told {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(entry) = entries.iter_mut().find(|e| &e.key == item) else {
            return Ruling::No(Reason::no_say());
        };
        match to(&entry.place) {
            Some(place) => {
                entry.place = place;
                Ruling::Yes(Done::Changed)
            }
            None => Ruling::No(Reason::no_say()),
        }
    }

    fn add_note(&self, place: Placement) -> Told {
        let mut next = self
            .next_note
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let key = key_of(&format!("note-{next}"));
        *next += 1;
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Entry {
                key,
                face: Face::note("A new note"),
                place: place.on_layer(Layer::new(1)),
            });
        Ruling::Yes(Done::Changed)
    }

    fn extreme(&self, front: bool) -> i32 {
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let layers = entries.iter().map(|e| e.place.layer().get());
        if front {
            layers.max().unwrap_or(0) + 1
        } else {
            layers.min().unwrap_or(0) - 1
        }
    }
}

impl Binding for Board {
    fn send(&self, command: &CanvasCommand) -> Told {
        match command.payload() {
            Payload::Move { items, by } => items
                .iter()
                .map(|item| self.change(item, |p| Some(p.moved(*by))))
                .reduce(|a, b| a.and(b, |x, _| x))
                .unwrap_or(Ruling::Yes(Done::Unchanged)),
            Payload::Resize { item, by } => self.change(item, |p| p.resized(*by)),
            Payload::Order { item, to } => {
                let layer = Layer::new(self.extreme(*to == Stacking::Front));
                self.change(item, |p| Some(p.on_layer(layer)))
            }
            Payload::Connect { from, to } => {
                self.edges
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(Edge {
                        from: from.clone(),
                        to: to.clone(),
                        kind: CanvasLimits::standard().kind().clone(),
                    });
                Ruling::Yes(Done::Changed)
            }
            Payload::Note(place) => self.add_note(*place),
            _ => Ruling::Yes(Done::Unchanged),
        }
    }
}

impl CanvasSource for Board {
    fn read(&self) -> Reading {
        Reading {
            items: self
                .entries
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .iter()
                .map(|e| (e.key.clone(), e.place))
                .collect(),
            edges: self
                .edges
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
        }
    }

    fn face(&self, item: &ItemKey) -> Face {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|e| &e.key == item)
            .map_or_else(|| Face::card("?"), |e| e.face.clone())
    }
}

/// Look the icons of the toolbar up in the icon set the sample names.
fn use_icon_theme() {
    let sample: toml::Table = SAMPLE.parse().expect("the sample is TOML");
    let theme = sample
        .get("icon_theme")
        .and_then(toml::Value::as_str)
        .and_then(|name| IconTheme::open(&default_base_dirs(), name));
    set_icon_theme(theme);
}

fn widget(options: &Options) -> CanvasWidget {
    use_icon_theme();
    let board = Arc::new(Board::from_sample());
    let view = View2d::new(
        Extent::new(f64::from(options.width), f64::from(options.height)).expect("a size"),
        Limits::standard(),
    );
    let canvas = Arc::new(Canvas::new(view, Arc::clone(&board) as Arc<dyn Binding>));
    // The decider of this program: the canvas is shown, usable and writable.
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(canvas.as_ref(), aspect, Ruling::Yes(Allowed));
    }
    CanvasWidget::new(canvas, board, options.look())
}

fn pixel(x: f64, y: f64) -> Pixel {
    Pixel::new(x, y).expect("finite")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let options = Options::default();
    let shown = widget(&options);
    if let Some(at) = args.iter().position(|a| a == "--snapshot") {
        let path = args.get(at + 1).ok_or("--snapshot needs a file name")?;
        let mut picture = Picture::new(options.width, options.height);
        // Press "Check" and drag it a little: the card is selected and its shadow shows where it would go.
        let (cx, cy) = (
            f64::from(options.width) / 2.0,
            f64::from(options.height) / 2.0,
        );
        picture.steps = vec![
            Step::Tool(ToolName::parse("tool.select")?),
            Step::Press(pixel(cx + 60.0, cy + 85.0)),
            Step::Drag(pixel(cx + 110.0, cy + 120.0)),
        ];
        snapshot(&shown, &picture, std::path::Path::new(path))?;
        println!("wrote {path}, {} selected", shown.canvas().selected().len());
        return Ok(());
    }
    launch(&options, shown)?;
    Ok(())
}
