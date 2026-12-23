//! `message-thread`: a link is plain text in every body; no remote resource is loaded on its own; a picture is a box until the reader
//! asks, and then only the host's content port gives it (by reference); the length of a body is bounded by data under a floor.
//!
//! Mutants (each must turn a test red):
//! - a link in a plain body is drawn as a control (role `link`, an attribute `href`)         -> `a_link_is_plain_text_in_a_plain_body`
//! - a markdown link (`javascript:`) is drawn as a control or dropped from the text          -> `a_link_is_plain_text_in_markdown`
//! - a markdown image is drawn (an image element), or the host is asked for its address      -> `a_remote_image_in_markdown_loads_nothing`
//! - the picture of a message is asked of the host while the reader has not asked            -> `a_picture_is_a_box_until_the_reader_asks`
//! - the click does not open the picture, or opens every picture                             -> `a_picture_is_a_box_until_the_reader_asks`
//! - the picture is fetched by its text (an address) and not by its reference                -> `a_picture_that_is_no_reference_never_reaches_the_host`
//! - a long body is drawn whole without "show more"                                          -> `a_long_body_is_cut_until_the_reader_asks`
//! - the cap of the data is not cut down to the ceiling of the code                          -> `data_cannot_raise_the_caps_above_the_ceiling`
//! - a body longer than the hard cap is drawn whole after "show more"                        -> `a_body_over_the_hard_cap_is_cut_even_when_opened`

mod common;
mod thread_support;

use blinc_layout::prelude::RenderTree;
use common::{Input, layout, serial};
use fs_components_widgets::message_thread::{
    Body, CEILING_COLLAPSED, CEILING_EXCERPT, CEILING_SHOWN, Rest, ThreadLimits,
};
use thread_support::{ANNA, KNOWN, drawn, host, images, input, mount, msg, texts};

/// No element of the tree is a link or has an address.
fn links(tree: &RenderTree) -> usize {
    let registry = tree.element_registry();
    let root = tree.query_by_id("message-thread").expect("the block");
    registry
        .get_descendants(root)
        .into_iter()
        .filter(|n| {
            registry.attribute(*n, "role").as_deref() == Some("link")
                || registry.attribute(*n, "href").is_some()
        })
        .count()
}

fn body(text: &str, media_type: &str) -> fs_components_form::form_read::FormInput {
    input(vec![msg(
        "a",
        &[
            ("author", ANNA),
            ("body", text),
            ("body-media-type", media_type),
        ],
    )])
}

#[test]
fn a_link_is_plain_text_in_a_plain_body() {
    let _one = serial();
    let h = host(&[]);
    let tree = drawn(
        body(
            "see javascript:alert(1) and https://example.org/x",
            "text/plain",
        ),
        &h,
        0,
    );
    assert_eq!(links(&tree), 0);
    assert!(
        texts(&tree)
            .iter()
            .any(|t| t == "see javascript:alert(1) and https://example.org/x")
    );
    assert!(h.asked.lock().unwrap().is_empty());
}

#[test]
fn a_link_is_plain_text_in_markdown() {
    let _one = serial();
    let h = host(&[]);
    let tree = drawn(
        body(
            "a [click](javascript:alert(1)) and <https://example.org>",
            "text/markdown",
        ),
        &h,
        0,
    );
    assert_eq!(links(&tree), 0);
    let all = texts(&tree).join("");
    assert!(all.contains("javascript:alert(1)"), "{all}");
    assert!(all.contains("click"), "{all}");
}

#[test]
fn a_remote_image_in_markdown_loads_nothing() {
    let _one = serial();
    let h = host(&[]);
    let tree = drawn(
        body("![tracker](https://evil.example/p.png)", "text/markdown"),
        &h,
        0,
    );
    assert_eq!(images(&tree), 0, "an image element would load the address");
    assert!(h.asked.lock().unwrap().is_empty());
    assert!(texts(&tree).join("").contains("https://evil.example/p.png"));
}

