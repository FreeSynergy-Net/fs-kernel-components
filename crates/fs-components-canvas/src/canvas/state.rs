//! The Canvas model: its state and what it is told.
//!
//! Pattern: State object behind capabilities (Mixin) – items, edges, selection, view, states and tools; the logic of each
//! is its own object's, written once. The canvas is TOLD: a projection, a backdrop, a read of the items, a pointer event, a
//! command; it answers with `Told`. It draws nothing.

use std::sync::{Arc, Mutex};

use fs_components_form::backdrop::{Backdrop, Drawn, NoBackdrop};
use fs_components_form::capability::{
    Capabilities, Edge, Edges, Links, Listing, Told, Viewing, Viewport,
};
use fs_components_form::component::{ItemKey, Mounted};
use fs_components_form::projection::{Plane, Projection};
use fs_components_form::state::{HasState, States};
use fs_components_form::view2d::View2d;

use crate::lock::lock;
use crate::tool::{Overlay, Toolbox};
use crate::{Binding, CanvasLimits, Chosen, Items, Placement, Slots, Target};

/// Pattern: State object – a canvas of items with free positions.
pub struct Canvas {
    pub(super) items: Items,
    pub(super) edges: Edges,
    pub(super) chosen: Chosen,
    pub(super) viewing: Viewing,
    pub(super) states: States,
    pub(super) projection: Mutex<Arc<dyn Projection>>,
    pub(super) backdrop: Mutex<Arc<dyn Backdrop>>,
    pub(super) toolbox: Toolbox,
    pub(super) slots: Slots,
    pub(super) limits: CanvasLimits,
    pub(super) binding: Arc<dyn Binding>,
}

impl Canvas {
    /// A canvas looking through `view`, with the standard slots, limits and tools, the plane, no backdrop; orders go to
    /// `binding`.
    #[must_use]
    pub fn new(view: View2d, binding: Arc<dyn Binding>) -> Self {
        Self {
            items: Items::new(),
            edges: Edges::new(),
            chosen: Chosen::new(),
            viewing: Viewing::new(view),
            states: States::new(),
            projection: Mutex::new(Arc::new(Plane::standard())),
            backdrop: Mutex::new(Arc::new(NoBackdrop::standard())),
            toolbox: Toolbox::standard().with_frame_kinds(&binding.frame_kinds()),
            slots: Slots::standard(),
            limits: CanvasLimits::standard(),
            binding,
        }
    }

    /// The same canvas with the tools of `toolbox` (filled from the binding).
    #[must_use]
    pub fn with_toolbox(mut self, toolbox: Toolbox) -> Self {
        self.toolbox = toolbox;
        self
    }

    /// The same canvas with other limits.
    #[must_use]
    pub fn with_limits(mut self, limits: CanvasLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Told: look through this projection from now on.
    pub fn project_through(&self, projection: Arc<dyn Projection>) -> Told {
        *lock(&self.projection) = projection;
        Told::Yes(fs_components_form::capability::Done::Changed)
    }

    /// Told: show this behind the items from now on.
    pub fn back_with(&self, backdrop: Arc<dyn Backdrop>) -> Told {
        *lock(&self.backdrop) = backdrop;
        Told::Yes(fs_components_form::capability::Done::Changed)
    }

    /// Take one read of the module: the items with their placements and the connectors. What was selected and is gone is
    /// forgotten.
    pub fn renew(&self, items: Vec<(ItemKey, Placement)>, edges: Vec<Edge>) -> Told {
        let keys: Vec<ItemKey> = items.iter().map(|(key, _)| key.clone()).collect();
        let kept = self.chosen.keep_only(&keys, &edges);
        let items_told = self.items.renew(items);
        let edges_told = self.edges.renew(&Listing::new(keys).linked(edges));
        items_told
            .and(edges_told, |a, b| {
                if a == fs_components_form::capability::Done::Changed {
                    a
                } else {
                    b
                }
            })
            .and(kept, |a, _| a)
    }

    /// The items.
    #[must_use]
    pub fn items(&self) -> &Items {
        &self.items
    }

    /// What is selected, in the order selected.
    #[must_use]
    pub fn selected(&self) -> Vec<Target> {
        self.chosen.all()
    }

    /// The tools.
    #[must_use]
    pub fn toolbox(&self) -> &Toolbox {
        &self.toolbox
    }

    /// What the host draws behind the items.
    #[must_use]
    pub fn backdrop_plan(&self) -> Drawn {
        let projection = Arc::clone(&lock(&self.projection));
        let backdrop = Arc::clone(&lock(&self.backdrop));
        backdrop.plan(&self.view(), projection.as_ref())
    }

    /// What the host draws for the active tool at work.
    #[must_use]
    pub fn overlay(&self) -> Overlay {
        self.toolbox
            .active()
            .map_or(Overlay::None, |tool| tool.overlay())
    }
}

impl Mounted for Canvas {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities::NONE.with_viewport(self).with_links(self)
    }
}

impl Viewport for Canvas {
    fn viewport(&self) -> &Viewing {
        &self.viewing
    }
}

impl Links for Canvas {
    fn edges(&self) -> &Edges {
        &self.edges
    }
}

impl HasState for Canvas {
    fn states(&self) -> &States {
        &self.states
    }
}
