//! What the canvas tests stand on.
//!
//! Pattern: Test Double – a binding that records and answers as told, and a canvas with three items.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use fs_components_canvas::{Binding, Canvas, CanvasCommand, Layer, Placement};
use fs_components_form::capability::{Done, Told};
use fs_components_form::component::ItemKey;
use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
use fs_components_form::view2d::{Extent, Limits, Pixel, Point, Span, View2d};
use fs_kernel_decision::Ruling;
use fs_kernel_types::{BasicValue, Reference};

/// A binding that records every command and answers the same each time.
pub struct Owner {
    pub seen: Mutex<Vec<CanvasCommand>>,
    pub answer: Mutex<fn() -> Told>,
}

impl Owner {
    pub fn saying(answer: fn() -> Told) -> Arc<Self> {
        Arc::new(Self {
            seen: Mutex::new(Vec::new()),
            answer: Mutex::new(answer),
        })
    }

    pub fn count(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

impl Binding for Owner {
    fn send(&self, command: &CanvasCommand) -> Told {
        self.seen.lock().unwrap().push(command.clone());
        (self.answer.lock().unwrap())()
    }
}

pub fn yes() -> Told {
    Ruling::Yes(Done::Changed)
}

pub fn no() -> Told {
    Ruling::No(Reason::no_say())
}

pub fn key(name: &str) -> ItemKey {
    ItemKey::Record(Reference::parse(&format!("https://example.org/{name}")).expect("iri"))
}

pub fn point(x: f64, y: f64) -> Point {
    Point::new(x, y).expect("finite")
}

pub fn pixel(x: f64, y: f64) -> Pixel {
    Pixel::new(x, y).expect("finite")
}

pub fn place(left: f64, top: f64, width: f64, height: f64, layer: i32) -> Placement {
    Placement::new(
        point(left, top),
        Span::new(width).expect("size"),
        Span::new(height).expect("size"),
        Layer::new(layer),
    )
}

pub fn view() -> View2d {
    View2d::new(Extent::new(800.0, 600.0).expect("size"), Limits::standard())
}

/// Items `a` (0,0 100x50), `b` (300,0 100x50) and `c` (0,0 20x20, in front of `a`); a connector would run a to b. The view
/// looks at the world origin with scale 1, so world (x, y) is the pixel (400 + x, 300 + y).
pub fn canvas(owner: &Arc<Owner>) -> Canvas {
    let canvas = Canvas::new(view(), Arc::clone(owner) as Arc<dyn Binding>);
    let _told = canvas.renew(
        vec![
            (key("a"), place(0.0, 0.0, 100.0, 50.0, 0)),
            (key("b"), place(300.0, 0.0, 100.0, 50.0, 0)),
            (key("c"), place(0.0, 0.0, 20.0, 20.0, 1)),
        ],
        Vec::new(),
    );
    // nobody says no (a new element is hidden and read-only until a decider has spoken)
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(&canvas, aspect, Ruling::Yes(Allowed));
    }
    canvas
}

/// The pixel of a world place on `canvas` (the view is at the origin, scale 1).
pub fn at(x: f64, y: f64) -> Pixel {
    pixel(400.0 + x, 300.0 + y)
}
