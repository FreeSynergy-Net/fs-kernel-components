//! `fs-kernel-components-looks`: the base of "a value with an exchangeable look behind one trait" (clock, weather icon, and every kind that
//! follows). A kind of value has ONE component; the way it looks is a [`Look`] object chosen by a settings word and found by name in
//! the [`LookRegistry`] of the kind. An unknown word gives the default look and a notice, never nothing.
//!
//! Std only: no Blinc, no clock, no OS call, so the base stays WASM and WASI friendly. What a look returns is the description the
//! kind's component paints with the shared primitives; the base holds no drawing.
//!
//! Pattern: Strategy (`Look`) + Registry by name (`LookRegistry`, over `fs-kernel-registry`) + Null Object (the default look). This file only declares modules
//! and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

#[cfg(feature = "conformance")]
mod kit;
mod look;
mod name;
mod registry;

#[cfg(feature = "conformance")]
pub use kit::looks_kit;
pub use look::Look;
pub use name::{LOOK_NAME_MAX, LookName};
pub use registry::{LookRefused, LookRegistry, Resolved, UnknownLook};
