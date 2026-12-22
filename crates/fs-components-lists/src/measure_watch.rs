//! Whether the measure a view is built at changed since its last build.
//!
//! Pattern: Observer (a one-value memory the view asks at every build). A live region keeps what it drew until its state changes, and a
//! resize changes no state; so a view built at a new measure tells its region to draw again. One region name stays for the life of the
//! view (a name per width would make one keyed state per width of a drag-resize).

use std::sync::{Mutex, PoisonError};

/// The measure of the last build of one view.
#[derive(Default)]
pub(crate) struct MeasureWatch(Mutex<Option<String>>);

impl MeasureWatch {
    /// Remember `measure`; true when an earlier build had another one (the first build is never a change).
    pub(crate) fn changed(&self, measure: &str) -> bool {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = last.as_deref().is_some_and(|before| before != measure);
        if last.as_deref() != Some(measure) {
            *last = Some(measure.to_owned());
        }
        changed
    }
}
