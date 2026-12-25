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
use fs_components_form::empty_state::{EmptyState, EmptyValues};

use super::build_state::BuildState;
use crate::icon::Tone;
use crate::icon::icon;

/// Draws the surface from displayed values; a click on an action gives its NAME to `on_action` (the caller decides what runs). The
/// first action is the main one (primary), the others are secondary. This is the one drawing code: the model builds through it.
pub fn draw_values(values: &EmptyValues, on_action: Arc<dyn Fn(&str) + Send + Sync>) -> Div {
    let id = values.id.as_str();
    let mut root = div().id(id).class("fs-empty");
    if let Some(glyph) = values.glyph {
        root = root.child(
            div()
                .class("fs-empty-icon")
                .child(icon(glyph, 32.0, Tone::Muted)),
        );
    }
    root = root.child(
        text(values.title.clone())
            .id(format!("{id}-title"))
            .class("fs-empty-title"),
    );
    if let Some(line) = &values.text {
        root = root.child(
            text(line.clone())
                .id(format!("{id}-text"))
                .class("fs-empty-text"),
        );
    }
    let first = values.main.as_deref();
    let mut row = div().class("fs-empty-actions");
    for (n, (name, label)) in values.actions.iter().enumerate() {
        let key = if Some(name.as_str()) == first {
            format!("{id}-action")
        } else {
            format!("{id}-action-{name}")
        };
        let variant = if n == 0 {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        };
        let (act, said) = (Arc::clone(&on_action), name.clone());
        row = row.child(
            ButtonBuilder::with_key(key.clone(), label.clone())
                .variant(variant)
                .on_click(move |_| act(&said))
                .build_component()
                .id(&key),
        );
    }
    if values.actions.is_empty() {
        root
    } else {
        root.child(row)
    }
}

impl BuildState for EmptyState {
    fn build(&self) -> Div {
        let handlers: Vec<(String, _)> = self
            .offered()
            .map(|a| (a.name().to_owned(), Arc::clone(a.handler())))
            .collect();
        draw_values(
            &self.values(),
            Arc::new(move |name| {
                if let Some((_, act)) = handlers.iter().find(|(n, _)| n == name) {
                    act();
                }
            }),
        )
    }
}
