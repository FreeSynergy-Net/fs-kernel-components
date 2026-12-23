//! What the block reads from the rows it is given: the messages in time order, with the day lines and the unread line between them.
//!
//! Pattern: Adapter (the rows of `rows` in, a [`Reading`] out) with a small State ([`Shown`]). The order is the order of `sent`
//! (a message with no readable moment comes after those that have one, in the order the source gave); a day line stands where the
//! day of the VIEWER's zone changes.

use fs_components_form::form_read::FormInput;
use fs_components_form::load_state::Load;
use fs_components_form::{
    form_view::DrawCtx,
    viewer::{UtcOffset, Viewer},
};

use super::day::{Day, instant};
use super::limits::ThreadLimits;
use super::message::{Message, SENT, UNREAD_FROM};
use super::state::Opened;

/// What the thread shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Shown {
    /// The source is still being read and there is nothing yet.
    Busy,
    /// There is nothing to show: the empty-state word.
    Empty,
    /// The messages could not be read; the reason in the reader's words.
    Failed(String),
    /// The messages.
    Messages,
}

/// One line of the thread.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// The heading of a day.
    Day(String),
    /// The line before the first unread message.
    Unread,
    /// A message.
    Message(Message),
}

/// The thread as the block draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// What is shown.
    pub shown: Shown,
    /// Some of the messages did not arrive (said above the messages).
    pub partial: bool,
    /// The lines, in order.
    pub items: Vec<Item>,
}

impl Reading {
    /// The reading of `input` with nothing opened and the standard limits.
    pub fn of(input: &FormInput, ctx: &DrawCtx) -> Self {
        Self::within(input, ctx, &ThreadLimits::standard(), &Opened::default())
    }

    /// The same under other limits and with what the reader opened.
    pub fn within(
        input: &FormInput,
        ctx: &DrawCtx,
        limits: &ThreadLimits,
        opened: &Opened,
    ) -> Self {
        let partial = matches!(input.load, Load::Partial { .. });
        if input.rows.is_empty() {
            let shown = match &input.load {
                Load::Loading => Shown::Busy,
                Load::Failed(reason) => Shown::Failed(reason.clone()),
                _ => Shown::Empty,
            };
            return Self {
                shown,
                partial,
                items: Vec::new(),
            };
        }
        let offset = ctx.viewer.as_ref().map_or(UtcOffset::UTC, Viewer::offset);
        let unread = input.rows.iter().find_map(|r| r.get(UNREAD_FROM));
        let mut ordered: Vec<_> = input
            .rows
            .iter()
            .map(|row| (row.get(SENT).and_then(instant), row))
            .collect();
        // `None` sorts after every moment; the sort is stable, so equal moments keep the order of the source.
        ordered.sort_by_key(|(at, _)| at.map_or((true, 0), |t| (false, t)));
        let mut items = Vec::new();
        let mut last: Option<Day> = None;
        for (at, row) in ordered {
            let day = at.and_then(|t| Day::of(t, offset));
            if let Some(day) = day.filter(|d| last != Some(*d)) {
                items.push(Item::Day(day.title(ctx)));
                last = Some(day);
            }
            if unread == Some(row.key.as_str()) {
                items.push(Item::Unread);
            }
            items.push(Item::Message(Message::of(row, input, ctx, limits, opened)));
        }
        Self {
            shown: Shown::Messages,
            partial,
            items,
        }
    }
}
