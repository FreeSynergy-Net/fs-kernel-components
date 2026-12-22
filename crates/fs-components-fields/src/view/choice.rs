//! Input of the type `choice`: one entry of a fixed list, drawn as a segmented control for a few entries and as a list in a popover
//! for more (the same block `field-choice`, the count is a state of it, not a second building block).
//!
//! Pattern: Adapter over our own `Segmented` (up to [`SEGMENTS_UP_TO`] entries) and `Listbox` in a `Popover` (more); Observer
//! (`Live`) for the question under it. What is chosen and what was typed live in ONE `Picks` of the capability `ChoosesFrom`
//! (CV-15) over a fixed-list `Candidates`: typing in the search field of the list narrows the entries, the inside (segments,
//! list) only draws what `Picks` answers and tells it what was chosen, so it can be swapped. The labels are `<label>.<key>` through [`Say`] (ADR 0057); a list with no entry is NOT
//! drawn as a greyed control: the field says so in words (ADR 0097: no silent grey).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_types::Choice;
use fs_kernel_types::value_kind::Written;

use blinc_layout::div::{Div, div};
use fs_components_form::capability::{FixedCandidates, Pick, Picks};
use fs_components_form::component::ItemKey;
use fs_components_primitives::SearchField;
use fs_components_widgets::Element;
use fs_components_widgets::live::Live;

use super::{Look, Say};

mod list;
use crate::controls::Segmented;
use crate::kinds::check_choice;

/// Up to this many entries the choice is a segmented control; more are a list in a popover.
pub const SEGMENTS_UP_TO: usize = 5;

type OnChange = Arc<dyn Fn(&str) + Send + Sync>;

struct Inner {
    look: Look,
    say: Arc<dyn Say>,
    label: String,
    keys: Vec<String>,
    value: Mutex<String>,
    picks: Arc<Picks>,
    search: Option<SearchField>,
    touched: AtomicBool,
    live: Live,
    name: String,
    on_change: Option<OnChange>,
}

/// The input of a `choice` field. Make it once per field and keep it; call [`ChoiceInput::build`] each time the form is drawn.
#[derive(Clone)]
pub struct ChoiceInput {
    inner: Arc<Inner>,
}

impl ChoiceInput {
    /// A choice of `keys` (the entries, in order) for the field whose label key is `label`; entry `k` is called `<label>.<k>`.
    pub fn new(look: Look, say: Arc<dyn Say>, label: &str, keys: Vec<String>) -> Self {
        let live = Live::new();
        let page = keys.len().max(1);
        let (picks, search) = Self::chooser(&say, label, &keys, page, live);
        Self {
            inner: Arc::new(Inner {
                look,
                say,
                label: label.to_owned(),
                keys,
                value: Mutex::new(String::new()),
                picks,
                search,
                touched: AtomicBool::new(false),
                live,
                name: "choice".to_owned(),
                on_change: None,
            }),
        }
    }

    /// The state of the choice over the fixed list, and the search field of the list (only a list that is not drawn as segments has one).
    fn chooser(
        say: &Arc<dyn Say>,
        label: &str,
        keys: &[String],
        page: usize,
        live: Live,
    ) -> (Arc<Picks>, Option<SearchField>) {
        let entries = keys
            .iter()
            .filter_map(|key| {
                let item = Self::item(keys, key)?;
                Some((item, Written::new(&say.say(&format!("{label}.{key}")))))
            })
            .collect();
        let picks = Arc::new(Picks::new(
            Pick::One,
            Arc::new(FixedCandidates::new(entries, page)),
        ));
        let search = (keys.len() > SEGMENTS_UP_TO).then(|| {
            let typing = Arc::clone(&picks);
            SearchField::new(&say.say("field.choice.search")).on_change(Arc::new(move |typed| {
                let _told = typing.narrow(&Written::new(typed));
                live.refresh_now();
            }))
        });
        (picks, search)
    }

    /// The item of `key` among `keys` (none for an empty key).
    fn item(keys: &[String], key: &str) -> Option<ItemKey> {
        Choice::pick(key, keys).ok().map(ItemKey::Choice)
    }

    /// Show this many entries to a page of the candidates (default: all in one page).
    #[must_use]
    pub fn page(self, entries: usize) -> Self {
        let value = self.text();
        let (picks, search) = Self::chooser(
            &self.inner.say,
            &self.inner.label,
            &self.inner.keys,
            entries,
            self.inner.live,
        );
        let this = self.edit(|i| {
            i.picks = picks;
            i.search = search;
        });
        this.value(&value)
    }

