//! E-mail address in ONE line: the single-line variant of [`super::Email`].
//!
//! Pattern: Strategy (one [`BasicField`] implementation, the `Line` variant inside the e-mail kind); the rule is
//! the same `EmailAddress` of the contract crate as in the two-part variant, applied to the whole typed text.

use fs_components_styles::{IconName, icon_names};
use fs_components_words::TextId;
use fs_kernel_types::values::{ContactValue, EmailAddress};

use super::Email;
use crate::field::{BasicField, Segment, is_blank};
use crate::keyboard::KeyboardKind;
use crate::problem::Problem;

/// The e-mail type typed into one field.
#[derive(Debug, Clone, Copy)]
pub struct EmailLine;

const SEGMENTS: [Segment; 1] = [Segment {
    key: "line",
    weight: 1,
    required: true,
}];

impl BasicField for EmailLine {
    fn key(&self) -> &'static str {
        "email"
    }

    fn glyph(&self) -> IconName {
        icon_names::MAIL_MESSAGE_NEW
    }

    fn segments(&self) -> &'static [Segment] {
        &SEGMENTS
    }

    fn keyboard(&self) -> KeyboardKind {
        KeyboardKind::Email
    }

    fn example(&self) -> Option<TextId> {
        Some(TextId::new("hint.email.line"))
    }

    fn problem(&self, parts: &[String]) -> Option<Problem> {
        if is_blank(parts) {
            return None;
        }
        EmailAddress::check(&self.join(parts))
            .err()
            .map(Problem::Contact)
    }

    fn split(&self, text: &str) -> Vec<String> {
        vec![text.trim().to_string()]
    }

    fn join(&self, parts: &[String]) -> String {
        let text = parts.first().map_or("", |p| p.trim());
        if text.contains('@') {
            // the one place that knows how a typed `@` is settled is the two-part variant: same text, same answer
            Email.join(&Email.split(text))
        } else {
            text.to_string()
        }
    }

    fn compact(&self, parts: &[String]) -> String {
        self.join(parts)
    }

    fn cell(&self, parts: &[String]) -> String {
        self.join(parts).to_lowercase()
    }
}
