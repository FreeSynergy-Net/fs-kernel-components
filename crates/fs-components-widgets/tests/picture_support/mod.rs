//! Test support of `picture_view.rs`: a host whose accessor records its questions, a record, the view drawn offscreen, and what the tree holds.
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

pub mod formats;

use blinc_layout::prelude::RenderTree;
use blinc_layout::renderer::ElementType;
use blinc_layout::tree::LayoutNodeId;
use fs_components_core::form_view::BlincFormView;
use fs_components_form::contents::{ContentOutcome, Contents};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_view::{DrawCtx, PlaceInfo};
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::picture_view::form_view::View;
use fs_kernel_types::Reference;
use fs_kernel_words::Locale;

/// The reference the fake host knows.
pub const KNOWN: &str = "urn:x:ref-1";

/// A host whose accessor knows one reference (answering `answer`, bytes by default) and records every question.
#[derive(Debug)]
pub struct Host {
    pub bytes: Vec<u8>,
    pub answer: Option<ContentOutcome>,
    pub asked: Mutex<Vec<String>>,
}

impl Contents for Host {
    fn content(&self, reference: &Reference) -> ContentOutcome {
        use fs_kernel_types::BasicValue as _;
        self.asked.lock().unwrap().push(reference.canonical());
        if reference.canonical() != KNOWN {
            return ContentOutcome::Missing;
        }
        self.answer
            .clone()
            .unwrap_or_else(|| ContentOutcome::Bytes(self.bytes.clone()))
    }
}

pub fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(4, 2, image::Rgba([200, 30, 30, 255]))
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("a png");
    out.into_inner()
}

pub fn input(pairs: &[(&str, &str)]) -> FormInput {
    FormInput {
        form: "single-record@1.2.0".to_owned(),
        rows: vec![FormRow::of("urn:x:a", pairs)],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

pub fn ctx(host: &Arc<Host>, locale: Locale) -> DrawCtx {
    let again = input(&[]);
    DrawCtx::new(
        PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(str::to_owned),
        locale,
        Arc::new(NoWrite),
        Arc::new(move || again.clone()),
    )
    .with_contents(host.clone())
}

pub fn host(bytes: Vec<u8>) -> Arc<Host> {
    Arc::new(Host {
        bytes,
        answer: None,
        asked: Mutex::default(),
    })
}

/// A host that answers `answer` for the known reference.
pub fn host_saying(answer: ContentOutcome) -> Arc<Host> {
    Arc::new(Host {
        bytes: Vec::new(),
        answer: Some(answer),
        asked: Mutex::default(),
    })
}

/// The view drawn over `data`: the laid out tree.
pub fn drawn(data: FormInput, host: &Arc<Host>, locale: Locale) -> RenderTree {
    let mounted = View.mount(data, ctx(host, locale));
    crate::common::layout(mounted.build(600.0, 400.0), 600.0, 400.0)
}

fn walk(tree: &RenderTree, node: LayoutNodeId, f: &mut dyn FnMut(&ElementType, LayoutNodeId)) {
    if let Some(n) = tree.get_render_node(node) {
        f(&n.element_type, node);
    }
    for child in tree.layout().children(node) {
        walk(tree, child, f);
    }
}

pub fn images(tree: &RenderTree) -> usize {
    let mut n = 0;
    let root = tree.query_by_id("picture-view").expect("the block");
    walk(tree, root, &mut |t, _| {
        n += usize::from(matches!(t, ElementType::Image(_)));
    });
    n
}

pub fn texts(tree: &RenderTree) -> Vec<String> {
    let mut out = Vec::new();
    let root = tree.query_by_id("picture-view").expect("the block");
    walk(tree, root, &mut |t, _| {
        if let ElementType::Text(t) = t {
            out.push(t.content.clone());
        }
    });
    out
}

pub fn marks(tree: &RenderTree) -> usize {
    let registry = tree.element_registry();
    let root = tree.query_by_id("picture-view").expect("the block");
    registry
        .get_descendants(root)
        .into_iter()
        .filter(|n| registry.has_class(*n, "fs-actor-mark"))
        .count()
}
