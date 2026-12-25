//! `partial-notice` (the drawing): the note above a result that is not whole: "2 of 9 could not be shown", the names of what is missing and
//! an action to try those again. The model is
//! `fs_components_form::partial_notice::PartialNotice`.
//!
//! Pattern: Adapter (the [`BuildState`] of the model). A warning, never an error: what is there is shown and usable. Every missing name is listed (the
//! caller passes the few that matter; a long list is its choice).

use std::sync::Arc;

use blinc_cn::components::button::{ButtonBuilder, ButtonSize, ButtonVariant};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;

use fs_components_form::partial_notice::PartialNotice;

use super::STROKE;
use super::build_state::BuildState;
use super::severity::Severity;
use crate::icon::{Tone, icon_stroked};

impl BuildState for PartialNotice {
    fn build(&self) -> Div {
        let id = self.id_prefix();
        let mut list = div().class("fs-partial-list");
        for name in self.missing() {
            list = list.child(text(name.clone()).class("fs-partial-item"));
        }
        let words = div()
            .class("fs-partial-words")
            .child(
                text(self.lead().to_owned())
                    .id(format!("{id}-text"))
                    .class("fs-partial-text"),
            )
            .child(list);
        let mut root = div()
            .id(id)
            .class("fs-partial")
            .attr("role", Severity::Warn.role())
            .child(div().class("fs-partial-icon").child(icon_stroked(
                Severity::Warn.glyph(),
                18.0,
                Tone::Normal,
                Some(STROKE),
            )))
            .child(words);
        if let Some((label, act)) = self.retry_action() {
            let act = Arc::clone(act);
            let key = format!("{id}-action");
            root = root.child(
                ButtonBuilder::with_key(key.clone(), label.to_owned())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small)
                    .on_click(move |_| act())
                    .build_component()
                    .id(&key),
            );
        }
        root
    }
}
