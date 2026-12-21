//! The only place where a [`KeyboardKind`] becomes the input type of Blinc.
//!
//! Pattern: Adapter — the trait [`crate::BasicField`] says the keyboard in the words of the HTML standard; this maps them to
//! `InputType` of the toolkit. A part of a split value does not take it (an e-mail's local part is not an address).

use blinc_layout::widgets::text_input::InputType;

use crate::keyboard::KeyboardKind;

/// The Blinc input type for `kind`.
pub fn input_type(kind: KeyboardKind) -> InputType {
    match kind {
        KeyboardKind::Text => InputType::Text,
        KeyboardKind::Email => InputType::Email,
        KeyboardKind::Tel => InputType::Tel,
        KeyboardKind::Url => InputType::Url,
        KeyboardKind::Numeric => InputType::Integer,
        KeyboardKind::Password => InputType::Password,
    }
}
