//! The anchors of a connector end: a saved edge is read back identical, absent means auto, the connector tool gives the anchors of
//! where the press and the drop were.
//!
//! Pattern: Test Double – a form over fake rows, a canvas over a recording owner.

mod form_support;
mod support;

use fs_components_canvas::tool::{Button, Overlay, Phase};
use fs_components_canvas::{
    Anchor, AnchorPoint, AnchorRules, ChannelWords, Ends, FormReading, Payload, ToolName,
};
use fs_components_form::form_read::FormRow;
use fs_kernel_types::contract_name::CheckedName;
use support::{Owner, at, canvas, key, yes};

// ---- save and read back ----

#[test]
fn a_saved_edge_with_a_fixed_anchor_is_read_back_identical_and_absent_means_auto() {
    let words = ChannelWords::standard();
    let mut input = form_support::form(false);
    input.rows[0] = FormRow::of(
        "https://example.org/a",
        &[("x", "10"), ("y", "20"), ("width", "100"), ("height", "50")],
    )
    .with_values("links", &[("links", "https://example.org/b")])
    .with_values("from-anchor", &[("from-anchor", "bottom-right")])
    .with_values("to-anchor", &[("to-anchor", "left")]);
    let reading = FormReading::of(&input, &words).expect("fits");
    let rules = AnchorRules::standard();
    let (_, ends) = &reading.ends()[0];
    assert_eq!(
        *ends,
        Ends {
            from: Anchor::Fixed(AnchorPoint::BottomRight),
            to: Anchor::Fixed(AnchorPoint::Left)
        }
    );
    // written again as the report arguments, then read back
    let wire = Payload::Connect {
        from: key("a"),
        to: key("b"),
        ends: *ends,
    }
    .arguments();
    let text = |name: &str| {
        wire.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(rules.parse_anchor(text("from-anchor")), Some(ends.from));
    assert_eq!(rules.parse_anchor(text("to-anchor")), Some(ends.to));
    // an edge without the fields is auto on both ends, and writes no anchor argument
    let plain = FormReading::of(&form_support::form(false), &words).expect("fits");
    assert_eq!(plain.ends()[0].1, Ends::default());
    let wire = Payload::Connect {
        from: key("a"),
        to: key("b"),
        ends: Ends::default(),
    }
    .arguments();
    assert!(
        wire.iter()
            .all(|(n, _)| *n != "from-anchor" && *n != "to-anchor")
    );
    // a word that is no anchor refuses the form
    input.rows[0] = FormRow::of(
        "https://example.org/a",
        &[("x", "10"), ("y", "20"), ("width", "100"), ("height", "50")],
    )
    .with_values("links", &[("links", "https://example.org/b")])
    .with_values("from-anchor", &[("from-anchor", "sideways")]);
    assert!(FormReading::of(&input, &words).is_err());
}

#[test]
fn the_connector_tool_gives_the_anchors_of_where_the_press_and_the_drop_were() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let _t = c
        .toolbox()
        .activate(&ToolName::parse("tool.connector").unwrap());
    // press in the MIDDLE of b (350,25) = auto; drop near the bottom-right corner of a (100,50) = fixed there
    let _ = c.pointer(Phase::Down, Button::Primary, at(350.0, 25.0));
    let _ = c.pointer(Phase::Drag, Button::Primary, at(98.0, 48.0));
    match c.overlay() {
        Overlay::Link {
            over: Some((item, anchor)),
            from_anchor,
            ..
        } => {
            assert_eq!(item, key("a"));
            assert_eq!(anchor, Anchor::Fixed(AnchorPoint::BottomRight));
            assert_eq!(from_anchor, Anchor::Auto);
        }
        other => panic!("{other:?}"),
    }
    let up = c.pointer(Phase::Up, Button::Primary, at(98.0, 48.0));
    assert_eq!(
        up[0].payload(),
        &Payload::Connect {
            from: key("b"),
            to: key("a"),
            ends: Ends {
                from: Anchor::Auto,
                to: Anchor::Fixed(AnchorPoint::BottomRight)
            }
        }
    );
    // a drop in the middle of a is auto
    let _ = c.pointer(Phase::Down, Button::Primary, at(350.0, 25.0));
    let up = c.pointer(Phase::Up, Button::Primary, at(50.0, 25.0));
    assert!(matches!(up[0].payload(), Payload::Connect { ends, .. } if *ends == Ends::default()));
}

/// Item `a` with two links (both to `b`) and the given anchor values per channel.
fn two_links(from: &[&str], to: &[&str]) -> Result<FormReading, fs_components_form::state::Reason> {
    let b = "https://example.org/b";
    let mut row = FormRow::of(
        "https://example.org/a",
        &[("x", "10"), ("y", "20"), ("width", "100"), ("height", "50")],
    )
    .with_values("links", &[("links", b), ("links", b)]);
    if !from.is_empty() {
        let pairs: Vec<(&str, &str)> = from.iter().map(|v| ("from-anchor", *v)).collect();
        row = row.with_values("from-anchor", &pairs);
    }
    if !to.is_empty() {
        let pairs: Vec<(&str, &str)> = to.iter().map(|v| ("to-anchor", *v)).collect();
        row = row.with_values("to-anchor", &pairs);
    }
    let mut input = form_support::form(false);
    input.rows[0] = row;
    FormReading::of(&input, &ChannelWords::standard())
}

#[test]
fn anchor_channels_absent_mean_all_auto() {
    let reading = two_links(&[], &[]).expect("fits");
    assert_eq!(reading.ends().len(), 2);
    assert!(
        reading
            .ends()
            .iter()
            .all(|(_, ends)| *ends == Ends::default())
    );
}

#[test]
fn an_anchor_channel_with_too_few_values_refuses_the_form() {
    let refused = two_links(&["left"], &[]).expect_err("one value for two links");
    assert!(format!("{refused:?}").contains("bad-anchor"));
    assert!(two_links(&[], &["left"]).is_err());
}

#[test]
fn an_anchor_channel_with_too_many_values_refuses_the_form() {
    let refused =
        two_links(&["left", "top", "right"], &[]).expect_err("three values for two links");
    assert!(format!("{refused:?}").contains("bad-anchor"));
}

#[test]
fn an_empty_value_inside_an_anchor_channel_is_auto() {
    let reading = two_links(&["", "bottom"], &["left", ""]).expect("fits");
    assert_eq!(
        reading.ends()[0].1,
        Ends {
            from: Anchor::Auto,
            to: Anchor::Fixed(AnchorPoint::Left)
        }
    );
    assert_eq!(
        reading.ends()[1].1,
        Ends {
            from: Anchor::Fixed(AnchorPoint::Bottom),
            to: Anchor::Auto
        }
    );
}
