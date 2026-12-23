//! Test support of the `message_thread_*.rs` tests: a host that records every question, a place that records every gesture, the
//! rows of a conversation, the view drawn offscreen, and what the tree holds.
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use blinc_layout::prelude::RenderTree;
use blinc_layout::renderer::ElementType;
use blinc_layout::tree::LayoutNodeId;
use fs_components_core::{form_view::BlincFormView, form_view::BlincMounted};
use fs_components_form::contents::{ContentOutcome, Contents};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_form::load_state::Load;
use fs_components_form::{
    form_view::{DrawCtx, PlaceInfo},
    viewer::{UtcOffset, Viewer},
};
use fs_components_styles::StyleId;
use fs_components_widgets::message_thread::form_view::View;
use fs_kernel_types::{BasicValue, Reference};
use fs_kernel_words::Locale;

/// The viewer.
pub const ME: &str = "urn:x:me";
/// A human who is not the viewer.
pub const ANNA: &str = "urn:x:anna";
/// An AI.
pub const BOT: &str = "urn:x:bot";
/// The picture the host knows.
pub const KNOWN: &str = "urn:x:pic-1";

/// The host: answers the one known reference and records every question to its content port, every `reread` and every gesture.
#[derive(Debug, Default)]
pub struct Host {
    pub bytes: Vec<u8>,
    pub asked: Mutex<Vec<String>>,
    pub fired: Mutex<Vec<(String, Option<String>)>>,
    pub rereads: AtomicUsize,
    /// The gestures the place binds.
    pub binds: Vec<&'static str>,
}

impl Contents for Host {
    fn content(&self, reference: &Reference) -> ContentOutcome {
        self.asked.lock().unwrap().push(reference.canonical());
        if reference.canonical() == KNOWN {
            ContentOutcome::Bytes(self.bytes.clone())
        } else {
            ContentOutcome::Missing
        }
    }
}

impl FormWrite for Host {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        panic!("the thread has no way to send");
    }

    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        if self.binds.contains(&gesture.trigger) {
            Ok(())
        } else {
            Err(WriteRefused::unbound(gesture.trigger))
        }
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.fired
            .lock()
            .unwrap()
            .push((gesture.trigger.to_owned(), record.map(str::to_owned)));
        Err(WriteRefused::unbound(gesture.trigger))
    }
}

pub fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(4, 2, image::Rgba([200, 30, 30, 255]))
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("a png");
    out.into_inner()
}

pub fn host(binds: &[&'static str]) -> Arc<Host> {
    Arc::new(Host {
        bytes: png(),
        binds: binds.to_vec(),
        ..Host::default()
    })
}

/// A message row: the channels as pairs.
pub fn msg(key: &str, pairs: &[(&str, &str)]) -> FormRow {
    FormRow::of(key, pairs)
}

pub fn input(rows: Vec<FormRow>) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows,
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The context of the host `host` for the viewer `ME` whose wall clock is `east` minutes from UTC.
pub fn ctx(host: &Arc<Host>, locale: Locale, east: i16) -> DrawCtx {
    let counted = Arc::clone(host);
    let again = input(Vec::new());
    DrawCtx::new(
        PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(str::to_owned),
        locale,
        host.clone(),
        Arc::new(move || {
            counted.rereads.fetch_add(1, Ordering::Relaxed);
            again.clone()
        }),
    )
    .with_contents(host.clone())
    .with_viewer(Viewer::new(
        Reference::parse(ME).expect("a reference"),
        UtcOffset::east_minutes(east).expect("an offset"),
    ))
}

pub fn mount(data: FormInput, host: &Arc<Host>, east: i16) -> Box<dyn BlincMounted> {
    View.mount(data, ctx(host, Locale::english(), east))
}

pub fn drawn(data: FormInput, host: &Arc<Host>, east: i16) -> RenderTree {
    crate::common::layout(mount(data, host, east).build(600.0, 800.0), 600.0, 800.0)
}

fn walk(tree: &RenderTree, node: LayoutNodeId, f: &mut dyn FnMut(&ElementType, LayoutNodeId)) {
    if let Some(n) = tree.get_render_node(node) {
        f(&n.element_type, node);
    }
    for child in tree.layout().children(node) {
        walk(tree, child, f);
    }
}

pub fn texts(tree: &RenderTree) -> Vec<String> {
    let mut out = Vec::new();
    let root = tree.query_by_id("message-thread").expect("the block");
    walk(tree, root, &mut |t, _| {
        if let ElementType::Text(t) = t {
            out.push(t.content.clone());
        }
    });
    out
}

pub fn images(tree: &RenderTree) -> usize {
    let mut n = 0;
    let root = tree.query_by_id("message-thread").expect("the block");
    walk(tree, root, &mut |t, _| {
        n += usize::from(matches!(t, ElementType::Image(_)));
    });
    n
}

/// The elements of the block with this class.
pub fn with_class(tree: &RenderTree, class: &str) -> Vec<LayoutNodeId> {
    let registry = tree.element_registry();
    let root = tree.query_by_id("message-thread").expect("the block");
    registry
        .get_descendants(root)
        .into_iter()
        .filter(|n| registry.has_class(*n, class))
        .collect()
}

/// How many elements of the block have this class.
pub fn count(tree: &RenderTree, class: &str) -> usize {
    with_class(tree, class).len()
}

/// The element of the message `key`.
pub fn message_id(key: &str) -> String {
    format!("message-thread-message-{key}")
}

/// The texts under the element with this id.
pub fn texts_in(tree: &RenderTree, id: &str) -> Vec<String> {
    let mut out = Vec::new();
    let root = tree.query_by_id(id).unwrap_or_else(|| panic!("no {id}"));
    walk(tree, root, &mut |t, _| {
        if let ElementType::Text(t) = t {
            out.push(t.content.clone());
        }
    });
    out
}

/// How many elements under the element `id` have this class.
pub fn count_in(tree: &RenderTree, id: &str, class: &str) -> usize {
    let registry = tree.element_registry();
    let root = tree.query_by_id(id).unwrap_or_else(|| panic!("no {id}"));
    registry
        .get_descendants(root)
        .into_iter()
        .filter(|n| registry.has_class(*n, class))
        .count()
}
