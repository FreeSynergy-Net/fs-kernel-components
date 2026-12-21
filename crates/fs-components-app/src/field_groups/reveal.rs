//! `reveal`: where a refused submit is: the line that names the empty fields, the first field at fault, the keyboard to its input.
//!
//! Pattern: Visitor in small (the tree is walked in drawing order; the input takes the keyboard itself, by its `Body`).

use std::sync::atomic::Ordering;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;

use super::groups::FieldGroups;
use super::input::{Body, ValueInput};
use super::state::{entries, lock};

impl FieldGroups {
    /// The sentence for the whole dialog is placed by the owner ([`FieldGroups::general_line`]), where it cannot scroll away.
    #[must_use]
    pub(crate) fn general_apart(mut self) -> Self {
        self.apart = true;
        self
    }

    /// That place: empty while there is nothing to say; it draws again with the groups.
    pub(crate) fn general_line(&self) -> Div {
        let this = self.clone();
        div().w_full().child(self.ctx.live.view("general", move || {
            this.said_general().map_or_else(div, |line| {
                div()
                    .w_full()
                    .class("fs-ask-general")
                    .child(this.general_text(line))
            })
        }))
    }

    pub(super) fn general_text(
        &self,
        line: String,
    ) -> impl blinc_layout::prelude::ElementBuilder + use<> {
        text(line)
            .class("fs-ask-problem")
            .id(format!("{}-general", self.id))
    }

    /// Name the required fields that are empty, by their labels, as the sentence for the whole dialog.
    pub(crate) fn say_missing(&self) {
        let labels: Vec<String> = entries(&self.nodes)
            .iter()
            .filter(|e| e.is_missing())
            .map(|e| e.field.label.clone())
            .collect();
        if !labels.is_empty() {
            *lock(&self.general) = Some(self.ctx.words.missing(&labels));
            self.ctx.live.refresh_now();
        }
    }

    /// The first field, in drawing order, that has a problem or a refusal to say: its input gets the keyboard and its element id is
    /// returned, for the dialog to scroll to. `None`: no field is at fault (the sentence, if any, is the one for the whole dialog).
    pub fn reveal_first(&self) -> Option<String> {
        let checked = self.checked.load(Ordering::Relaxed);
        let entry = entries(&self.nodes).into_iter().find(|e| {
            !e.field.hidden
                && (lock(&e.refusal).is_some() || (checked && e.problem(&self.ctx).is_some()))
        })?;
        let input = {
            let inputs = lock(&entry.inputs);
            inputs
                .iter()
                .find(|i| i.problem(&self.ctx).is_some())
                .or_else(|| inputs.first())
                .cloned()
        };
        if let (None, Some(input)) = (&entry.field.locked, input) {
            input.focus();
        }
        Some(entry.id.clone())
    }
}

impl ValueInput {
    /// The keyboard to this input. The choices, the person picker and the kinds of time have no line to type in: the dialog only
    /// scrolls to them.
    fn focus(&self) {
        match &self.body {
            Body::Field(f) => f.focus(),
            Body::Plain(line) => line.focus(),
            Body::Choice(_)
            | Body::Swatch(_)
            | Body::Person(_)
            | Body::When(_)
            | Body::Secret(_) => {}
        }
    }
}
