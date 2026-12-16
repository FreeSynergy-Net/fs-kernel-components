//! What a person decides about the columns of one view.
//!
//! Pattern: Value Object (+ Memento through [`StoredLayout`]) – the columns the DESCRIPTION gives are the choice there is, the
//! person's choice is which are shown, in what order, how wide. Rules: a key the description does not know is refused; a kept
//! column and the last shown one stay; a width is held between the limits (data); keys stay unique by construction. The result
//! is data for a [`ColumnStore`](super::ColumnStore), keyed by view. Not the old `list_view::ColumnLayout` (strings, `bool`
//! answers): that one stays as the adapter of the old view until the next breaking release.

use std::collections::{BTreeMap, BTreeSet};

use fs_components_form::capability::Done;
use fs_components_form::sorting::ColumnKey;

use super::layout_text::{self, Said};
use super::{ColumnDefaults, LayoutProblem, Place, StoredLayout, WidthLimits};
use crate::table::kind::ColumnWidth;

/// Pattern: Value Object – order, hidden columns and widths of the columns of one view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnLayout {
    defaults: ColumnDefaults,
    limits: WidthLimits,
    order: Vec<ColumnKey>,
    hidden: BTreeSet<ColumnKey>,
    widths: BTreeMap<ColumnKey, ColumnWidth>,
}

impl ColumnLayout {
    /// The layout the description gives, before the person decides anything.
    #[must_use]
    pub fn new(defaults: ColumnDefaults, limits: WidthLimits) -> Self {
        let order = defaults.columns().iter().map(|c| c.key.clone()).collect();
        let hidden = defaults
            .columns()
            .iter()
            .filter(|c| !c.shown)
            .map(|c| c.key.clone())
            .collect();
        let widths = defaults
            .columns()
            .iter()
            .filter_map(|c| Some((c.key.clone(), limits.clamp(c.width?))))
            .collect();
        Self {
            defaults,
            limits,
            order,
            hidden,
            widths,
        }
    }

    /// All columns in order, hidden ones included.
    #[must_use]
    pub fn order(&self) -> &[ColumnKey] {
        &self.order
    }

    /// The columns shown, in order.
    #[must_use]
    pub fn shown(&self) -> Vec<&ColumnKey> {
        self.order.iter().filter(|k| self.is_shown(k)).collect()
    }

    /// The columns the person can still add, in order.
    #[must_use]
    pub fn addable(&self) -> Vec<&ColumnKey> {
        self.order.iter().filter(|k| !self.is_shown(k)).collect()
    }

    /// Is this column shown?
    #[must_use]
    pub fn is_shown(&self, key: &ColumnKey) -> bool {
        self.order.contains(key) && !self.hidden.contains(key)
    }

    /// May this column be hidden now? Not a kept one, not the last one shown.
    #[must_use]
    pub fn can_hide(&self, key: &ColumnKey) -> bool {
        self.clone().hide(key).is_ok()
    }

    /// The least a column can be made wide.
    #[must_use]
    pub fn least_width(&self) -> ColumnWidth {
        self.limits.least()
    }

    /// The width a column is drawn with: the person's, the description's, else the fallback of the data.
    #[must_use]
    pub fn drawn_width(&self, key: &ColumnKey) -> ColumnWidth {
        self.width_of(key).unwrap_or_else(|| self.limits.fallback())
    }

    /// Has the view such a column at all?
    #[must_use]
    pub fn knows(&self, key: &ColumnKey) -> bool {
        self.order.contains(key)
    }

    /// The width of this column: the person's, else the description's, else the kind's own.
    #[must_use]
    pub fn width_of(&self, key: &ColumnKey) -> Option<ColumnWidth> {
        self.widths.get(key).copied()
    }

    fn known(&self, key: &ColumnKey) -> Result<(), LayoutProblem> {
        if self.knows(key) {
            Ok(())
        } else {
            Err(LayoutProblem::UnknownColumn(key.clone()))
        }
    }

