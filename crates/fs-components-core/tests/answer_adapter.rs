//! The deprecated `Answer` / `Question` / `Reason` convert to and from the standard's `RequestAnswer` (a Ruling) without losing a word.
//!
//! Pattern: none (tests). Against the public API only.
#![allow(deprecated)]

use fs_components_core::answer::{Answer, Question, Reason};
use fs_kernel_decision::{Ruling, asks_confirm};
use fs_types::variants::{CommonSets, LanguageChain};
use fs_types::{BasicValue, Language, ObjectName, Surroundings};

fn around() -> Surroundings {
    Surroundings::new(
        LanguageChain::new(vec![Language::parse("en").expect("a language")]),
        CommonSets::default(),
    )
}

fn said() -> ObjectName {
    ObjectName::parse("request.said").expect("a name")
}

#[test]
fn accepted_is_yes_and_back() {
    let new = Answer::Accepted
        .to_request_answer(said())
        .expect("converts");
    assert!(matches!(new, Ruling::Yes(_)));
    assert_eq!(
        Answer::from_request_answer(&new, &around()),
        Some(Answer::Accepted)
    );
}

#[test]
fn a_refusal_keeps_its_code_and_its_sentence() {
    let old = Answer::Refused(Reason::new(
        "bind-error-field-hidden",
        "The field is hidden.",
    ));
    let new = old.to_request_answer(said()).expect("converts");
    assert!(matches!(new, Ruling::No(_)));
    assert_eq!(Answer::from_request_answer(&new, &around()), Some(old));
}

#[test]
fn a_refusal_without_a_sentence_says_its_code() {
    let old = Reason::new("locked", "");
    let back = Reason::from_refusal(&old.to_refusal(said()).expect("converts"), &around());
    assert_eq!(back.said(), "locked");
}

#[test]
fn a_question_is_the_confirm_need() {
    let old = Answer::Ask(Question::new("Move it anyway?"));
    let new = old.to_request_answer(said()).expect("converts");
    assert!(asks_confirm(&new));
    assert_eq!(Answer::from_request_answer(&new, &around()), Some(old));
}

#[test]
fn a_code_that_is_not_a_dotted_word_is_refused_not_bent() {
    assert!(Reason::new("Not A Code", "x").to_refusal(said()).is_err());
}