#[test]
fn a_picture_is_a_box_until_the_reader_asks() {
    let _one = serial();
    let h = host(&[]);
    let data = input(vec![
        msg(
            "a",
            &[
                ("author", ANNA),
                ("media", KNOWN),
                ("media-type", "image/png"),
            ],
        ),
        msg(
            "b",
            &[
                ("author", ANNA),
                ("media", KNOWN),
                ("media-type", "image/png"),
            ],
        ),
    ]);
    let shown = mount(data, &h, 0);
    let mut tree = layout(shown.build(600.0, 800.0), 600.0, 800.0);
    assert_eq!(images(&tree), 0, "nothing is loaded on its own");
    assert!(h.asked.lock().unwrap().is_empty(), "the host was not asked");
    assert!(texts(&tree).contains(&"Show the picture".to_owned()));
    // The reader presses the box of message a only.
    Input::new().click(&mut tree, "message-thread-picture-ask-a");
    let again = layout(shown.build(600.0, 800.0), 600.0, 800.0);
    let asked = h.asked.lock().unwrap().clone();
    assert!(!asked.is_empty(), "the press opened the picture");
    assert!(
        asked.iter().all(|a| a == KNOWN),
        "only by reference: {asked:?}"
    );
    assert_eq!(images(&again), 1, "only the picture of a");
}

#[test]
fn a_picture_that_is_no_reference_never_reaches_the_host() {
    let _one = serial();
    let h = host(&[]);
    let data = input(vec![msg(
        "a",
        &[("author", ANNA), ("media", "not a reference")],
    )]);
    let shown = mount(data, &h, 0);
    let mut tree = layout(shown.build(600.0, 800.0), 600.0, 800.0);
    Input::new().click(&mut tree, "message-thread-picture-ask-a");
    let again = layout(shown.build(600.0, 800.0), 600.0, 800.0);
    assert!(h.asked.lock().unwrap().is_empty());
    assert_eq!(images(&again), 0);
    assert!(texts(&again).contains(&"The picture cannot be loaded here.".to_owned()));
}

#[test]
fn a_long_body_is_cut_until_the_reader_asks() {
    let _one = serial();
    let limits = ThreadLimits::standard();
    let long = "y".repeat(limits.collapsed() + 50);
    let h = host(&[]);
    let shown = mount(body(&long, "text/plain"), &h, 0);
    let mut tree = layout(shown.build(600.0, 800.0), 600.0, 800.0);
    assert!(texts(&tree).contains(&"Show more".to_owned()));
    assert!(texts(&tree).iter().all(|t| t.len() <= limits.collapsed()));
    Input::new().click(&mut tree, "message-thread-more-a");
    let again = layout(shown.build(600.0, 800.0), 600.0, 800.0);
    assert!(!texts(&again).contains(&"Show more".to_owned()));
    assert!(texts(&again).contains(&long));
}

#[test]
fn a_body_over_the_hard_cap_is_cut_even_when_opened() {
    let limits = ThreadLimits::parse(
        "[message]\ncollapsed_chars = 10\nshown_chars = 20\nexcerpt_chars = 5\n",
    )
    .expect("limits");
    let text = "z".repeat(30);
    let opened = Body::of(&text, "text/plain", &limits, true);
    assert_eq!(opened, Body::Plain("z".repeat(20), Rest::Cut));
    assert_eq!(
        Body::of(&text[..15], "text/plain", &limits, false),
        Body::Plain("z".repeat(10), Rest::Collapsed)
    );
    assert_eq!(
        Body::of(&text[..15], "text/plain", &limits, true),
        Body::Plain("z".repeat(15), Rest::Whole)
    );
}

#[test]
fn data_cannot_raise_the_caps_above_the_ceiling() {
    let huge = ThreadLimits::parse(
        "[message]\ncollapsed_chars = 99999999\nshown_chars = 99999999\nexcerpt_chars = 99999999\n",
    )
    .expect("limits");
    assert_eq!(huge.shown(), CEILING_SHOWN);
    assert_eq!(huge.collapsed(), CEILING_COLLAPSED);
    assert_eq!(huge.excerpt(), CEILING_EXCERPT);
    // a collapsed length above the shown one is cut down to it
    let odd = ThreadLimits::parse(
        "[message]\ncollapsed_chars = 50\nshown_chars = 20\nexcerpt_chars = 5\n",
    )
    .expect("limits");
    assert_eq!(odd.collapsed(), 20);
    for bad in [
        "[message]\ncollapsed_chars = 0\nshown_chars = 1\nexcerpt_chars = 1\n",
        "[message]\nshown_chars = 1\nexcerpt_chars = 1\n",
        "[message]\ncollapsed_chars = -3\nshown_chars = 1\nexcerpt_chars = 1\n",
        "not toml =",
    ] {
        assert!(ThreadLimits::parse(bad).is_err(), "{bad}");
    }
    let shipped = ThreadLimits::standard();
    assert!(shipped.collapsed() <= shipped.shown());
}
