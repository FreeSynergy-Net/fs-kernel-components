//! The conformance rows of the row-table objects: the sort cycle, the layout, the store and a handle.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the object (the kit pattern of
//! `fs_components_form::component`): every kind of `RowTable` and every `ColumnStore` runs these rows in its own test.

use fs_components_form::capability::Done;
use fs_components_form::sorting::{ColumnKey, SortDirection, SortState, Sorting};
use fs_components_form::view_choice::ViewName;

use super::fake::key;
use super::{
    ColumnDefaults, ColumnLayout, ColumnStore, LayoutProblem, Place, RowTableView, StoredLayout,
    WidthLimits,
};
use crate::table::kind::ColumnWidth;

/// Pattern: Value Object – a kit row that failed (its name). A closed set of one.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowTableFault {
    /// This row of the kit did not hold.
    Row(&'static str),
}

/// Collects the rows that did not hold.
struct Rows(Vec<RowTableFault>);

impl Rows {
    fn holds(&mut self, name: &'static str, ok: bool) {
        if !ok {
            self.0.push(RowTableFault::Row(name));
        }
    }
}

fn width(pixels: u16) -> ColumnWidth {
    ColumnWidth::of(pixels).expect("not zero")
}

/// Rows of the sort state: asc -> desc -> none -> asc, the words round-trip, an unknown word is refused.
#[must_use]
pub fn check_sort_cycle() -> Vec<RowTableFault> {
    let mut r = Rows(Vec::new());
    let asc = SortState::Sorted(SortDirection::Ascending);
    let desc = SortState::Sorted(SortDirection::Descending);
    r.holds(
        "sort-cycle-order",
        SortState::Unsorted.next() == asc
            && asc.next() == desc
            && desc.next() == SortState::Unsorted,
    );
    r.holds(
        "sort-cycle-closes",
        SortState::Unsorted.next().next().next() == SortState::Unsorted,
    );
    r.holds(
        "sort-words-round-trip",
        [SortState::Unsorted, asc, desc]
            .into_iter()
            .all(|s| SortState::parse(s.word()) == Ok(s)),
    );
    r.holds(
        "sort-unknown-word-refused",
        SortState::parse("sideways").is_err(),
    );
    r.0
}

/// Rows of the sort a view keeps: a press steps the column on, another column takes over, the arrow follows.
#[must_use]
pub fn check_sorting(sorting: &Sorting, a: &ColumnKey, b: &ColumnKey) -> Vec<RowTableFault> {
    let mut r = Rows(Vec::new());
    let _ = sorting.set(None);
    let _ = sorting.press(a);
    r.holds(
        "press-first-is-ascending",
        sorting.state_of(a) == SortState::Sorted(SortDirection::Ascending),
    );
    let _ = sorting.press(a);
    r.holds(
        "press-second-is-descending",
        sorting.state_of(a) == SortState::Sorted(SortDirection::Descending),
    );
    let _ = sorting.press(b);
    r.holds(
        "press-other-takes-over",
        sorting.state_of(a) == SortState::Unsorted
            && sorting.current().is_some_and(|s| &s.column == b),
    );
    let _ = sorting.press(b);
    let _ = sorting.press(b);
    r.holds("press-third-is-none", sorting.current().is_none());
    r.0
}

