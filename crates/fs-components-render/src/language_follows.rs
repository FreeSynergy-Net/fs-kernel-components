//! The language of a running window follows the setting `fs.shell.language`.
//!
//! Pattern: Observer — [`LanguageFollows`] is an `fs_kernel_settings::OnChange` beside `StyleFollows`, handed to `Settings::observe` by the
//! same registration ([`crate::follow_all`]); no second mechanism. The value is parsed ONCE here, at the edge, into a
//! `LanguageChain` (the wanted language, then English, the end of the ADR 0057 chain; the narrowing `de-AT` to `de` is the chain's
//! own lookup). A value that is no language keeps the chain the window has. Region formats (dates, numbers, first weekday) are
//! another axis (`fs.look.format`): nothing of them is derived from the language here.

use fs_kernel_types::variants::LanguageChain;
use fs_kernel_types::{BasicValue, Language};
use fs_kernel_settings::{Change, LANGUAGE, OnChange, Value};

use crate::SessionSurroundings;
use crate::style_follows::full_key;

/// Applies the language setting to the surroundings of the session.
#[derive(Clone, Debug)]
pub struct LanguageFollows {
    around: SessionSurroundings,
}

impl LanguageFollows {
    /// Follows the settings for the session `around`.
    pub fn new(around: SessionSurroundings) -> Self {
        Self { around }
    }

    /// The chain a language asks for: it, then English.
    fn chain_of(language: Language) -> LanguageChain {
        let english = Language::parse("en").ok();
        LanguageChain::new(std::iter::once(language).chain(english).collect())
    }

    /// A setting `key` has `value` now: take the language when it is ours. True when the surroundings were replaced (the view is
    /// asked to be built again); a value that is no language changes nothing.
    pub fn apply(&self, key: &str, value: &Value) -> bool {
        if key != full_key(LANGUAGE) {
            return false;
        }
        let language = match value {
            Value::Language(language) => language.clone(),
            Value::Text(word) | Value::Choice(word) => match Language::parse(word) {
                Ok(language) => language,
                Err(_) => return false,
            },
            _ => return false,
        };
        self.around.replace_languages(Self::chain_of(language));
        if blinc_core::BlincContextState::is_initialized() {
            blinc_core::BlincContextState::get().request_rebuild();
        }
        true
    }
}

impl OnChange for LanguageFollows {
    fn changed(&self, change: &Change) {
        self.apply(change.key.as_str(), &change.after.value);
    }
}
