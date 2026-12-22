//! What a canvas reads from its form.
//!
//! Pattern: Adapter (wire to objects) – the ONE place that turns the channels of a form into items, connectors and served frame
//! kinds. Text becomes objects here, once, with the check inside; a form that does not fit is refused whole.

use fs_components_form::capability::Edge;
use fs_components_form::component::ItemKey;
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::state::Reason;
use fs_components_form::view2d::{Point, Span};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Reference};

use crate::{
    AnchorRules, CanvasLimits, ChannelWords, Ends, FrameKind, FrameKindDecl, FrameRule, IconName,
    Layer, Placement,
};

fn refused(why: &str) -> Reason {
    Reason::refused(422, why)
}

/// Pattern: Value Object – one item row: where it lies and what it looks like.
#[derive(Clone, Debug, PartialEq)]
pub struct FormItem {
    key: ItemKey,
    place: Placement,
    label: String,
    body: Option<String>,
    shape: Option<FrameKind>,
    rising: bool,
}

impl FormItem {
    /// The key.
    #[must_use]
    pub fn key(&self) -> &ItemKey {
        &self.key
    }

    /// The place.
    #[must_use]
    pub fn place(&self) -> Placement {
        self.place
    }

    /// The words on a card or note (empty for a drawn shape).
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The line below the title, if any.
    #[must_use]
    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// The kind of a drawn shape; `None` = a card.
    #[must_use]
    pub fn shape(&self) -> Option<&FrameKind> {
        self.shape.as_ref()
    }

    /// Whether a segment runs upward to the right.
    #[must_use]
    pub fn rising(&self) -> bool {
        self.rising
    }
}

/// Pattern: Value Object – one read of the form: items, connectors and the frame kinds the module serves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormReading {
    items: Vec<FormItem>,
    edges: Vec<Edge>,
    ends: Vec<(Edge, Ends)>,
    kinds: Vec<FrameKindDecl>,
}

impl FormReading {
    /// Read `form` through the channel words `words`.
    ///
    /// # Errors
    /// A [`Reason`] when a row lacks a number, a key twice, a link names no item or a kind has no rule: nothing is taken.
    pub fn of(form: &FormInput, words: &ChannelWords) -> Result<Self, Reason> {
        let mut reading = Self::default();
        let link_kind = CanvasLimits::standard().kind().clone();
        for row in &form.rows {
            if row.get(&words.rule).is_some() {
                reading.kinds.extend(kind_of(row, words));
            } else {
                let item = item_of(row, words)?;
                if reading.items.iter().any(|seen| seen.key == item.key) {
                    return Err(refused("duplicate-item"));
                }
                reading.items.push(item);
            }
        }
        for row in form.rows.iter().filter(|r| r.get(&words.rule).is_none()) {
            let from = key_of(&row.key)?;
            let links = row.all(&words.links);
            let starts = row.all(&words.from_anchors);
            let finishes = row.all(&words.to_anchors);
            // Parallel to `links` by index: absent, or exactly one value per link; anything else refuses the whole form.
            if [&starts, &finishes]
                .iter()
                .any(|held| !held.is_empty() && held.len() != links.len())
            {
                return Err(refused(&words.bad_anchor));
            }
            for (index, text) in links.into_iter().enumerate() {
                let to = key_of(text)?;
                if !reading.items.iter().any(|seen| seen.key == to) {
                    return Err(refused("link-to-nothing"));
                }
                let anchor = |held: &[&str]| {
                    AnchorRules::shared()
                        .parse_anchor(held.get(index).copied())
                        .ok_or_else(|| refused(&words.bad_anchor))
                };
                let edge = Edge {
                    from: from.clone(),
                    to,
                    kind: link_kind.clone(),
                };
                let ends = Ends {
                    from: anchor(&starts)?,
                    to: anchor(&finishes)?,
                };
                reading.ends.push((edge.clone(), ends));
                reading.edges.push(edge);
            }
        }
        Ok(reading)
    }

    /// The items with their placements, as the canvas takes them.
    #[must_use]
    pub fn placed(&self) -> Vec<(ItemKey, Placement)> {
        self.items
            .iter()
            .map(|item| (item.key.clone(), item.place))
            .collect()
    }

    /// The items.
    #[must_use]
    pub fn items(&self) -> &[FormItem] {
        &self.items
    }

    /// The connectors.
    #[must_use]
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// The ends of every connector (both `Auto` where the form names no anchor).
    #[must_use]
    pub fn ends(&self) -> &[(Edge, Ends)] {
        &self.ends
    }

    /// The frame kinds the module serves (none = no frame tools).
    #[must_use]
    pub fn kinds(&self) -> &[FrameKindDecl] {
        &self.kinds
    }
}

fn key_of(text: &str) -> Result<ItemKey, Reason> {
    Reference::parse(text)
        .map(ItemKey::Record)
        .map_err(|_| refused("bad-item-key"))
}

fn number(row: &FormRow, channel: &str) -> Result<f64, Reason> {
    row.get(channel)
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .ok_or_else(|| refused("bad-number"))
}

fn item_of(row: &FormRow, words: &ChannelWords) -> Result<FormItem, Reason> {
    let point = Point::new(number(row, &words.x)?, number(row, &words.y)?)
        .map_err(|_| refused("bad-number"))?;
    let span = |channel: &str| Span::new(number(row, channel)?).map_err(|_| refused("bad-size"));
    let layer = match row.get(&words.layer) {
        None => 0,
        Some(text) => text
            .trim()
            .parse::<i32>()
            .map_err(|_| refused("bad-layer"))?,
    };
    let shape = row
        .get(&words.shape)
        .map(|text| FrameKind::parse(text).map_err(|_| refused("bad-shape")))
        .transpose()?;
    Ok(FormItem {
        key: key_of(&row.key)?,
        place: Placement::new(
            point,
            span(&words.width)?,
            span(&words.height)?,
            Layer::new(layer),
        ),
        label: row.get(&words.label).unwrap_or_default().to_owned(),
        body: row.get(&words.body).map(str::to_owned),
        shape,
        rising: row.get(&words.rising) == Some("true"),
    })
}

/// The kind of a kind row; a kind with another rule than `box` or `segment`, or without a name or with a bad icon name, is
/// dropped (the other kinds stay).
fn kind_of(row: &FormRow, words: &ChannelWords) -> Option<FrameKindDecl> {
    let kind = FrameKind::parse(row.get(&words.kind)?).ok()?;
    let rule = FrameRule::parse(row.get(&words.rule)?)?;
    let decl = FrameKindDecl::new(kind, rule);
    match row.get(&words.icon) {
        None => Some(decl),
        Some(icon) => Some(decl.with_icon(IconName::parse(icon).ok()?)),
    }
}
