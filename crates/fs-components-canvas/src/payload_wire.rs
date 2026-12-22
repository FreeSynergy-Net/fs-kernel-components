//! The wire form of what a command carries.
//!
//! Pattern: Adapter (value to wire) – turns the content of a command into named text arguments, once, at the edge to the form
//! action; the consumer parses them again into its exact objects. Frame arguments are the ones of [`crate::Frame::arguments`].

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Bounds, Offset};
use fs_kernel_types::contract_name::CheckedName;

use crate::{AnchorRules, Ends, Payload, Placement, Target};

/// The words of the arguments besides the frame ones (see [`crate::frame_arg`]).
pub mod payload_arg {
    /// An item (may repeat).
    pub const ITEM: &str = "item";
    /// The start item of a connector.
    pub const FROM: &str = "from";
    /// The end item of a connector.
    pub const TO: &str = "to";
    /// How the start end of a connector is held: an anchor word; absent = auto.
    pub const FROM_ANCHOR: &str = "from-anchor";
    /// How the end end of a connector is held: an anchor word; absent = auto.
    pub const TO_ANCHOR: &str = "to-anchor";
    /// What a connector means.
    pub const KIND: &str = "kind";
    /// A selected connector: its start item.
    pub const CONNECTOR_FROM: &str = "connector-from";
    /// A selected connector: its end item.
    pub const CONNECTOR_TO: &str = "connector-to";
    /// A step across.
    pub const DX: &str = "dx";
    /// A step down.
    pub const DY: &str = "dy";
    /// Front or back.
    pub const ORDER: &str = "order";
    /// Left edge.
    pub const X: &str = "x";
    /// Top edge.
    pub const Y: &str = "y";
    /// Width.
    pub const WIDTH: &str = "width";
    /// Height.
    pub const HEIGHT: &str = "height";
    /// The layer.
    pub const LAYER: &str = "layer";
}

type Wire = Vec<(&'static str, String)>;

fn item(key: &ItemKey) -> (&'static str, String) {
    (payload_arg::ITEM, key.as_text())
}

fn target(target: &Target) -> Wire {
    match target {
        Target::Item(key) => vec![item(key)],
        Target::Connector(edge) => vec![
            (payload_arg::CONNECTOR_FROM, edge.from.as_text()),
            (payload_arg::CONNECTOR_TO, edge.to.as_text()),
        ],
    }
}

/// The anchor arguments of a connector: only an end that is held at a point is named (absent = auto).
fn anchors(ends: Ends) -> Wire {
    let rules = AnchorRules::shared();
    [
        (payload_arg::FROM_ANCHOR, ends.from),
        (payload_arg::TO_ANCHOR, ends.to),
    ]
    .into_iter()
    .filter_map(|(name, anchor)| rules.word_of(anchor).map(|word| (name, word.to_owned())))
    .collect()
}

fn step(by: Offset) -> Wire {
    vec![
        (payload_arg::DX, by.dx().get().to_string()),
        (payload_arg::DY, by.dy().get().to_string()),
    ]
}

fn corners(bounds: &Bounds) -> Wire {
    use crate::frame_arg;
    vec![
        (frame_arg::X1, bounds.min().x().get().to_string()),
        (frame_arg::Y1, bounds.min().y().get().to_string()),
        (frame_arg::X2, bounds.max().x().get().to_string()),
        (frame_arg::Y2, bounds.max().y().get().to_string()),
    ]
}

/// The whole frame of an item: `item`, `x`, `y`, `width`, `height` (what `move` and `resize` report).
pub(crate) fn frame_of(key: &ItemKey, place: &Placement) -> Wire {
    std::iter::once(item(key))
        .chain(placed_box(place))
        .collect()
}

fn placed_box(place: &Placement) -> Wire {
    let mut wire = placed(place);
    wire.pop();
    wire
}

fn placed(place: &Placement) -> Wire {
    vec![
        (payload_arg::X, place.origin().x().get().to_string()),
        (payload_arg::Y, place.origin().y().get().to_string()),
        (payload_arg::WIDTH, place.width().get().to_string()),
        (payload_arg::HEIGHT, place.height().get().to_string()),
        (payload_arg::LAYER, place.layer().get().to_string()),
    ]
}

impl Payload {
    /// The named text arguments of the form action for this content (numbers as the shortest text that reads back to the same
    /// value). The ONE other place besides the command handler that looks at the shape of a payload.
    #[must_use]
    pub fn arguments(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Pick(targets) => targets.iter().flat_map(target).collect(),
            Self::Within(bounds) => corners(bounds),
            Self::Move { items, by } => items.iter().map(item).chain(step(*by)).collect(),
            Self::Resize { item: key, by } => std::iter::once(item(key)).chain(step(*by)).collect(),
            Self::Order { item: key, to } => {
                vec![item(key), (payload_arg::ORDER, to.as_str().to_owned())]
            }
            Self::Connect { from, to, ends } => {
                let mut wire = vec![
                    (payload_arg::FROM, from.as_text()),
                    (payload_arg::TO, to.as_text()),
                ];
                wire.extend(anchors(*ends));
                wire
            }
            Self::Connector { edge, ends } => {
                let mut wire = vec![
                    (payload_arg::FROM, edge.from.as_text()),
                    (payload_arg::TO, edge.to.as_text()),
                    (payload_arg::KIND, edge.kind.as_str().to_owned()),
                ];
                wire.extend(anchors(*ends));
                wire
            }
            Self::Note(place) => placed(place),
            Self::Frame(frame) => frame.arguments(),
            Self::About(of) => target(of),
            Self::Pan(by) => step(*by),
        }
    }
}
