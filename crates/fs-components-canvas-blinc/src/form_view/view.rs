//! The block `canvas` as a [`FormView`] of the forms `cards-on-canvas` and `frame-kinds`.
//!
//! It mounts what the crates before it made: the `CanvasFormBinding` (reads the channels of the form, makes the model and the frame
//! kinds), the painter over the Blinc widget and, as the sending side, an adapter over the write port of the host (`FormWrite`):
//! the slot of a gesture is fired at the host, which finds the command by the layout. After an accepted call the form is read again
//! (`DrawCtx::reread`) and the canvas renewed. A gesture the host does not allow is refused with its reason.
//!
//! Pattern: Abstract Factory (`View`) over Ports and Adapters (`CanvasFormBinding` core, `WriteSender` and `KeptPainter` adapters).

use std::sync::{Arc, OnceLock};

use fs_components_canvas::{CanvasFormBinding, CanvasPainter, SlotSender};
use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_core::flat::{FlatCtx, FormBinding, MountedForm, ValueOnFlat};
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_form::component::{
    ChooseComponent, ComponentChoice, ComponentName, ComponentRole,
};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::DrawCtx;
use fs_components_form::state::Reason;
use fs_components_form::unit_view;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::ValueKindName;

use super::kept::KeptPainter;
use super::mounted::MountedView;
use super::permits::Permits;
use super::sender::WriteSender;
use super::start::Start;

/// The widget this view is (`widget` of the block `canvas`).
pub const WIDGET: &str = "fs-components-canvas";

/// The name of the block, for a binding made without the catalog.
const BLOCK: &str = "canvas";

unit_view! {
    /// The view of the block `canvas`.
    View => WIDGET
}

/// Pattern: Null Object – the canvas draws no value by a primitive: its items are drawn by the canvas itself.
struct NoPrimitives;

impl ChooseComponent<dyn ValueOnFlat> for NoPrimitives {
    fn choose(&self, _k: &ValueKindName, _r: &ComponentRole) -> ComponentChoice<dyn ValueOnFlat> {
        ComponentChoice::Unrendered(Reason::no_say())
    }
}

/// Pattern: Value Object – a mounted canvas and the painter that holds its widget (for a picture or a test).
pub struct Assembled {
    /// The handle the host keeps.
    pub mounted: Box<dyn BlincMounted>,
    /// The painter; its widget exists after the first `build`.
    pub painter: Arc<KeptPainter>,
}

impl View {
    /// The canvas over `input`, with its painter, so a caller can reach the widget (a picture); `mount` is this without the painter.
    #[must_use]
    pub fn assemble(&self, input: FormInput, ctx: DrawCtx) -> Assembled {
        let painter = Arc::new(KeptPainter::default());
        let held = Arc::new(OnceLock::new());
        let permits = Arc::new(Permits::new(ctx.write.clone(), &Start::standard()));
        let sender = Arc::new(WriteSender::new(
            ctx.write.clone(),
            ctx.reread.clone(),
            held.clone(),
            permits.clone(),
        ));
        let binding = binding(sender, painter.clone() as Arc<dyn CanvasPainter>);
        let flat = FlatCtx {
            draw: ctx,
            components: Arc::new(NoPrimitives),
        };
        // a form the binding refuses (it lacks what the canvas needs) leaves the view empty: nothing is drawn
        let mounted: Option<Arc<dyn MountedForm>> = binding.mount(input, flat).ok().map(Arc::from);
        if let Some(canvas) = &mounted {
            permits.tell(canvas.as_ref());
            let _ = held.set(canvas.clone());
        }
        Assembled {
            mounted: Box::new(MountedView {
                canvas: mounted,
                permits,
            }),
            painter,
        }
    }
}

/// The binding of the block `canvas`: from the catalog when the contract has it, else by its name.
fn binding(sender: Arc<dyn SlotSender>, painter: Arc<dyn CanvasPainter>) -> CanvasFormBinding {
    let view = Start::standard().view();
    BlockCatalog::read(CONTRACT, BLOCK_FILES)
        .ok()
        .and_then(|catalog| catalog.block(BLOCK).cloned())
        .and_then(|block| CanvasFormBinding::of(&block, sender.clone(), painter.clone(), view).ok())
        .unwrap_or_else(|| {
            CanvasFormBinding::new(
                ComponentName::parse(BLOCK).expect("the block name is a word"),
                Vec::new(),
                sender,
                painter,
                view,
            )
        })
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        self.assemble(input, ctx).mounted
    }
}
