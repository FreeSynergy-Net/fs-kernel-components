//! Our drawn icons as an adapter of the port `Icons`: the conformance kit and every built-in name found in the colour of the text.
//!
//! Pattern: none (tests).
#![cfg(feature = "conformance")]

use fs_components_styles::{
    IconLookup, IconName, IconPicture, IconSize, Icons, StyleId, builtin_icons, icons_kit,
};

use fs_components_themes::style;

#[test]
fn the_drawn_set_conforms() {
    let breaches = icons_kit::check(
        &style(StyleId::Admin).icons,
        IconName::new("folder"),
        IconName::new("folder-new"),
        IconName::new("nothing-here"),
    );
    assert_eq!(breaches, []);
}

#[test]
fn every_built_in_name_is_found_by_its_name_in_the_colour_of_the_text() {
    let set = style(StyleId::Admin).icons;
    for name in builtin_icons::all() {
        let IconLookup::Found(found) = set.icon(name, IconSize::pixels(16)) else {
            panic!("{name:?}");
        };
        assert!(found.is_exact(), "{name:?}");
        assert!(matches!(found.picture(), IconPicture::Vector(svg) if svg.takes_text_colour()));
    }
}
