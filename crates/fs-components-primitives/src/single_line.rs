//! A single-line text field takes no new line: Ctrl+Enter and Shift+Enter are cancelled while a one-line input has the keyboard.
//!
//! Pattern: Decorator - wraps an element with one key hook that cancels the default action of a "new line" press, so the press
//! cannot become text or reach a handler that grows the field; Enter alone is left alone (it submits where the field has a submit).

use blinc_layout::div::Div;
use blinc_layout::widgets::text_input::has_focused_text_input;

/// The key code of Enter, as a Blinc window delivers it (the DOM code).
const ENTER: u32 = 13;

/// Whether this press is a "new line" press: Enter with Ctrl or Shift.
pub(crate) fn asks_for_new_line(code: u32, shift: bool, ctrl: bool) -> bool {
    code == ENTER && (shift || ctrl)
}

/// `element` with the hook that makes every one-line input below the keyboard ignore Ctrl+Enter and Shift+Enter.
pub fn keep_single_line(element: Div) -> Div {
    element.on_key_down(|ctx| {
        if has_focused_text_input() && asks_for_new_line(ctx.key_code, ctx.shift, ctx.ctrl) {
            ctx.prevent_default();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::asks_for_new_line;

    #[test]
    fn only_enter_with_shift_or_ctrl_asks_for_a_new_line() {
        assert!(asks_for_new_line(13, true, false));
        assert!(asks_for_new_line(13, false, true));
        assert!(!asks_for_new_line(13, false, false));
        assert!(!asks_for_new_line(65, true, true));
    }
}