    fn edit(self, f: impl FnOnce(&mut Inner)) -> Self {
        let mut inner = Arc::try_unwrap(self.inner)
            .unwrap_or_else(|_| panic!("ChoiceInput is configured before it is built or cloned"));
        f(&mut inner);
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Start with this key (not checked here: a key that is not in the list is a problem to be shown, see [`ChoiceInput::problem`]).
    #[must_use]
    pub fn value(self, key: &str) -> Self {
        if let Some(item) = Self::item(&self.inner.keys, key) {
            let _told = self.inner.picks.choose(&item);
        }
        key.trim().clone_into(
            &mut self
                .inner
                .value
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        self
    }

    /// The prefix of the ids: `<name>`, `<name>-problem`, `<name>-empty`, and for the list `<name>-trigger`, `<name>-list`.
    #[must_use]
    pub fn name(self, name: &str) -> Self {
        self.edit(|i| name.clone_into(&mut i.name))
    }

    /// Call this with the key after every change by the person.
    #[must_use]
    pub fn on_change(self, f: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.edit(|i| i.on_change = Some(Arc::new(f)))
    }

    /// The key now (empty if none).
    pub fn text(&self) -> String {
        self.inner
            .value
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Whether the entries are drawn as segments (`true`) or as a list in a popover.
    pub fn is_segmented(&self) -> bool {
        self.inner.keys.len() <= SEGMENTS_UP_TO
    }

    /// Type `typed` into the search of the list: the entries are narrowed to the ones whose label holds it (a list drawn as
    /// segments has no search and shows all).
    pub fn search(&self, typed: &str) {
        let _told = self.inner.picks.narrow(&Written::new(typed));
        self.inner.live.refresh_now();
    }

    /// What is wrong with the key now: it is not an entry of the list.
    pub fn problem(&self) -> Option<crate::Problem> {
        check_choice(&self.text(), &self.inner.keys)
    }

    fn label_of(&self, key: &str) -> String {
        self.inner.say.say(&format!("{}.{key}", self.inner.label))
    }

    fn chosen(&self, key: &str) {
        if let Some(item) = Self::item(&self.inner.keys, key) {
            let _told = self.inner.picks.choose(&item);
        }
        key.clone_into(
            &mut self
                .inner
                .value
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        self.inner.touched.store(true, Ordering::Relaxed);
        self.inner.live.refresh_now();
        if let Some(f) = &self.inner.on_change {
            f(key);
        }
    }

    /// The element to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        let inner = &self.inner;
        let (look, s, pal) = (inner.look, inner.look.style, inner.look.palette());
        let mut column = div()
            .class("fs-field-input")
            .flex_col()
            .gap_px(s.spacing.xs)
            .w_full()
            .child(look.text(inner.say.say("field.choice"), s.text.caption, pal.text_weak));
        column = if inner.keys.is_empty() {
            // ADR 0097: nothing to choose from is said, never drawn as a dead control
            column.child(
                look.text(inner.say.say("notice.choice.empty"), s.text.body, pal.error)
                    .id(format!("{}-empty", inner.name)),
            )
        } else if self.is_segmented() {
            column.child(self.segments())
        } else {
            column.child(self.list())
        };
        let on = self.clone();
        column.child(inner.live.region("hint", move || on.hint()))
    }

    fn segments(&self) -> Div {
        let mut seg = Segmented::new().id(&self.inner.name);
        for key in &self.inner.keys {
            seg = seg.segment(key, &self.label_of(key), false);
        }
        let current = self.text();
        if self.inner.keys.contains(&current) {
            seg.set(&current);
        } else {
            // nothing is chosen until the person chooses: the control must not claim the first entry
            seg = seg.unchosen();
        }
        let on = self.clone();
        div().child(seg.on_change(move |k| on.chosen(k)).build())
    }

    fn hint(&self) -> Div {
        let inner = &self.inner;
        let (s, pal) = (inner.look.style, inner.look.palette());
        let mut column = div().flex_col().w_full();
        let problem = self
            .problem()
            .filter(|_| inner.touched.load(Ordering::Relaxed));
        if let Some(p) = problem {
            column = column.child(
                inner
                    .look
                    .text(inner.say.say(p.key()), s.text.caption, pal.error)
                    .id(format!("{}-problem", inner.name)),
            );
        }
        column
    }
}
