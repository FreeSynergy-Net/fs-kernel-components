//! Action buttons of a record or a kind: a pure model, no toolkit.
//!
//! Pattern: Facade over a Result Object ([`ActionBar`], built from the `Offers` of the resolved kind) with two ports: the offers are
//! read through `OffersSource` of the interfaces, a press goes out through [`ActionStarter`]. The component draws what the bar says
//! and starts the workflow the offer names; it never names a command, never decides a right (the door decides again at invoke),
//! and holds no variant: direct, confirmed, step by step or approved by another person is the workflow the offer carries, chosen
//! in the settings and resolved with the kind. While a run is open the bar is PENDING and a second press starts nothing. A word the kind does not carry is never in the bar; a locked word is, with its reason.

mod bar;
mod button;
mod icon;
mod starter;
mod words;

pub use bar::ActionBar;
pub use button::{ActionButton, ButtonState};
pub use icon::{IconName, IconNameError};
pub use starter::{ActionStarter, Outcome, Start, StartReply};
pub use words::{ActionWord, ActionWords, WordsError};
