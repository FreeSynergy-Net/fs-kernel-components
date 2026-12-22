//! Phone number in ONE line: the single-line variant of [`super::Phone`].
//!
//! Pattern: Strategy (one [`BasicField`] implementation, the `Line` variant inside the phone kind); the rule is
//! the same `PhoneNumber` (E.164) of the contract crate as in the two-part variant, applied to the whole typed text.

use fs_components_styles::{IconName, icon_names};
use fs_components_words::TextId;
use fs_kernel_types::values::{ContactValue, PhoneNumber};

use crate::field::{BasicField, Segment, is_blank};
use crate::keyboard::KeyboardKind;
use crate::problem::Problem;

/// The phone type typed into one field.
#[derive(Debug, Clone, Copy)]
pub struct PhoneLine;

const SEGMENTS: [Segment; 1] = [Segment {
    key: "line",
    weight: 1,
    required: true,
}];

impl BasicField for PhoneLine {
    fn key(&self) -> &'static str {
        "phone"
    }

    fn glyph(&self) -> IconName {
        icon_names::CALL_START
    }

    fn segments(&self) -> &'static [Segment] {
        &SEGMENTS
    }

    fn keyboard(&self) -> KeyboardKind {
        KeyboardKind::Tel
    }

    fn example(&self) -> Option<TextId> {
        Some(TextId::new("hint.phone.line"))
    }

    fn problem(&self, parts: &[String]) -> Option<Problem> {
        if is_blank(parts) {
            return None;
        }
        PhoneNumber::check(parts[0].trim())
            .err()
            .map(Problem::Contact)
    }

    fn split(&self, text: &str) -> Vec<String> {
        vec![text.trim().to_string()]
    }

    fn join(&self, parts: &[String]) -> String {
        let text = parts.first().map_or("", |p| p.trim()).to_string();
        PhoneNumber::parse(&text).map_or(text, |p| p.as_str().to_string())
    }

    fn compact(&self, parts: &[String]) -> String {
        parts
            .first()
            .map_or_else(String::new, |p| p.trim().to_string())
    }

    fn cell(&self, parts: &[String]) -> String {
        self.join(parts)
    }
}
