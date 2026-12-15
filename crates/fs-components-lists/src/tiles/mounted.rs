//! One mounted tiles view.
//!
//! Pattern: Decorator (instance) – a mounted list plus the 2D focus of its tiles; everything else is the list's, told through.

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{MountedFlat, MountedModel};
use fs_components_form::capability::{
    Capabilities, Done, Pages, Paging, Selection, ShowsMany, Told,
};
use fs_components_form::component::{Mounted, Room, ViewState};
use fs_components_form::focus_shape::FocusShape;
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::state::{HasState, States};

use super::MountedTiles;
use crate::list::{ListShaped, MountedList};

/// Pattern: Decorator (instance) – the handle of mounted tiles over the model `M`.
pub(super) struct MountedTilesView<M: ListShaped + Send + 'static> {
    list: Box<dyn MountedList<M>>,
    focus: FocusShape,
}

impl<M: ListShaped + Send + 'static> MountedTilesView<M> {
    /// The tiles over the mounted `list`, with the focus `focus`.
    pub(super) fn over(list: Box<dyn MountedList<M>>, focus: FocusShape) -> Self {
        Self { list, focus }
    }
}

impl<M: ListShaped + Send + 'static> Mounted for MountedTilesView<M> {
    fn capabilities(&self) -> Capabilities<'_> {
        // what the list reports is told through, never copied
        self.list.capabilities()
    }

    /// What the list parks plus the aim of the focus.
    fn parked(&self) -> ViewState {
        let mut view = self.list.parked();
        view.0.extend(self.focus.keep().0);
        view
    }

    /// Both take back their part of the view.
    fn unpark(&self, view: &ViewState) -> Told {
        let own = self.focus.take_over(view);
        match self.list.unpark(view) {
            // a list that parks nothing has nothing to say
            Told::Nothing => own,
            told => told.and(own, |a, b| if a == Done::Changed { a } else { b }),
        }
    }
}

impl<M: ListShaped + Send + 'static> HasState for MountedTilesView<M> {
    fn states(&self) -> &States {
        self.list.states()
    }
}

impl<M: ListShaped + Send + 'static> ShowsMany for MountedTilesView<M> {
    fn many(&self) -> &Selection {
        self.list.many()
    }
}

impl<M: ListShaped + Send + 'static> Pages for MountedTilesView<M> {
    fn paging(&self) -> &Paging {
        self.list.paging()
    }
}

impl<M: ListShaped + Send + 'static> MountedFlat for MountedTilesView<M> {
    fn build(&self, room: Room) -> Div {
        div().class("fs-tiles").child(self.list.build(room))
    }

    /// The arrows, Home and End are the focus's (rows of tiles); every other key is the list's.
    fn key(&self, key: KeyEvent) -> Told {
        if !matches!(
            key.key,
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End
        ) {
            return self.list.key(key);
        }
        let many = self.list.many();
        let items = many.items();
        let at = many
            .current()
            .and_then(|current| items.iter().position(|item| *item == current));
        // at an end that stops, the keyboard stays where it is
        match self
            .focus
            .go(items.len(), at, key)
            .and_then(|to| items.get(to))
        {
            Some(item) => many.focus(item),
            None => Told::Yes(Done::Unchanged),
        }
    }
}

impl<M: ListShaped + Send + 'static> MountedModel<M> for MountedTilesView<M> {
    fn refresh_model(&self, model: M) -> Told {
        self.list.refresh_model(model)
    }
}

impl<M: ListShaped + Send + 'static> MountedTiles<M> for MountedTilesView<M> {
    fn focus(&self) -> &FocusShape {
        &self.focus
    }
}
