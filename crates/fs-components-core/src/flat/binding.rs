//! From a form to a component.
//!
//! Pattern: Adapter – the ONLY place that knows forms; thin and outside the component.

use fs_components_catalog::FormRef;
use fs_components_form::component::ComponentName;
use fs_components_form::form_read::FormInput;
use fs_components_form::state::Reason;

use super::{FlatCtx, MountedFlat};

/// Pattern: Value Object – why a form was not bound.
#[derive(Clone, Debug)]
pub struct BindRefused(pub Reason);

/// Pattern: Adapter – turns the channels of a form into the model of one widget and mounts it.
pub trait FormBinding: Send + Sync {
    /// The component it binds.
    fn component(&self) -> &ComponentName;

    /// The forms it takes: the `forms` of the block (a test holds both equal).
    fn forms(&self) -> &[FormRef];

    /// Mount over `form`.
    ///
    /// # Errors
    /// The form lacks what the model needs.
    fn mount(&self, form: FormInput, ctx: FlatCtx) -> Result<Box<dyn MountedFlat>, BindRefused>;
}
