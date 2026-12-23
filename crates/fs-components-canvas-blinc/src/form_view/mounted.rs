//! The handle of a canvas over a form.
//!
//! Pattern: Adapter (instance) – the bound canvas behind `BlincMounted`; the host keeps it over a rebuild, so the selection, the
//! view and the tool stay. A form the binding refuses leaves the canvas as it was.

use blinc_layout::div::{Div, div};
use fs_components_core::flat::MountedForm;
use fs_components_core::form_view::prelude::BlincMounted;
use fs_components_form::component::Room;
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::Mounted;
use std::sync::Arc;

use super::permits::Permits;

/// Pattern: Adapter (instance) – the handle of the view.
pub(crate) struct MountedView {
    pub(crate) canvas: Option<Arc<dyn MountedForm>>,
    pub(crate) permits: Arc<Permits>,
}

impl BlincMounted for MountedView {
    fn build(&self, width: f32, height: f32) -> Div {
        self.canvas
            .as_ref()
            .map_or_else(div, |canvas| canvas.build(Room { width, height }))
    }
}

impl Mounted for MountedView {
    fn refresh(&self, input: FormInput) {
        if let Some(canvas) = &self.canvas {
            let _told = canvas.refresh_form(input);
            self.permits.tell(canvas.as_ref());
        }
    }
}
