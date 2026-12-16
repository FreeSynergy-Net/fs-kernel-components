//! The sending side of a form-bound canvas.
//!
//! Pattern: Port (Strategy, with a Null Object) – the forms host maps the slot of a report to the module command by the layout's
//! `[[action]]` rows, carries it out and answers `Told`; the canvas knows no command table and no module command name.
//! `NotYet` = fired, the answer is still pending; a stale revision is `No` (conflict), never `NotYet`.

use fs_components_form::capability::Told;
use fs_components_form::state::Reason;
use fs_kernel_decision::Ruling;

use crate::SlotReport;

/// Pattern: Port – whoever carries out the slot reports of a canvas (slot word + named text arguments).
pub trait SlotSender: Send + Sync {
    /// Carry out `report`. `Yes` = done, `No` = refused (the canvas changes nothing), `NotYet` = under way.
    fn send(&self, report: &SlotReport) -> Told;
}

/// Pattern: Null Object – nobody sends: every report is refused (no say).
pub struct NoSender;

impl SlotSender for NoSender {
    fn send(&self, _report: &SlotReport) -> Told {
        Ruling::No(Reason::no_say())
    }
}
