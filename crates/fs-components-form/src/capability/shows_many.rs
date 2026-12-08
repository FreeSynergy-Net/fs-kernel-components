//! Showing many items and choosing among them.
//!
//! Pattern: Mixin over a State object – the items in order, the current one and the selection live in [`Selection`].

use std::sync::{Arc, Mutex};

use super::Told;
use crate::component::{ItemKey, Mounted, ViewState};
use crate::form_write::FormWrite;
use crate::key::KeyEvent;
use crate::page_scope::PageScope;

/// Pattern: Value Object – the items chosen, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picked(pub Vec<ItemKey>);

/// What [`Selection`] keeps.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
struct Marked {
    items: Vec<ItemKey>,
    current: Option<ItemKey>,
    selected: Picked,
}

/// Pattern: State – the items in order and what is selected, written once for every component. `activate` and `menu` go out
/// as the triggers of [`crate::form_write::trigger`]; the selection is reported to the [`PageScope`].
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Selection {
    sink: Arc<dyn FormWrite>,
    scope: Arc<dyn PageScope>,
    marked: Mutex<Marked>,
}

impl Selection {
    /// The selection over `items`, nothing selected yet.
    pub fn new(items: Vec<ItemKey>, sink: Arc<dyn FormWrite>, scope: Arc<dyn PageScope>) -> Self {
        Self {
            sink,
            scope,
            marked: Mutex::new(Marked {
                items,
                current: None,
                selected: Picked::default(),
            }),
        }
    }

    /// The items in order.
    pub fn items(&self) -> Vec<ItemKey> {
        todo!("CV-3d body")
    }

    /// The item the keyboard is on.
    pub fn current(&self) -> Option<ItemKey> {
        todo!("CV-3d body")
    }

    /// The selected items.
    pub fn selected(&self) -> Picked {
        todo!("CV-3d body")
    }

    /// Select `item`.
    pub fn select(&self, item: &ItemKey) -> Told {
        todo!("CV-3d body: {item:?}")
    }

    /// Open or run `item` (click, Enter; in 3D: `picked`).
    pub fn activate(&self, item: &ItemKey) -> Told {
        todo!("CV-3d body: {item:?}")
    }

    /// Ask for the context menu of `item`.
    pub fn menu(&self, item: &ItemKey) -> Told {
        todo!("CV-3d body: {item:?}")
    }

    /// A key of the roving rule.
    pub fn key(&self, key: KeyEvent) -> Told {
        todo!("CV-3d body: {key:?}")
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        todo!("CV-3d body")
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        todo!("CV-3d body: {view:?}")
    }
}

/// Pattern: Mixin over a State object – many items.
pub trait ShowsMany: Mounted {
    /// The ONE accessor a component writes.
    fn many(&self) -> &Selection;

    /// Select `item`.
    fn select(&self, item: &ItemKey) -> Told {
        self.many().select(item)
    }

    /// Activate `item`.
    fn activate(&self, item: &ItemKey) -> Told {
        self.many().activate(item)
    }

    /// The menu of `item`.
    fn menu(&self, item: &ItemKey) -> Told {
        self.many().menu(item)
    }
}
