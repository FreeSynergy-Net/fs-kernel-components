//! What a program says to a request of a component: done, refused with a reason, or a question first.
//!
//! DEPRECATED (interfaces 0.7.2, part E): the answer is now the standard's `fs_kernel_decision::RequestAnswer` (a `Ruling<Accepted, Refusal>`),
//! its reason `Refusal` (a code and a text object), its question the `confirm` need (`ask`). `Answer`, `Question` and `Reason` stay
//! as an adapter over those types (Strangler Fig): they hold no rule of their own, the conversions below go through the new types.
//! The old shape is removed at the next breaking release; new code uses the new types.
//!
//! Pattern: Value objects (plain data, compared by value). One model for every component that asks a program to do something (a
//! card put down, a board move, a slot that cannot be shown): the same `Reason`, no conversion between them. Every sentence is
//! already in the reader's language (the program's data); the component only shows it.

// The adapter itself names the deprecated types it adapts.
#![allow(deprecated)]

use fs_kernel_decision::{
    Accepted, CONFIRM, NO_SAY, Needed, Pending, ReasonCode, Refusal, RequestAnswer, Ruling, ask,
};
use fs_types::contract_name::CheckedName;
use fs_types::{
    BasicValue, ObjectName, Surroundings, Text, TextObject, Translated, TypeProblem, Variants,
};

/// The sentence of an old answer as a text object `name`: no text is an empty object (a refusal then says its code).
fn said_object(name: ObjectName, text: &str) -> Result<TextObject<Text>, TypeProblem> {
    if text.is_empty() {
        return Ok(TextObject::new(name, Translated::default()));
    }
    Ok(TextObject::new(name, Translated::plain(Text::parse(text)?)))
}

/// Why something is not possible, said by the program: a code for logs and tests, a sentence for the reader. The same type as the
/// reason of a hidden or missing slot (`SlotReason` of the fields crate): one model.
#[deprecated(
    since = "0.10.0",
    note = "use fs_kernel_decision::Refusal (a code and a text object); convert with Reason::to_refusal / Reason::from_refusal"
)]
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// The code, for example `bind-error-field-hidden`.
    pub code: String,
    /// The sentence, already in the reader's language.
    pub text: String,
}

impl Reason {
    /// A reason.
    pub fn new(code: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            text: text.into(),
        }
    }

    /// This reason as the standard's [`Refusal`]; the sentence becomes the text object `said` (no language is known, so it is untagged).
    ///
    /// # Errors
    /// The code is not a dotted lower-case word, or the sentence is not one line of text.
    pub fn to_refusal(&self, said: ObjectName) -> Result<Refusal, TypeProblem> {
        Ok(Refusal::new(
            ReasonCode::parse(&self.code)?,
            said_object(said, &self.text)?,
        ))
    }

    /// The old reason of a [`Refusal`]: the sentence is read in `around` (the old type holds ONE sentence, in the reader's language).
    #[must_use]
    pub fn from_refusal(refusal: &Refusal, around: &Surroundings) -> Self {
        Self::new(refusal.code().as_str(), refusal.said(around))
    }

    /// The sentence the reader sees. A reason without a sentence is shown by its code: a reason never vanishes into an empty line.
    /// This fallback (empty text, then the code) is the OLD behaviour, kept for the callers of the deprecated type; the standard's
    /// `Refusal::said` has its own rule and does not copy it. It goes away with this type at the next breaking release.
    pub fn said(&self) -> &str {
        if self.text.is_empty() {
            &self.code
        } else {
            &self.text
        }
    }
}

/// A question the program asks before it does something (an agent holds the card: move it anyway?).
#[deprecated(
    since = "0.10.0",
    note = "use fs_kernel_decision::ask (the `confirm` need with a text object); convert with Answer::to_request_answer"
)]
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// The question.
    pub text: String,
}

impl Question {
    /// A question.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

/// What the program says to a request of a component.
#[deprecated(
    since = "0.10.0",
    note = "use fs_kernel_decision::RequestAnswer; convert with Answer::to_request_answer / Answer::from_request_answer"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Done; the next read shows it.
    Accepted,
    /// Not done; the thing goes back and the reason is said.
    Refused(Reason),
    /// Ask first; on yes the same request comes again with `confirmed` set.
    Ask(Question),
}

impl Answer {
    /// This answer as the standard's [`RequestAnswer`]; the sentence of a refusal or a question becomes the text object `said`.
    ///
    /// # Errors
    /// The code of a refusal is not a dotted lower-case word, or a sentence is not one line of text.
    pub fn to_request_answer(&self, said: ObjectName) -> Result<RequestAnswer, TypeProblem> {
        Ok(match self {
            Self::Accepted => Ruling::Yes(Accepted::new()),
            Self::Refused(reason) => Ruling::No(reason.to_refusal(said)?),
            Self::Ask(question) => ask(Some(said_object(said, &question.text)?)),
        })
    }

    /// The old answer of a [`RequestAnswer`], sentences read in `around`. `None` where the old type has no word: the answer
    /// "nobody owns the target" is a refusal with the code [`NO_SAY`]; any other not-yet (not a question to confirm) has no old form.
    #[must_use]
    pub fn from_request_answer(answer: &RequestAnswer, around: &Surroundings) -> Option<Self> {
        match answer {
            Ruling::Yes(_) => Some(Self::Accepted),
            Ruling::No(refusal) => Some(Self::Refused(Reason::from_refusal(refusal, around))),
            Ruling::Nothing => Some(Self::Refused(Reason::new(NO_SAY.as_str(), ""))),
            Ruling::NotYet(pending) => confirm_need(pending).map(|need| {
                let text = need.said().and_then(|said| said.show(around).into_value());
                Self::Ask(Question::new(
                    text.map(BasicValue::canonical).unwrap_or_default(),
                ))
            }),
        }
    }
}

/// The `confirm` need of a pending answer, if it has one.
fn confirm_need(pending: &Pending) -> Option<&Needed> {
    pending
        .wake()
        .1
        .iter()
        .find(|need| need.key() == Some(&CONFIRM))
}