    /// Show a column (add one the person had hidden).
    ///
    /// # Errors
    /// [`LayoutProblem::UnknownColumn`] for a key the description does not have.
    pub fn show(&mut self, key: &ColumnKey) -> Result<Done, LayoutProblem> {
        self.known(key)?;
        Ok(changed(self.hidden.remove(key)))
    }

    /// Hide a column.
    ///
    /// # Errors
    /// `UnknownColumn`; [`LayoutProblem::KeptShown`] for a column the description keeps; [`LayoutProblem::LastShown`] for the
    /// last one shown.
    pub fn hide(&mut self, key: &ColumnKey) -> Result<Done, LayoutProblem> {
        self.known(key)?;
        if !self.is_shown(key) {
            return Ok(Done::Unchanged);
        }
        if self.defaults.get(key).is_some_and(|c| c.kept) {
            return Err(LayoutProblem::KeptShown(key.clone()));
        }
        if self.shown().len() == 1 {
            return Err(LayoutProblem::LastShown(key.clone()));
        }
        self.hidden.insert(key.clone());
        Ok(Done::Changed)
    }

    /// Put a column at `place`.
    ///
    /// # Errors
    /// `UnknownColumn` for the column or for the one it goes before.
    pub fn move_to(&mut self, key: &ColumnKey, place: &Place) -> Result<Done, LayoutProblem> {
        self.known(key)?;
        if let Place::Before(other) = place {
            self.known(other)?;
        }
        let was = self.order.clone();
        self.order.retain(|k| k != key);
        let at = match place {
            Place::Before(other) => self.order.iter().position(|k| k == other),
            Place::End => None,
        }
        .unwrap_or(self.order.len());
        self.order.insert(at, key.clone());
        Ok(changed(was != self.order))
    }

    /// Give a column a width; it is held between the limits. The width it has now is returned.
    ///
    /// # Errors
    /// `UnknownColumn`.
    pub fn resize(
        &mut self,
        key: &ColumnKey,
        width: ColumnWidth,
    ) -> Result<ColumnWidth, LayoutProblem> {
        self.known(key)?;
        let held = self.limits.clamp(width);
        self.widths.insert(key.clone(), held);
        Ok(held)
    }

    /// Back to what the description gave.
    pub fn reset(&mut self) {
        *self = Self::new(self.defaults.clone(), self.limits);
    }

    /// The layout as a memento for a store.
    #[must_use]
    pub fn to_stored(&self) -> StoredLayout {
        layout_text::write(&self.order, &self.hidden, &self.widths)
    }

    /// This layout with what `stored` says. A column it names that the description does not have is dropped, a column it does
    /// not name goes after the others, a kept column is shown, one column stays shown, a width is held between the limits.
    /// A text that says no order changes nothing.
    #[must_use]
    pub fn with_stored(mut self, stored: &StoredLayout) -> Self {
        let Said {
            order,
            hidden,
            widths,
        } = layout_text::read(stored);
        let mut order: Vec<ColumnKey> = order.into_iter().filter(|k| self.knows(k)).collect();
        if order.is_empty() {
            return self;
        }
        let rest: Vec<ColumnKey> = self
            .order
            .iter()
            .filter(|k| !order.contains(k))
            .cloned()
            .collect();
        order.extend(rest);
        let mut hidden: BTreeSet<ColumnKey> =
            hidden.into_iter().filter(|k| self.knows(k)).collect();
        hidden.retain(|k| self.defaults.get(k).is_none_or(|c| !c.kept));
        if order.iter().all(|k| hidden.contains(k)) {
            hidden.remove(&order[0]);
        }
        self.order = order;
        self.hidden = hidden;
        for (key, width) in widths {
            if self.knows(&key) {
                self.widths.insert(key, self.limits.clamp(width));
            }
        }
        self
    }
}

fn changed(did: bool) -> Done {
    if did { Done::Changed } else { Done::Unchanged }
}
