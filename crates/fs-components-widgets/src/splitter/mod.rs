//! `splitter`: a movable divider between two panes (the window splitter).
//!
//! Pattern: State (`model.rs`, pure: the position in percent, the limits, collapse) + Observer (`view.rs`: `Live` draws the contents of the panes again
//! when the divider is let go, after a key, and while it is dragged once the pointer has been still for `PAUSE_MS` (at the latest every `CAP_MS`); while it is dragged the panes only change their size in place (`sizes.rs`, signals the
//! layout follows), and the divider's own element stays so a drag is not cut off) + Adapter. WAI-ARIA APG, window splitter: the divider
//! is a focusable `separator` with `aria-valuenow` (the size of the first pane in percent), `aria-valuemin`, `aria-valuemax`,
//! `aria-controls` (the first pane) and `aria-orientation` (`vertical` for a divider between left and right panes, as ARIA says),
//! named by `aria-label`. Left and Right (Up and Down for panes one above the other) move it by a step, Home and End go to the least and
//! the greatest size, Enter collapses the first pane and Enter again gives it back (in a Blinc window Space does the same: the window hands Enter and Space over as one key). The pointer drags it. Limits: two panes only;
//! the size is computed from the width given to `build`; the first pane's collapsed state is only the position 0.

mod catch_up;
mod model;
mod sizes;
mod styles;
mod view;

pub use catch_up::{CAP_MS, PAUSE_MS};
pub use model::{Outcome, State};
pub use styles::STYLES;
pub use view::Splitter;
