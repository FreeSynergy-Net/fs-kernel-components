//! [`KeyRoute`]: what a widget holds to turn a press into an action word: its kind, the map and the port of the object actions.
//!
//! Pattern: Parameter Object – the three things a widget's key handler needs, built once with the defaults (the standard map, no
//! object behind the keys) and replaced from the `DrawCtx` by the host ([`KeyRoute::from_ctx`]).

use std::sync::Arc;

use super::{Acts, KeyMap, Meaning, NoObjectActions, ObjectActions, WidgetKind};
use crate::form_view::DrawCtx;
use crate::key::{Handled, KeyEvent};

/// The kind of widget, the map and the object-action port a key handler asks.
#[derive(Clone)]
pub struct KeyRoute {
    kind: WidgetKind,
    map: Arc<KeyMap>,
    objects: Arc<dyn ObjectActions>,
}

impl KeyRoute {
    /// A route for `kind` over the standard map, with no object behind the keys.
    #[must_use]
    pub fn new(kind: WidgetKind) -> Self {
        Self {
            kind,
            map: KeyMap::standard(),
            objects: Arc::new(NoObjectActions),
        }
    }

    /// The map and the object-action port of the context of the window (what the host gave the `DrawCtx`).
    #[must_use]
    pub fn from_ctx(kind: WidgetKind, ctx: &DrawCtx) -> Self {
        Self {
            kind,
            map: Arc::clone(&ctx.keymap),
            objects: Arc::clone(&ctx.object_actions),
        }
    }

    /// The same route over another map (a person's layer laid over the standard one).
    #[must_use]
    pub fn with_map(mut self, map: Arc<KeyMap>) -> Self {
        self.map = map;
        self
    }

    /// The same route with the port an object-action word starts its workflow through.
    #[must_use]
    pub fn with_objects(mut self, objects: Arc<dyn ObjectActions>) -> Self {
        self.objects = objects;
        self
    }

    /// The kind this route asks for.
    #[must_use]
    pub fn kind(&self) -> &WidgetKind {
        &self.kind
    }

    /// What a press means to this kind.
    #[must_use]
    pub fn resolve(&self, event: &KeyEvent) -> Meaning {
        self.map.resolve(&self.kind, event)
    }

    /// Start the workflow bound to an object-action word.
    #[must_use]
    pub fn start(&self, word: &fs_kernel_types::contract_name::CommandWord) -> Handled {
        self.objects.start(word)
    }

    /// Tell the press to `acts` (navigation word) or to the object port (object-action word).
    pub fn tell(&self, event: &KeyEvent, acts: &mut dyn Acts) -> Handled {
        self.map
            .route(&self.kind, event, acts, self.objects.as_ref())
    }
}
