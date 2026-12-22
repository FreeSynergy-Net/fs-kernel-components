//! `picture-view`: what the host answers for the reference decides the sentence; each answer has its own, in English and German.
//!
//! Mutants (each must turn a test red):
//! - `Refused` is shown like `Missing`                                  -> `each_answer_of_the_host_has_its_own_sentence`
//! - `TooLarge` is shown like `Unavailable`                             -> `each_answer_of_the_host_has_its_own_sentence`
//! - the sentence of `Refused` names the reason ("rights")              -> `refused_does_not_say_why`
//! - a value that is no reference is shown as "missing"                  -> `a_value_that_is_no_reference_never_reaches_the_host`
//! - `NoContents` answers `Missing` instead of `NotAvailable`           -> `a_host_without_contents_says_not_available`

mod common;
mod picture_support;

use common::serial;
use fs_components_core::contents::{ContentOutcome, Contents, NoContents};
use fs_components_words::Locale;
use fs_kernel_types::{BasicValue, Reference};
use picture_support::{KNOWN, drawn, host, host_saying, images, input, texts};

fn sentence(answer: ContentOutcome, locale: Locale) -> String {
    let h = host_saying(answer);
    let tree = drawn(
        input(&[
            ("label", "x"),
            ("media", KNOWN),
            ("media-type", "image/png"),
        ]),
        &h,
        locale,
    );
    assert_eq!(images(&tree), 0, "no picture for a refused answer");
    let note = tree.query_by_id("picture-view-note").expect("a sentence");
    let _ = note;
    texts(&tree)
        .into_iter()
        .find(|t| t != "x")
        .expect("the sentence")
}

#[test]
fn each_answer_of_the_host_has_its_own_sentence() {
    let _one = serial();
    let en = |a| sentence(a, Locale::english());
    let de = |a| sentence(a, Locale::parse("de").expect("de"));
    let answers = [
        (
            ContentOutcome::Missing,
            "There is no picture for this entry.",
        ),
        (ContentOutcome::Refused, "This picture is not shown here."),
        (
            ContentOutcome::TooLarge,
            "The picture is too large to show.",
        ),
        (
            ContentOutcome::NotAvailable,
            "The picture cannot be loaded here.",
        ),
    ];
    let mut seen = Vec::new();
    for (answer, said) in answers {
        assert_eq!(en(answer.clone()), said);
        let german = de(answer);
        assert_ne!(german, said, "a German twin");
        seen.push(german);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 4, "four answers, four German sentences");
}

#[test]
fn refused_does_not_say_why() {
    let _one = serial();
    let said = sentence(ContentOutcome::Refused, Locale::english()).to_lowercase();
    for word in [
        "right",
        "permission",
        "allowed",
        "policy",
        "because",
        "secret",
    ] {
        assert!(!said.contains(word), "{said}");
    }
}

#[test]
fn a_value_that_is_no_reference_never_reaches_the_host() {
    let _one = serial();
    let h = host(Vec::new());
    let tree = drawn(
        input(&[
            ("label", "x"),
            ("media", "ref-1"),
            ("media-type", "image/png"),
        ]),
        &h,
        Locale::english(),
    );
    assert!(h.asked.lock().unwrap().is_empty());
    assert!(texts(&tree).contains(&"The picture cannot be loaded here.".to_owned()));
}

#[test]
fn a_host_without_contents_says_not_available() {
    let reference = Reference::parse(KNOWN).expect("a reference");
    assert_eq!(NoContents.content(&reference), ContentOutcome::NotAvailable);
}
