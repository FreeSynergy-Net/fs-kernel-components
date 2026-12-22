//! A refusal a component shows: the standard's `fs_kernel_decision::Refusal` (a code and a text object), made from the code and the
//! sentence a host already said in the reader's language.
//!
//! Pattern: Factory – one place that turns "a code and an already-worded sentence" (the edge of the host: a `WriteRefused`, a
//! `Words` lookup) into the standard's `Refusal`, once; everything inside passes the `Refusal`, never a pair of strings.
//! Deviation: none. The sentence is untagged (the host has already chosen the reader's language).

use fs_kernel_decision::{CONFIRM, ReasonCode, ask};

/// The standard's words, re-exported so a crate that builds on the widgets needs no second dependency line for them.
pub use fs_kernel_decision::{Accepted, Refusal, RequestAnswer, Ruling};
use fs_types::BasicValue;
use fs_types::contract_name::CheckedName;
use fs_types::variants::{CommonSets, LanguageChain};
use fs_types::{ObjectName, Surroundings, Text, TextObject, Translated, Variants};

/// The code of a refusal whose code was no dotted lower-case word (a host bug; the sentence is still said, never lost).
pub const BAD_CODE: ReasonCode = ReasonCode::fixed("bad-code");

/// The sentence `said` as a text object (untagged); an empty or multi-line sentence is an empty object (the reader then sees the code).
fn said_object(said: &str) -> TextObject<Text> {
    let said = Text::parse(said)
        .ok()
        .filter(|_| !said.is_empty())
        .map_or_else(Translated::default, Translated::plain);
    let name = ObjectName::parse("refusal.said").expect("a constant of the right form");
    TextObject::new(name, said)
}

/// A refusal with `code` and the sentence `said`; a `code` that is no dotted lower-case word becomes [`BAD_CODE`].
///
/// # Panics
/// Never: the name of the text object is a constant of the right form.
#[must_use]
pub fn refusal(code: &str, said: &str) -> Refusal {
    Refusal::new(
        ReasonCode::parse(code).unwrap_or(BAD_CODE),
        said_object(said),
    )
}

/// The answer "done".
#[must_use]
pub fn accepted() -> RequestAnswer {
    Ruling::Yes(Accepted::new())
}

/// The answer "no" with `code` and the sentence `said` (see [`refusal`]).
#[must_use]
pub fn refused(code: &str, said: &str) -> RequestAnswer {
    Ruling::No(refusal(code, said))
}

/// The answer "ask first" with the question `text` (the request comes again with the confirmation set).
#[must_use]
pub fn asking(text: &str) -> RequestAnswer {
    ask(Some(said_object(text)))
}

/// The question of an "ask first" answer, for the reader; `None` when `answer` does not ask or asks without a sentence.
#[must_use]
pub fn question_of(answer: &RequestAnswer) -> Option<String> {
    let Ruling::NotYet(pending) = answer else {
        return None;
    };
    let need = pending
        .wake()
        .1
        .iter()
        .find(|need| need.key() == Some(&CONFIRM))?;
    let said = need.said()?.show(&around()).into_value()?;
    Some(BasicValue::canonical(said))
}

fn around() -> Surroundings {
    Surroundings::new(LanguageChain::new(Vec::new()), CommonSets::default())
}

/// The sentence of `refusal` for the reader (the code when it has none).
#[must_use]
pub fn sentence(refusal: &Refusal) -> String {
    refusal.said(&around())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sentence_comes_back() {
        let r = refusal("no-right", "You may not.");
        assert_eq!(r.code().as_str(), "no-right");
        assert_eq!(sentence(&r), "You may not.");
    }

    #[test]
    fn no_sentence_says_the_code() {
        assert_eq!(sentence(&refusal("busy", "")), "busy");
    }

    #[test]
    fn an_answer_asks_and_says_what() {
        assert_eq!(
            question_of(&asking("Move anyway?")).as_deref(),
            Some("Move anyway?")
        );
        assert_eq!(question_of(&accepted()), None);
        assert_eq!(question_of(&refused("busy", "x")), None);
    }

    #[test]
    fn a_bad_code_keeps_the_sentence() {
        let r = refusal("Not A Code", "Still said.");
        assert_eq!(r.code(), &BAD_CODE);
        assert_eq!(sentence(&r), "Still said.");
    }
}
