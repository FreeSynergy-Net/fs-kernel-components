//! What a row-table keeps besides its rows: the choice of columns, the sort, and the way to report a sort.
//!
//! Pattern: State (+ Observer of the write port) – a press on a head is ASKED of the host first (`may_fire_with`) and FIRED only if
//! the host allows; the arrow shows what the host accepted. The component never sorts rows: the source does and answers with the
//! rows in its order.

use std::sync::Arc;

use fs_components_form::capability::Told;
use fs_components_form::form_write::{FormWrite, GESTURE_UNBOUND, Gesture, WriteArg, arg, trigger};
use fs_components_form::sorting::{ColumnKey, ColumnSort, SortProblem, Sorting};
use fs_components_form::state::Reason;
use fs_kernel_types::contract_name::CheckedName;

use super::LayoutKeeper;

/// Pattern: State – the columns and the sort of ONE row-table, shared by its handle and its drawing.
pub struct RowTableState {
    keeper: Arc<LayoutKeeper>,
    sorting: Arc<Sorting>,
    write: Arc<dyn FormWrite>,
}

impl RowTableState {
    /// The state over `keeper`, reporting sorts through `write`.
    #[must_use]
    pub fn new(keeper: Arc<LayoutKeeper>, write: Arc<dyn FormWrite>) -> Self {
        Self {
            keeper,
            sorting: Arc::new(Sorting::new()),
            write,
        }
    }

    /// The person's choice of columns.
    #[must_use]
    pub fn keeper(&self) -> &Arc<LayoutKeeper> {
        &self.keeper
    }

    /// The sort the host accepted (shared with an `Order` that is locked while it is active).
    #[must_use]
    pub fn sorting(&self) -> &Arc<Sorting> {
        &self.sorting
    }

    /// Does the host take a sort at all? A head is pressable only then.
    #[must_use]
    pub fn sortable(&self) -> bool {
        self.write
            .may_fire(Gesture::new(trigger::SORT), None)
            .is_ok()
    }

    /// A press on the head of `column`: the state goes one step on, the host is asked and told, and only an accepted sort shows its
    /// arrow. `Nothing` = the host binds no `sort` action (nothing to do); `No` = the host or the module refused.
    ///
    /// # Errors
    /// [`SortProblem::UnknownColumn`] when the column is not shown (it has no head).
    pub fn press(&self, column: &ColumnKey) -> Result<Told, SortProblem> {
        if !self.keeper.layout().is_shown(column) {
            return Err(SortProblem::UnknownColumn(column.clone()));
        }
        let next = self.sorting.state_of(column).next();
        let args = [
            WriteArg::text(arg::COLUMN, column.as_str()),
            WriteArg::text(arg::STATE, next.word()),
        ];
        let asked = self
            .write
            .may_fire_with(Gesture::new(trigger::SORT), None, &args);
        let told = asked.and_then(|()| {
            self.write
                .fire(Gesture::new(trigger::SORT), None, &args)
                .map(drop)
        });
        match told {
            Ok(()) => {
                let sort = next.direction().map(|direction| ColumnSort {
                    column: column.clone(),
                    direction,
                });
                Ok(self.sorting.set(sort))
            }
            Err(refused) if refused.code == GESTURE_UNBOUND => Ok(Told::Nothing),
            Err(refused) => Ok(Told::No(Reason::of_write(&refused))),
        }
    }
}
