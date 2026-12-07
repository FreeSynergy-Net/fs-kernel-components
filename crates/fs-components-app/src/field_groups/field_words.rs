//! The dialog's own sentences for the keys of the field components, so a person never reads a key like `problem.incomplete`.
//!
//! Pattern: Chain of Responsibility (two links) - the host's `Say` is asked first; what it says back as the key is answered from the
//! dialog's language files; a key nobody knows stays the key.

use std::collections::BTreeMap;

use fs_components_fields::Say;
use fs_components_mf2::Mf2Texts;

use super::words::Words;

/// Every key the language files of the dialog answer for the field components (the two parts of a date-time are `Words::date_hint`
/// and `Words::time_hint`).
const KEYS: &[&str] = &[
    "problem.email.missing-at",
    "problem.email.many-at",
    "problem.email.empty-local",
    "problem.email.empty-domain",
    "problem.email.local-character",
    "problem.email.local-too-long",
    "problem.email.bad-domain",
    "problem.email.domain-without-dot",
    "problem.email.too-long",
    "problem.phone.no-country-code",
    "problem.phone.character",
    "problem.phone.length",
    "problem.empty",
    "problem.value.unknown",
    "problem.name.none",
    "problem.incomplete",
    "problem.not-a-number",
    "problem.date.no-such-date",
    "problem.choice.not-in-list",
    "problem.keywords.bad-word",
    "problem.keywords.too-many",
    "problem.reference.not-absolute",
    "problem.reference.bad",
    "problem.link.character",
    "problem.link.no-scheme",
    "problem.link.scheme",
    "problem.link.no-host",
    "problem.number.out-of-range",
    "problem.flag.bad",
    "problem.multiline.control-character",
    "problem.date-time.bad-time",
    "problem.date-time.bad-offset",
    "problem.duration.weeks-alone",
    "problem.duration.bad",
    "problem.zone.unknown",
    "hint.address.street",
    "hint.address.postcode",
    "hint.address.locality",
    "hint.address.region",
    "hint.address.country",
    "hint.date.year",
    "hint.date.month",
    "hint.date.day",
    "hint.duration.weeks",
    "hint.duration.days",
    "hint.duration.hours",
    "hint.duration.minutes",
    "hint.duration.seconds",
    "hint.email.local",
    "hint.email.domain",
    "hint.keywords.words",
    "hint.link.url",
    "hint.multiline.text",
    "hint.name.title",
    "hint.name.given",
    "hint.name.given2",
    "hint.name.surname",
    "hint.name.generation",
    "hint.integer.number",
    "hint.whole.number",
    "hint.phone.country",
    "hint.phone.number",
    "hint.reference.iri",
    "hint.choice.key",
    "notice.choice.empty",
    "notice.reference.no-source",
    "value.flag.true",
    "value.flag.false",
];

/// The sentences of `KEYS` in the language of `texts`.
pub(super) fn read(texts: &Mf2Texts) -> BTreeMap<&'static str, String> {
    KEYS.iter().map(|k| (*k, texts.plain(k))).collect()
}

/// What `key` says: the host's sentence, else the dialog's own.
pub(super) fn said(host: &dyn Say, words: &Words, key: &str) -> String {
    let answer = host.say(key);
    if answer != key {
        return answer;
    }
    match key {
        "hint.dateTime.date" => words.date_hint.clone(),
        "hint.dateTime.time" => words.time_hint.clone(),
        _ => words.fields.get(key).cloned().unwrap_or(answer),
    }
}

#[cfg(test)]
mod tests {
    use fs_components_fields::{Entry, KeysAsText, Kind};
    use fs_components_words::{Locale, Localized};

    use super::*;

    #[test]
    fn every_hint_of_every_field_kind_is_a_sentence_in_both_languages() {
        for locale in ["en", "de"] {
            let words = Words::for_locale(&Locale::from_posix(locale).expect("a locale"));
            for kind in Kind::ALL {
                let field = kind.field();
                if field.entry() == Entry::Switch {
                    continue;
                }
                for segment in field.segments() {
                    let key = format!("hint.{}.{}", field.key(), segment.key);
                    assert_ne!(said(&KeysAsText, &words, &key), key, "{locale} {key}");
                }
            }
            for key in KEYS {
                assert_ne!(said(&KeysAsText, &words, key), *key, "{locale} {key}");
            }
        }
    }

    #[test]
    fn the_hosts_sentence_wins() {
        let host = |_: &str| "from the host".to_owned();
        assert_eq!(
            said(&host, &Words::default(), "problem.incomplete"),
            "from the host"
        );
    }
}
