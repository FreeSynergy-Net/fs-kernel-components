//! Moving items.
//!
//! Pattern: Mixin over a State object – what is carried and where it may go lives in [`Order`]; the value is asked, the
//! component never decides.

use std::sync::{Arc, Mutex};

use super::{GroupKey, Listing, Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState};
use crate::form_write::{FormWrite, Gesture, WriteArg, WriteValue, trigger};
use crate::key::{Key, KeyEvent};
use crate::state::Reason;

/// Pattern: Value Object – where a carried item would go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// Into this group, if the set is grouped.
    pub group: Option<GroupKey>,
    /// Before this item; `None` = at the end.
    pub before: Option<ItemKey>,
}

/// Pattern: State – the order of a set and the drag lifecycle, written once for every component. Whether it may go is asked
/// with `FormWrite::may_fire` (trigger `drop`), putting it fires `drop`: there is no own "may" port.
pub struct Order {
    sink: Arc<dyn FormWrite>,
    carry: Mutex<Carry>,
}

/// What [`Order`] keeps.
#[derive(Default)]
struct Carry {
    items: Vec<ItemKey>,
    /// What is carried, and the item it stands before for the keyboard move (`None` = the end).
    held: Option<(ItemKey, Option<ItemKey>)>,
}

impl Order {
    /// An order with nothing carried.
    pub fn new(sink: Arc<dyn FormWrite>) -> Self {
        Self {
            sink,
            carry: Mutex::new(Carry::default()),
        }
    }

    /// Take the items of `listing`: a carried item that vanished is dropped (carry cancelled, nothing sent).
    pub fn renew(&self, listing: &Listing) -> Told {
        let mut carry = lock(&self.carry);
        carry.items = listing.items().to_vec();
        let gone = carry
            .held
            .as_ref()
            .is_some_and(|(item, _)| !listing.items().contains(item));
        if gone {
            carry.held = None;
        }
        done(gone)
    }

    /// What is carried now.
    pub fn carried(&self) -> Option<ItemKey> {
        lock(&self.carry)
            .held
            .as_ref()
            .map(|(item, _)| item.clone())
    }

    /// Start carrying `item`.
    pub fn lift(&self, item: &ItemKey) -> Told {
        let mut carry = lock(&self.carry);
        let Some(at) = carry.items.iter().position(|held| held == item) else {
            return Told::No(Reason::refused(404, "item-not-here"));
        };
        if carry.held.as_ref().is_some_and(|(held, _)| held == item) {
            return done(false);
        }
        let before = carry.items.get(at + 1).cloned();
        carry.held = Some((item.clone(), before));
        done(true)
    }

    /// May the carried item go to `to`? A `No` is what the refusal shows.
    pub fn may_go(&self, _to: &Destination) -> Told {
        let Some(item) = self.carried() else {
            return Told::Nothing;
        };
        match self
            .sink
            .may_fire(Gesture::new(trigger::DROP), Some(&item.as_text()))
        {
            Ok(()) => done(false),
            Err(refused) => Told::No(Reason::of_write(&refused)),
        }
    }

    /// Put it there.
    pub fn put(&self, to: &Destination) -> Told {
        let Some(item) = self.carried() else {
            return Told::Nothing;
        };
        // the argument names of the `drop` slot of the contract
        let mut args = Vec::new();
        if let Some(group) = &to.group {
            args.push(WriteArg {
                name: "column".to_owned(),
                value: group.value().map_or(WriteValue::Clear, |value| {
                    WriteValue::Text(value.as_str().to_owned())
                }),
            });
        }
        if let Some(before) = &to.before {
            args.push(WriteArg::text("before", &before.as_text()));
        }
        let sent = self
            .sink
            .fire(Gesture::new(trigger::DROP), Some(&item.as_text()), &args);
        lock(&self.carry).held = None;
        match sent {
            Ok(_) => done(true),
            Err(refused) => Told::No(Reason::of_write(&refused)),
        }
    }

    /// Put it back.
    pub fn cancel(&self) -> Told {
        done(lock(&self.carry).held.take().is_some())
    }

    /// The keyboard move.
    pub fn key(&self, key: KeyEvent) -> Told {
        let (item, before, others) = {
            let carry = lock(&self.carry);
            let Some((item, before)) = carry.held.clone() else {
                return Told::Nothing;
            };
            let others: Vec<ItemKey> = carry
                .items
                .iter()
                .filter(|held| **held != item)
                .cloned()
                .collect();
            (item, before, others)
        };
        let at = before
            .as_ref()
            .and_then(|before| others.iter().position(|held| held == before))
            .unwrap_or(others.len());
        let to = match key.key {
            Key::Up | Key::Left => at.saturating_sub(1),
            Key::Down | Key::Right => (at + 1).min(others.len()),
            Key::Home => 0,
            Key::End => others.len(),
            Key::Enter | Key::Space | Key::Activate => {
                return self.put(&Destination {
                    group: None,
                    before,
                });
            }
            Key::Escape => return self.cancel(),
            _ => return Told::Nothing,
        };
        lock(&self.carry).held = Some((item, others.get(to).cloned()));
        done(to != at)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        // a carry ends with its component; the order itself is the module's data
        ViewState::EMPTY
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, _view: &ViewState) -> Told {
        Told::Nothing
    }
}

/// Pattern: Mixin over a State object – ordering by drag or keys.
pub trait Orders: Mounted {
    /// The ONE accessor a component writes.
    fn order(&self) -> &Order;

    /// Start carrying `item`.
    fn lift(&self, item: &ItemKey) -> Told {
        self.order().lift(item)
    }

    /// Put the carried item at `to`.
    fn put(&self, to: &Destination) -> Told {
        self.order().put(to)
    }

    /// Put it back.
    fn cancel(&self) -> Told {
        self.order().cancel()
    }
}
