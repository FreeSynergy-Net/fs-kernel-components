//! The list of a choice drawn in a popover: a search field over the candidates `Picks` answers, and the entries of the page(s).
//!
//! Pattern: Adapter over our own `Listbox`, `SearchField` and `Popover`; the state is the `Picks` of [`ChoiceInput`].

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_form::component::ItemKey;
use fs_components_widgets::listbox::{Listbox, Opt};
use fs_components_widgets::popover::{Labels as PopoverLabels, Popover};

use super::{ChoiceInput, Look};

impl ChoiceInput {
    /// Every candidate the typed text leaves, page after page.
    pub(super) fn candidates(&self) -> Vec<ItemKey> {
        let mut found = Vec::new();
        let mut from = None;
        loop {
            let page = self.inner.picks.candidates(from.as_ref());
            found.extend(page.items);
            match page.next {
                Some(next) if from.as_ref() != Some(&next) => from = Some(next),
                _ => return found,
            }
        }
    }

    fn word_of(item: &ItemKey) -> Option<&str> {
        match item {
            ItemKey::Choice(word) => Some(word.as_str()),
            ItemKey::Record(_) => None,
        }
    }

    pub(super) fn list(&self) -> Div {
        let name = self.inner.name.clone();
        let pop = Popover::new(
            &PopoverLabels::default(),
            &self.inner.say.say("field.choice"),
        )
        .id(&name);
        let trigger_on = self.clone();
        let content_on = self.clone();
        let content_pop = pop.clone();
        div().child(pop.build(
            move || {
                let text = trigger_on.text();
                let label = if text.is_empty() {
                    String::new()
                } else {
                    trigger_on.label_of(&text)
                };
                let look = trigger_on.inner.look;
                let (s, pal) = (look.style, look.palette());
                div()
                    .id(format!("{}-trigger", trigger_on.inner.name))
                    .attr("tabindex", "0")
                    .attr("role", "button")
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w(260.0)
                    .h(s.heights.control)
                    .px(s.spacing.s)
                    .rounded(s.radii.control)
                    .border(1.0, Look::color(pal.border))
                    .bg(Look::color(pal.field))
                    .child(look.text(label, s.text.body, pal.text))
                    .child(look.text("\u{25BE}", s.text.body, pal.text_weak))
            },
            move || {
                let this = content_on.clone();
                let pop = content_pop.clone();
                let mut content = div().flex_col();
                if let Some(search) = &content_on.inner.search {
                    let submit = content_on.clone();
                    let closer = content_pop.clone();
                    let search = search.clone().on_submit(Arc::new(move || {
                        // Enter takes the first entry the typed text leaves
                        if let Some(word) = submit.candidates().first().and_then(Self::word_of) {
                            submit.chosen(word);
                            closer.close();
                        }
                    }));
                    content = content.child(search.build());
                }
                content.child(content_on.inner.live.region("choices", move || {
                    let (on, pop) = (this.clone(), pop.clone());
                    let opts: Vec<Opt> = this
                        .candidates()
                        .iter()
                        .filter_map(Self::word_of)
                        .map(|k| Opt::new(k, this.label_of(k)))
                        .collect();
                    let list = Listbox::new(opts)
                        .id(&format!("{}-list", this.inner.name))
                        .name(&this.inner.say.say("field.choice"))
                        .on_change(move |picked| {
                            if let Some(k) = picked.first() {
                                on.chosen(k);
                            }
                            pop.close();
                        });
                    div().child(list.build())
                }))
            },
        ))
    }
}
