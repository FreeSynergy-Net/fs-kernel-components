//! The chooses-from rows: typing narrows, choosing and taking back, paging.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element and what it offers for a typed text.

use fs_kernel_types::value_kind::Written;

use super::KitFault;
use crate::capability::{ChoosesFrom, Done, Told};
use crate::component::ItemKey;
use fs_kernel_decision::Ruling;

/// A row: `Err` names it.
type Row = fn(&dyn ChoosesFrom, &Written, &ItemKey) -> Result<(), &'static str>;

/// Run every row on `element`. `typed` is a text that narrows the candidates to a set holding `hit` and fewer than all of
/// them (give a list of more than one entry); the rows leave nothing typed and nothing chosen behind.
#[must_use]
pub fn check_chooses_from(
    element: &dyn ChoosesFrom,
    typed: &Written,
    hit: &ItemKey,
) -> Vec<KitFault> {
    let rows: [Row; 3] = [typing_narrows, choose_and_take_back, pages_do_not_overlap];
    let faults = rows
        .iter()
        .filter_map(|row| row(element, typed, hit).err())
        .map(KitFault::ChoosesRow)
        .collect();
    let _told = element.picks().narrow(&Written::new(""));
    let _told = element.picks().unchoose(hit);
    faults
}

fn changed(told: &Told) -> bool {
    matches!(told, Ruling::Yes(Done::Changed))
}

/// Typing a text keeps the fitting candidates only; typing nothing brings all back.
fn typing_narrows(
    element: &dyn ChoosesFrom,
    typed: &Written,
    hit: &ItemKey,
) -> Result<(), &'static str> {
    const ROW: &str = "typing-narrows";
    let picks = element.picks();
    let _told = picks.narrow(&Written::new(""));
    let all = picks.candidates(None).items;
    let _told = picks.narrow(typed);
    let narrowed = picks.candidates(None).items;
    let _told = picks.narrow(&Written::new(""));
    let again = picks.candidates(None).items;
    if narrowed.contains(hit) && narrowed.len() < all.len() && again == all {
        Ok(())
    } else {
        Err(ROW)
    }
}

/// Choose an item, see it chosen, choose it again (nothing changes), take it back.
fn choose_and_take_back(
    element: &dyn ChoosesFrom,
    _typed: &Written,
    hit: &ItemKey,
) -> Result<(), &'static str> {
    const ROW: &str = "choose-and-take-back";
    let _told = element.picks().unchoose(hit);
    if !changed(&element.choose(hit)) || !element.chosen().0.contains(hit) {
        return Err(ROW);
    }
    if changed(&element.choose(hit)) {
        return Err(ROW);
    }
    if !changed(&element.picks().unchoose(hit)) || element.chosen().0.contains(hit) {
        return Err(ROW);
    }
    Ok(())
}

/// The page after the first holds none of the first's items (when there is one).
fn pages_do_not_overlap(
    element: &dyn ChoosesFrom,
    _typed: &Written,
    _hit: &ItemKey,
) -> Result<(), &'static str> {
    const ROW: &str = "pages-do-not-overlap";
    let picks = element.picks();
    let _told = picks.narrow(&Written::new(""));
    let first = picks.candidates(None);
    let Some(next) = first.next else {
        return Ok(());
    };
    let second = picks.candidates(Some(&next));
    if second.items.iter().any(|item| first.items.contains(item)) || second.items.is_empty() {
        Err(ROW)
    } else {
        Ok(())
    }
}
