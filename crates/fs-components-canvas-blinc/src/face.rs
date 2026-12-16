//! What an item looks like on the canvas.
//!
//! Pattern: Value Object – the words and the kind of surface of one item; the owner of the items says them, the canvas draws
//! them in the style. It holds no colour and no size.

/// Pattern: Value Object – the kind of surface: a card, a note (a free text on the canvas), or a plain drawn box or line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    /// A card of the board.
    #[default]
    Card,
    /// A note.
    Note,
    /// A plain outlined box (a drawn rectangle or ellipse, for now), no text.
    Box,
    /// A plain line across the box of the item: from the top-left to the bottom-right corner, or, when `rising`, from the
    /// bottom-left to the top-right corner.
    Segment {
        /// Whether the line runs upward to the right.
        rising: bool,
    },
}

/// Pattern: Value Object – the title, an optional line below it, and the surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    title: String,
    body: Option<String>,
    surface: Surface,
}

impl Face {
    /// A card with `title`.
    #[must_use]
    pub fn card(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: None,
            surface: Surface::Card,
        }
    }

    /// A note with `text`.
    #[must_use]
    pub fn note(text: impl Into<String>) -> Self {
        Self {
            title: text.into(),
            body: None,
            surface: Surface::Note,
        }
    }

    /// A plain drawn box.
    #[must_use]
    pub fn outline() -> Self {
        Self {
            title: String::new(),
            body: None,
            surface: Surface::Box,
        }
    }

    /// A plain drawn line across the box of the item (`rising`: from the bottom-left to the top-right corner).
    #[must_use]
    pub fn segment(rising: bool) -> Self {
        Self {
            title: String::new(),
            body: None,
            surface: Surface::Segment { rising },
        }
    }

    /// The same face with a line below the title.
    #[must_use]
    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// The title (the text of a note).
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The line below the title, if any.
    #[must_use]
    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// The kind of surface.
    #[must_use]
    pub fn surface(&self) -> Surface {
        self.surface
    }
}
