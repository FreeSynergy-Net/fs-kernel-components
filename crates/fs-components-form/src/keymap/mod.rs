//! The key map: what a key means to a kind of widget, as data, and how a press is told to the widget as an action word.
//!
//! Pattern: Adapter + Command – the adapter (`fs-components-core` `bind_keys`, this module's data parse and `key.rs`) is the ONE place
//! that knows [`crate::key::Key`]; it asks the [`KeyMap`] (default, then the kind, then the person) which word a [`Chord`] means for
//! a [`WidgetKind`], and tells the widget the WORD ([`Acts`]) or, for an object action, starts the bound workflow
//! ([`ObjectActions`]). The words, chords and defaults are `data/key-actions.toml`.

mod acts;
mod chord;
mod error;
mod load;
mod map;
mod route;
mod words;

pub use acts::{Acts, NoObjectActions, ObjectActions};
pub use chord::{Chord, PrimaryIs};
pub use error::KeyMapError;
pub use map::{KeyMap, Layer, Meaning};
pub use route::KeyRoute;
pub use words::{Family, WidgetKind, command, parse_word, word};
