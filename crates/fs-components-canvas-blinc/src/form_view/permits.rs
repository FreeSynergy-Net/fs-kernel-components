//! What the host allows, told to the canvas.
//!
//! Pattern: Observer relay (Tell, don't ask) – the view decides nothing: it asks the write port of the host which gestures may fire
//! and tells the canvas the answer as its states. Shown = the form is mounted and read; usable = the host lets at least one gesture
//! of the canvas fire; writable = it lets at least one gesture that changes the form fire. Told again after every re-read.

use std::sync::Arc;

use fs_components_core::flat::MountedForm;
use fs_components_core::form_write::{FormWrite, Gesture, WriteRefused};
use fs_components_form::state::{Allowed, Aspect, Reason};
use fs_kernel_decision::Ruling;

use super::start::Start;

/// The status of a refusal by the host's lock.
const LOCKED: u16 = 403;

/// Pattern: Observer relay – the host's answers as the canvas's states.
pub(crate) struct Permits {
    write: Arc<dyn FormWrite>,
    usable: Vec<String>,
    writable: Vec<String>,
}

impl Permits {
    /// The relay over `write`; the gesture lists are data.
    pub(crate) fn new(write: Arc<dyn FormWrite>, start: &Start) -> Self {
        Self {
            write,
            usable: start.slots("use"),
            writable: start.slots("write"),
        }
    }

    /// Yes while one of `slots` may fire, else No with the host's reason (the first one).
    fn ruling(&self, slots: &[String]) -> Ruling<Allowed, Reason> {
        let mut first: Option<WriteRefused> = None;
        for slot in slots {
            match self.write.may_fire(Gesture::new(slot), None) {
                Ok(()) => return Ruling::Yes(Allowed),
                Err(refused) => {
                    first.get_or_insert(refused);
                }
            }
        }
        Ruling::No(first.map_or_else(Reason::no_say, |r| Reason::refused(LOCKED, &r.code)))
    }

    /// Tell the mounted canvas what the host allows now.
    pub(crate) fn tell(&self, canvas: &dyn MountedForm) {
        let _ = canvas.tell(Aspect::Show, Ruling::Yes(Allowed));
        let _ = canvas.tell(Aspect::Use, self.ruling(&self.usable));
        let _ = canvas.tell(Aspect::Write, self.ruling(&self.writable));
    }
}
