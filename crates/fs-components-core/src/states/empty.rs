//! `empty-state` (the drawing): what a list or a page shows when there is nothing: a glyph, a title, a line of text, optionally actions. The model is
//! `fs_components_form::empty_state::EmptyState`.
//!
//! Pattern: Adapter (the [`BuildState`] of the model). The words are the caller's; the surface knows none. Several
//! actions stand in the order they were added (the first is the main one); an action that `needs` a scope is offered only while the
//! page scope has a choice for it (a task needs a board), otherwise it is not drawn at all (no disabled button, no noise).

use std::sync::Arc;

use blinc_cn::components::button::{ButtonBuilder, ButtonVariant};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_form::empty_state::EmptyState;

use super::build_state::BuildState;
use crate::icon::Tone;
use crate::icon::icon;

impl BuildState for EmptyState {
    fn build(&self) -> Div {
        let id = self.id_prefix();
        let mut root = div().id(id).class("fs-empty");
        if let Some(glyph) = self.glyph_name() {
            root = root.child(
                div()
                    .class("fs-empty-icon")
                    .child(icon(glyph, 32.0, Tone::Muted)),
            );
        }
        root = root.child(
            text(self.title().to_owned())
                .id(format!("{id}-title"))
                .class("fs-empty-title"),
        );
        if let Some(line) = self.line() {
            root = root.child(
                text(line.to_owned())
                    .id(format!("{id}-text"))
                    .class("fs-empty-text"),
            );
        }
        let first = self.main_action();
        let mut row = div().class("fs-empty-actions");
        let mut any = false;
        for (n, action) in self.offered().enumerate() {
            let act = Arc::clone(action.handler());
            // the main action is the first one added, also when it is not offered; the id of the first stays `<id>-action`
            let key = if Some(action.name()) == first {
                format!("{id}-action")
            } else {
                format!("{id}-action-{}", action.name())
            };
            let variant = if n == 0 {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            };
            row = row.child(
                ButtonBuilder::with_key(key.clone(), action.label().to_owned())
                    .variant(variant)
                    .on_click(move |_| act())
                    .build_component()
                    .id(&key),
            );
            any = true;
        }
        if any {
            root = root.child(row);
        }
        root
    }
}
