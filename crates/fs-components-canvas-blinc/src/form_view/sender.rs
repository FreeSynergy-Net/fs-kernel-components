//! The slot reports of the canvas as calls of the write port of the host.
//!
//! Pattern: Adapter (the `SlotSender` port over `FormWrite`) – the slot word of the report is the gesture (`create`, `move`, ...),
//! the named text arguments are the arguments of the call; the host finds the `[[action]]` that binds the slot to its command.
//! The view names no module command. A gesture the host does not allow is `No` with the host's code (the control is locked), an
//! accepted call reads the form again and the canvas is renewed.

use std::sync::{Arc, OnceLock};

use fs_components_canvas::{SlotReport, SlotSender, payload_arg};
use fs_components_core::flat::MountedForm;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteRefused};
use fs_components_form::capability::{Done, Told};
use fs_components_form::state::Reason;
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;

use super::permits::Permits;

/// The status of a refusal by the lock of the host (no right, unbound), and by the host or module when asked to do it.
const LOCKED: u16 = 403;
const REFUSED: u16 = 409;

/// Pattern: Adapter – the sender over the write port.
pub(crate) struct WriteSender {
    write: Arc<dyn FormWrite>,
    reread: Arc<dyn Fn() -> FormInput + Send + Sync>,
    mounted: Arc<OnceLock<Arc<dyn MountedForm>>>,
    permits: Arc<Permits>,
}

impl WriteSender {
    /// A sender that writes through `write`, reads the form again with `reread` after an accepted call and hands it to the
    /// canvas once `mounted` is set (the sender exists before the canvas does).
    pub(crate) fn new(
        write: Arc<dyn FormWrite>,
        reread: Arc<dyn Fn() -> FormInput + Send + Sync>,
        mounted: Arc<OnceLock<Arc<dyn MountedForm>>>,
        permits: Arc<Permits>,
    ) -> Self {
        Self {
            write,
            reread,
            mounted,
            permits,
        }
    }

    /// The form as the module says it now goes to the canvas; a form the canvas refuses (other frame kinds) leaves it as it is,
    /// the host mounts the view again.
    fn renew(&self) {
        if let Some(mounted) = self.mounted.get() {
            let _told = mounted.refresh_form((self.reread)());
            self.permits.tell(mounted.as_ref());
        }
    }
}

fn reason(status: u16, refused: &WriteRefused) -> Reason {
    Reason::refused(status, &refused.code)
}

/// The record a report is about: its one item (a group of items has none).
fn record_of(report: &SlotReport) -> Option<&str> {
    let mut items = report
        .arguments()
        .iter()
        .filter(|arg| arg.name().as_str() == payload_arg::ITEM);
    let first = items.next()?;
    items.next().is_none().then(|| first.value().as_text())
}

fn arguments_of(report: &SlotReport) -> Vec<WriteArg> {
    report
        .arguments()
        .iter()
        .map(|arg| WriteArg::text(arg.name().as_str(), arg.value().as_text()))
        .collect()
}

impl SlotSender for WriteSender {
    fn send(&self, report: &SlotReport) -> Told {
        let gesture = Gesture::new(report.slot().as_str());
        let (record, args) = (record_of(report), arguments_of(report));
        if let Err(refused) = self.write.may_fire_with(gesture, record, &args) {
            return Ruling::No(reason(LOCKED, &refused));
        }
        match self.write.fire(gesture, record, &args) {
            Ok(_done) => {
                self.renew();
                Ruling::Yes(Done::Changed)
            }
            Err(refused) => Ruling::No(reason(REFUSED, &refused)),
        }
    }
}
