//! The answer to "do this".
//!
//! Pattern: Result Object – the four answers of the decision standard, no second yes/no: `No` carries why, `Nothing` = not
//! mine (a key not handled), `NotYet` = under way.

use fs_kernel_decision::Ruling;

use crate::state::Reason;

/// Pattern: Value Object – it was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Done {
    /// Something changed.
    Changed,
    /// It was so already.
    Unchanged,
}

/// What a state object answers when it is told something.
pub type Told = Ruling<Done, Reason>;