/// Rows of a layout built over `defaults` (at least three columns, one of them hideable).
#[must_use]
pub fn check_layout(defaults: &ColumnDefaults, limits: &WidthLimits) -> Vec<RowTableFault> {
    let mut r = Rows(Vec::new());
    let fresh = ColumnLayout::new(defaults.clone(), *limits);
    let keys: Vec<ColumnKey> = fresh.order().to_vec();
    r.holds("layout-needs-three-columns", keys.len() >= 3);
    if keys.len() < 3 {
        return r.0;
    }
    let (first, second, last) = (&keys[0], &keys[1], &keys[keys.len() - 1]);
    let nobody = key("zzunknown");

    let mut chosen = fresh.clone();
    let hid = chosen.hide(second);
    let moved = chosen.move_to(last, &Place::Before(first.clone()));
    let sized = chosen.resize(first, width(300));
    r.holds(
        "choose-hide-move-resize-answer",
        hid.is_ok() && moved.is_ok() && sized.is_ok(),
    );
    r.holds(
        "layout-round-trip",
        ColumnLayout::new(defaults.clone(), *limits).with_stored(&chosen.to_stored()) == chosen,
    );
    let mut unique = chosen.order().to_vec();
    unique.sort();
    unique.dedup();
    r.holds("keys-stay-unique", unique.len() == keys.len());
    r.holds(
        "show-adds-back",
        chosen.show(second) == Ok(Done::Changed) && chosen.is_shown(second),
    );
    r.holds(
        "move-to-end",
        chosen.move_to(first, &Place::End).is_ok() && chosen.order().last() == Some(first),
    );

    let mut probe = fresh.clone();
    r.holds(
        "unknown-column-refused",
        probe.show(&nobody) == Err(LayoutProblem::UnknownColumn(nobody.clone()))
            && probe.hide(&nobody).is_err()
            && probe.move_to(&nobody, &Place::End).is_err()
            && probe
                .move_to(first, &Place::Before(nobody.clone()))
                .is_err()
            && probe.resize(&nobody, width(100)).is_err()
            && probe == fresh,
    );
    let hold = |w: u16| probe.clone().resize(first, width(w));
    r.holds("width-clamps-to-least", hold(1) == Ok(limits.least()));
    r.holds(
        "width-clamps-to-most",
        hold(u16::MAX).is_ok_and(|w| {
            w.pixels() <= limits.most().pixels() && w == limits.clamp(width(u16::MAX))
        }),
    );
    let dropped =
        ColumnLayout::new(defaults.clone(), *limits).with_stored(&StoredLayout::from_text(
            format!("order=zzunknown,{last};width.zzunknown=99;width.{first}=1"),
        ));
    r.holds(
        "stored-unknown-dropped-and-width-held",
        !dropped.knows(&nobody)
            && dropped.order().first() == Some(last)
            && dropped.order().len() == keys.len()
            && dropped.width_of(first) == Some(limits.least()),
    );

    let mut all = fresh.clone();
    let mut refused = None;
    for k in fresh.shown() {
        if let Err(e) = all.hide(k) {
            refused = Some(e);
        }
    }
    r.holds(
        "one-column-stays-shown",
        !all.shown().is_empty() && refused.is_some(),
    );
    let mut back = chosen;
    back.reset();
    r.holds("reset-gives-description", back == fresh);
    r.0
}

/// Rows of a store: a layout kept for a view comes back equal, views are apart, an unknown view has nothing.
#[must_use]
pub fn check_store(store: &dyn ColumnStore, a: &ViewName, b: &ViewName) -> Vec<RowTableFault> {
    let mut r = Rows(Vec::new());
    let (one, two) = (
        StoredLayout::from_text("order=a,b"),
        StoredLayout::from_text("order=b,a"),
    );
    r.holds("store-unknown-view-has-nothing", store.load(a).is_none());
    r.holds(
        "store-save-answers",
        store.save(a, &one).is_ok() && store.save(b, &two).is_ok(),
    );
    r.holds(
        "store-round-trip",
        store.load(a) == Some(one) && store.load(b) == Some(two),
    );
    r.0
}

/// Rows of a mounted row-table: a head press goes through the cycle, only a shown column has a head, and what the person
/// chooses is kept in `store`.
#[must_use]
pub fn check_row_table(handle: &dyn RowTableView, store: &dyn ColumnStore) -> Vec<RowTableFault> {
    let mut r = Rows(Vec::new());
    let layout = handle.columns().layout();
    let shown: Vec<ColumnKey> = layout.shown().into_iter().cloned().collect();
    let hidden = layout.addable().first().map(|k| (*k).clone());
    r.holds("handle-has-two-shown-columns", shown.len() >= 2);
    if shown.len() < 2 {
        return r.0;
    }
    r.0.extend(check_sorting(handle.sorting(), &shown[0], &shown[1]));
    let pressed = handle.press_head(&shown[0]);
    r.holds(
        "head-press-sorts",
        pressed.is_ok() && handle.sorted_by().is_some_and(|s| s.column == shown[0]),
    );
    r.holds(
        "head-of-unknown-refused",
        handle.press_head(&key("zzunknown")).is_err(),
    );
    if let Some(h) = hidden {
        r.holds("head-of-hidden-refused", handle.press_head(&h).is_err());
    }
    let view = handle.columns().view().clone();
    let told = handle.columns().resize(&shown[1], width(333));
    r.holds(
        "choice-is-kept",
        told.is_ok()
            && store
                .load(&view)
                .is_some_and(|s| s == handle.columns().layout().to_stored()),
    );
    r.0
}
