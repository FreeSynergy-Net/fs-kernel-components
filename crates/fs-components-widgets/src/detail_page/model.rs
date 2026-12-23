//! What the page of one record talks about.
//!
//! Pattern: Value objects, neutral: sections of labelled fields. Nothing here knows what a record is made of (a person, a task, a
//! program); the kind of a field only chooses its symbol and its actions on the card.

use crate::icon::{IconName, icon_names};
use fs_components_core::actor_mark::Mark;
use fs_components_form::form_read::TargetType;

/// What kind of thing a field holds, so its card has the right symbol and the right actions. The source says it (from the type of
/// the field, the block of the contract); the page never guesses it from the value.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    /// Not said: the card has the plain symbol and only the copy action.
    #[default]
    Text,
    /// An e-mail address: write a mail, copy.
    Mail,
    /// A phone number: copy.
    Phone,
    /// A postal address: copy.
    Address,
    /// A date (birthday, ...): copy.
    Date,
}

impl FieldKind {
    /// The kind a building block of the contract (`field-email`, `field-phone` ...) stands for; any other block is plain text.
    #[must_use]
    pub fn of_block(block: &str) -> Self {
        match block {
            "field-email" => Self::Mail,
            "field-phone" => Self::Phone,
            "field-address" => Self::Address,
            "field-date" | "field-date-time" => Self::Date,
            _ => Self::Text,
        }
    }

    /// The symbol of the kind.
    #[must_use]
    pub fn glyph(self) -> IconName {
        match self {
            Self::Mail => icon_names::MAIL_MESSAGE_NEW,
            Self::Phone => icon_names::CALL_START,
            Self::Address => icon_names::FREESYNERGY_PLACE,
            Self::Date => icon_names::X_OFFICE_CALENDAR,
            Self::Text => icon_names::DIALOG_INFORMATION,
        }
    }
}

/// One labelled field of a record: one label, one or several values (RFC 6350 / RFC 9553: `emails` has one entry per address).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// What the field is.
    pub label: String,
    /// The values, in order; empty ones are not drawn.
    pub values: Vec<String>,
    /// What it holds; `Text` = not said.
    pub kind: FieldKind,
    /// The type the field refers to (`FieldInfo::target`); `Some` = every value is a reference. The page adds no action of its
    /// own: the caller adds the actions of the referenced record to the card of a value.
    pub target: Option<TargetType>,
    /// The record keys of the values of a reference, in the order of `values` (empty for a field that refers to nothing).
    pub keys: Vec<String>,
}

impl Field {
    /// A field with one value.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self::many(label, vec![value.into()])
    }

    /// A field with several values (one card each, under the one label).
    pub fn many(label: impl Into<String>, values: Vec<String>) -> Self {
        Self {
            label: label.into(),
            values,
            kind: FieldKind::Text,
            target: None,
            keys: Vec::new(),
        }
    }

    /// This field as a reference to `target`: `keys` are the records its values stand for, in the order of the values.
    #[must_use]
    pub fn referring(mut self, target: Option<TargetType>, keys: Vec<String>) -> Self {
        self.target = target;
        self.keys = keys;
        self
    }

    /// The record the value at `index` of `values` refers to; `None` for a field without a target or a value without a key.
    #[must_use]
    pub fn key_at(&self, index: usize) -> Option<&str> {
        self.target.as_ref()?;
        self.keys
            .get(index)
            .map(String::as_str)
            .filter(|k| !k.is_empty())
    }

    /// This field, saying what it holds.
    #[must_use]
    pub fn kind(mut self, kind: FieldKind) -> Self {
        self.kind = kind;
        self
    }

    /// The values that are drawn with their place in `values`: not empty after trimming.
    pub fn shown_at(&self) -> impl Iterator<Item = (usize, &str)> {
        self.values
            .iter()
            .map(String::as_str)
            .enumerate()
            .filter(|(_, v)| !v.trim().is_empty())
    }

    /// The values that are drawn: not empty after trimming.
    pub fn shown(&self) -> impl Iterator<Item = &str> {
        self.values
            .iter()
            .map(String::as_str)
            .filter(|v| !v.trim().is_empty())
    }
}

/// Fields that belong together, under a heading.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// The heading; an empty text shows none.
    pub title: String,
    /// The fields.
    pub fields: Vec<Field>,
}

impl Section {
    /// A section.
    pub fn new(title: impl Into<String>, fields: Vec<Field>) -> Self {
        Self {
            title: title.into(),
            fields,
        }
    }
}

/// One record, to be read.
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sheet {
    /// What to call the record.
    pub title: String,
    /// A short text under the title (empty = none).
    pub summary: String,
    /// The state of the record in the module's words (empty = none).
    pub state: String,
    /// Markings that must be seen at once (the kind of an actor: an AI).
    pub marks: Vec<Mark>,
    /// The details.
    pub sections: Vec<Section>,
    /// A picture: a `data:` URI, a local file or a URL. Without one (or one that cannot be loaded) the sheet shows the initials of
    /// the title.
    pub image: Option<String>,
    /// The record is nobody and nothing pictures it: no face, no initials ([`Sheet::without_face`]).
    pub faceless: bool,
}

impl Sheet {
    /// A sheet.
    pub fn new(title: impl Into<String>, sections: Vec<Section>) -> Self {
        Self {
            title: title.into(),
            sections,
            ..Self::default()
        }
    }

    /// This sheet with a picture.
    #[must_use]
    pub fn with_image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// This sheet without a face.
    #[must_use]
    pub fn without_face(mut self) -> Self {
        self.faceless = true;
        self
    }

    /// This sheet with a short text under the title.
    #[must_use]
    pub fn with_summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    /// This sheet with a mark, when there is one.
    #[must_use]
    pub fn with_mark(mut self, mark: Option<Mark>) -> Self {
        self.marks.extend(mark);
        self
    }

    /// This sheet with a state.
    #[must_use]
    pub fn with_state(mut self, state: impl Into<String>) -> Self {
        self.state = state.into();
        self
    }
}
