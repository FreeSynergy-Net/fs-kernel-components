//! The limits of a canvas, from data.
//!
//! Pattern: Value Object – the numbers a canvas and its tools obey (arrow step, note size, drag threshold, reach of a
//! handle); the default ships as data (`data/canvas.toml`), a program or a profile may hand another set.

use fs_components_form::capability::LinkKind;
use fs_components_form::view2d::{Span, ViewProblem};
use fs_kernel_types::contract_name::CheckedName;

use fs_components_form::view2d::table::{bad, parse, span, word};

/// What a canvas and its tools obey.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasLimits {
    step: Span,
    note_width: Span,
    note_height: Span,
    drag: Span,
    handle: Span,
    connector: Span,
    kind: LinkKind,
}

impl CanvasLimits {
    /// The default, from `data/canvas.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/canvas.toml")).expect("data/canvas.toml is valid")
    }

    /// Limits from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong; `NotPositive` for a length that is not above zero.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let t = parse(text)?;
        Ok(Self {
            step: span(&t, "move", "step")?,
            note_width: span(&t, "note", "width")?,
            note_height: span(&t, "note", "height")?,
            drag: span(&t, "pointer", "drag_pixels")?,
            handle: span(&t, "pointer", "handle_pixels")?,
            connector: span(&t, "pointer", "connector_pixels")?,
            kind: LinkKind::parse(word(&t, "connect", "kind")?)
                .map_err(|e| bad(&format!("connect.kind: {e:?}")))?,
        })
    }

    /// What one arrow key moves the selection (world units).
    #[must_use]
    pub fn step(&self) -> Span {
        self.step
    }

    /// The size of a new note (world units): across, down.
    #[must_use]
    pub fn note_size(&self) -> (Span, Span) {
        (self.note_width, self.note_height)
    }

    /// How far a press must travel (pixels) before it is a drag.
    #[must_use]
    pub fn drag(&self) -> Span {
        self.drag
    }

    /// How near (pixels) a press must be to a resize handle.
    #[must_use]
    pub fn handle(&self) -> Span {
        self.handle
    }

    /// How near (pixels) a press must be to a connector.
    #[must_use]
    pub fn connector(&self) -> Span {
        self.connector
    }

    /// The kind of link a new connector has.
    #[must_use]
    pub fn kind(&self) -> &LinkKind {
        &self.kind
    }
}
