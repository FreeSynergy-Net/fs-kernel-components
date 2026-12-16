//! The fake in-memory board of the canvas example.
//!
//! Pattern: Strategy (a `CanvasSource` and a `Binding`) – the owner of the items; it says Yes to every order, as a module that
//! owns the items would, and declares the frame kinds the sample names.

use std::sync::{Mutex, PoisonError};

use fs_components_canvas::{
    Binding, CanvasCommand, CanvasLimits, Frame, FrameKind, FrameKindDecl, FrameRule, IconName,
    Layer, Payload, Placement, Stacking,
};
use fs_components_canvas_blinc::{CanvasSource, Face, Reading};
use fs_components_form::capability::{Done, Edge, Told};
use fs_components_form::component::ItemKey;
use fs_components_form::state::Reason;
use fs_components_form::view2d::{Point, Span};
use fs_kernel_decision::Ruling;
use fs_types::contract_name::CheckedName;
use fs_types::{BasicValue, Reference};

/// The sample data (made up).
pub const SAMPLE: &str = include_str!("canvas.toml");

/// One item of the board.
struct Entry {
    key: ItemKey,
    face: Face,
    place: Placement,
}

/// The owner of the items: what the module behind the canvas would be.
pub struct Board {
    entries: Mutex<Vec<Entry>>,
    edges: Mutex<Vec<Edge>>,
    next_note: Mutex<u32>,
    kinds: Vec<FrameKindDecl>,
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
    pub fn from_sample() -> Self {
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
        let kinds = rows("frame_kind")
            .iter()
            .map(|row| {
                let rule = FrameRule::parse(text(row, "rule")).expect("a rule word in the sample");
                let word = FrameKind::parse(text(row, "kind")).expect("a kind word in the sample");
                let decl = FrameKindDecl::new(word, rule);
                match row.get("icon").and_then(toml::Value::as_str) {
                    Some(icon) => {
                        decl.with_icon(IconName::parse(icon).expect("an icon name in the sample"))
                    }
                    None => decl,
                }
            })
            .collect();
        Self {
            kinds,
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

    /// A new drawn shape: a plain box, or a line from the start to the end of the gesture.
    fn add_frame(&self, frame: &Frame) -> Told {
        let bounds = frame.bounds();
        let (Ok(width), Ok(height)) = (
            Span::new(bounds.width().get()),
            Span::new(bounds.height().get()),
        ) else {
            return Ruling::No(Reason::no_say());
        };
        let place = Placement::new(bounds.min(), width, height, Layer::new(2));
        let (dx, dy) = (
            frame.end().x().get() - frame.start().x().get(),
            frame.end().y().get() - frame.start().y().get(),
        );
        let face = match frame.rule() {
            FrameRule::Segment => Face::segment(dx * dy < 0.0),
            _ => Face::outline(),
        };
        let mut next = self
            .next_note
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let key = key_of(&format!("shape-{next}"));
        *next += 1;
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Entry { key, face, place });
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
            Payload::Frame(frame) => self.add_frame(frame),
            _ => Ruling::Yes(Done::Unchanged),
        }
    }

    fn frame_kinds(&self) -> Vec<FrameKindDecl> {
        self.kinds.clone()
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
