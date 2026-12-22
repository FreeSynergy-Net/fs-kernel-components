//! Tests of the picture: the canvas drawn offscreen and driven by steps, as a window drives it.
//!
//! Pattern: none (tests). They need a graphics adapter (software Vulkan on the runner).
#![allow(clippy::pedantic)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use fs_components_canvas::{Binding, Canvas, CanvasCommand, Layer, Placement, Target, ToolName};
use fs_components_canvas_blinc::{
    CanvasSource, CanvasWidget, Face, Options, Picture, Reading, Step, snapshot,
};
use fs_components_form::capability::{Done, Told};
use fs_components_form::component::ItemKey;
use fs_components_form::state::{Allowed, Aspect, HasState};
use fs_components_form::view2d::{Extent, Limits, Pixel, Point, Span, View2d};
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Reference};

/// An owner that says yes to everything and holds one card.
struct One(Mutex<Placement>);

fn key() -> ItemKey {
    ItemKey::Record(Reference::parse("https://example.org/one").unwrap())
}

impl Binding for One {
    fn send(&self, _command: &CanvasCommand) -> Told {
        Ruling::Yes(Done::Unchanged)
    }
}

impl CanvasSource for One {
    fn read(&self) -> Reading {
        Reading {
            items: vec![(key(), *self.0.lock().unwrap())],
            edges: Vec::new(),
            ends: Vec::new(),
        }
    }

    fn face(&self, _item: &ItemKey) -> Face {
        Face::card("One")
    }
}

fn widget(width: u32, height: u32) -> CanvasWidget {
    let place = Placement::new(
        Point::new(-50.0, -25.0).unwrap(),
        Span::new(100.0).unwrap(),
        Span::new(50.0).unwrap(),
        Layer::new(0),
    );
    let one = Arc::new(One(Mutex::new(place)));
    let view = View2d::new(
        Extent::new(f64::from(width), f64::from(height)).unwrap(),
        Limits::standard(),
    );
    let canvas = Arc::new(Canvas::new(view, Arc::clone(&one) as Arc<dyn Binding>));
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(canvas.as_ref(), aspect, Ruling::Yes(Allowed));
    }
    CanvasWidget::new(canvas, one, Options::default().look())
}

fn out(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

fn middle(width: u32, height: u32) -> Pixel {
    Pixel::new(f64::from(width) / 2.0, f64::from(height) / 2.0).unwrap()
}

#[test]
fn a_press_on_the_card_selects_it_and_the_picture_is_written() {
    let (w, h) = (600, 400);
    let shown = widget(w, h);
    let mut picture = Picture::new(w, h);
    picture.steps = vec![Step::Press(middle(w, h)), Step::Release(middle(w, h))];
    let path = out("canvas-select.png");
    snapshot(&shown, &picture, &path).unwrap();
    assert_eq!(shown.canvas().selected(), vec![Target::Item(key())]);
    assert!(
        std::fs::metadata(&path).unwrap().len() > 1000,
        "a blank picture"
    );
}

#[test]
fn the_connector_tool_can_be_chosen() {
    let (w, h) = (600, 400);
    let shown = widget(w, h);
    let mut picture = Picture::new(w, h);
    picture.steps = vec![Step::Tool(ToolName::parse("tool.connector").unwrap())];
    snapshot(&shown, &picture, &out("canvas-tool.png")).unwrap();
    let active = shown.canvas().toolbox().active().unwrap();
    assert_eq!(active.name().as_str(), "tool.connector");
}
