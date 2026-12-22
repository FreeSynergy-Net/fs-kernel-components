//! The binding of a canvas to a form.
//!
//! Pattern: Adapter (the `FormBinding` standard, inward half; Strategy over a Port for the outward half) – the channels `items`,
//! `links` and `frame-kinds` of the form become the canvas model and the frame kinds; a gesture becomes a slot report that goes
//! to the injected [`SlotSender`], and the answer is what the sender says. It has no command table and no module command name
//! (the layout's `[[action]]` rows are the forms host's job).

use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_catalog::{BlockSpec, FormRef};
use fs_components_core::flat::{BindRefused, FlatCtx, FormBinding, MountedFlat, MountedForm};
use fs_components_form::capability::{Capabilities, Told};
use fs_components_form::component::{ComponentName, ItemKey, Mounted, Room};
use fs_kernel_decision::Ruling;

use crate::payload_wire::frame_of;
use fs_components_form::form_read::FormInput;
use fs_components_form::state::{HasState, Reason, States};
use fs_components_form::view2d::View2d;
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::{
    Binding, Canvas, CanvasCommand, CanvasPainter, ChannelWords, FormReading, FrameKindDecl,
    Payload, SharedReading, SlotReport, SlotSender,
};

/// Pattern: Adapter – a canvas over a form.
#[derive(Clone)]
pub struct CanvasFormBinding {
    name: ComponentName,
    forms: Vec<FormRef>,
    sender: Arc<dyn SlotSender>,
    painter: Arc<dyn CanvasPainter>,
    words: ChannelWords,
    view: View2d,
    kinds: Vec<FrameKindDecl>,
    shown: SharedReading,
}

impl CanvasFormBinding {
    /// The binding of the component `name` over `forms`; reports go to `sender`, the picture is made by `painter`, the canvas
    /// starts looking through `view`. No form read yet = no frame kinds.
    #[must_use]
    pub fn new(
        name: ComponentName,
        forms: Vec<FormRef>,
        sender: Arc<dyn SlotSender>,
        painter: Arc<dyn CanvasPainter>,
        view: View2d,
    ) -> Self {
        Self {
            name,
            forms,
            sender,
            painter,
            words: ChannelWords::standard(),
            view,
            kinds: Vec::new(),
            shown: SharedReading::default(),
        }
    }

    /// The binding of `block` (the block `canvas`).
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block name breaks the word rule.
    pub fn of(
        block: &BlockSpec,
        sender: Arc<dyn SlotSender>,
        painter: Arc<dyn CanvasPainter>,
        view: View2d,
    ) -> Result<Self, TypeProblem> {
        Ok(Self::new(
            ComponentName::parse(&block.name)?,
            block.forms.clone(),
            sender,
            painter,
            view,
        ))
    }

    /// The same binding serving the frame kinds of the form it is about to mount over.
    fn serving(&self, kinds: &[FrameKindDecl], shown: &SharedReading) -> Self {
        Self {
            kinds: kinds.to_vec(),
            shown: shown.clone(),
            ..self.clone()
        }
    }
}

impl CanvasFormBinding {
    /// The report of a command. `move` and `resize` carry the WHOLE new frame of each item (`item`, `x`, `y`, `width`,
    /// `height`: the placement the form showed plus the step), one group per item; an item the form does not show is refused
    /// here and nothing is sent.
    fn report_of(&self, command: &CanvasCommand) -> Result<SlotReport, Reason> {
        let shown = self.shown.get();
        let place = |key: &ItemKey| {
            shown
                .placed()
                .into_iter()
                .find(|(seen, _)| seen == key)
                .map(|(_, place)| place)
                .ok_or_else(|| Reason::refused(404, "no-such-item"))
        };
        let wire = match command.payload() {
            Payload::Move { items, by } => items
                .iter()
                .map(|key| place(key).map(|p| frame_of(key, &p.moved(*by))))
                .collect::<Result<Vec<_>, _>>()?
                .concat(),
            Payload::Resize { item, by } => {
                let next = place(item)?
                    .resized(*by)
                    .ok_or_else(|| Reason::refused(409, "no-size"))?;
                frame_of(item, &next)
            }
            other => other.arguments(),
        };
        Ok(SlotReport::with(command, wire))
    }
}

impl Binding for CanvasFormBinding {
    fn send(&self, command: &CanvasCommand) -> Told {
        match self.report_of(command) {
            Ok(report) => self.sender.send(&report),
            Err(reason) => Ruling::No(reason),
        }
    }

    fn frame_kinds(&self) -> Vec<FrameKindDecl> {
        self.kinds.clone()
    }
}

impl FormBinding for CanvasFormBinding {
    fn component(&self) -> &ComponentName {
        &self.name
    }

    fn forms(&self) -> &[FormRef] {
        &self.forms
    }

    fn mount(&self, form: FormInput, ctx: FlatCtx) -> Result<Box<dyn MountedForm>, BindRefused> {
        let reading = FormReading::of(&form, &self.words).map_err(BindRefused)?;
        let shown = SharedReading::of(reading.clone());
        let binding = self.serving(reading.kinds(), &shown);
        let canvas = Arc::new(Canvas::new(self.view, Arc::new(binding.clone())));
        let _told = canvas.renew(reading.placed(), reading.edges().to_vec());
        canvas.renew_ends(reading.ends().to_vec());
        Ok(Box::new(MountedCanvas {
            canvas,
            shown,
            binding,
            draw: ctx.draw,
        }))
    }
}

/// Pattern: Adapter (instance) – the handle of a bound canvas.
struct MountedCanvas {
    canvas: Arc<Canvas>,
    shown: SharedReading,
    binding: CanvasFormBinding,
    draw: fs_components_form::form_view::DrawCtx,
}

impl Mounted for MountedCanvas {
    fn capabilities(&self) -> Capabilities<'_> {
        self.canvas.capabilities()
    }
}

impl HasState for MountedCanvas {
    fn states(&self) -> &States {
        self.canvas.states()
    }
}

impl MountedFlat for MountedCanvas {
    fn build(&self, room: Room) -> Div {
        self.binding
            .painter
            .paint(&self.canvas, &self.shown, &self.draw, room)
    }
}

impl MountedForm for MountedCanvas {
    /// The form re-read: the items and connectors are renewed. A changed set of frame kinds mounts the canvas again (its
    /// toolbox is made once); a form that does not fit changes nothing.
    fn refresh_form(&self, form: FormInput) -> Result<Told, BindRefused> {
        let reading = FormReading::of(&form, &self.binding.words).map_err(BindRefused)?;
        if reading.kinds() != self.binding.kinds.as_slice() {
            return Err(BindRefused(Reason::refused(409, "frame-kinds-changed")));
        }
        let told = self
            .canvas
            .renew(reading.placed(), reading.edges().to_vec());
        self.canvas.renew_ends(reading.ends().to_vec());
        self.shown.set(reading);
        Ok(told)
    }
}
