//! Tests: the single-line variant and the two-part variant of the e-mail and phone kinds accept and refuse exactly the same
//! inputs; the old primitive's cases are in the table. Pattern: none (tests; nearest: Test Fixture, table driven).

use fs_components_fields::{BasicField, KeyboardKind, Kind, Variant};

/// Every typed text: what the old `email_problem`/`phone_problem` accepted or refused, and the shapes a person pastes.
const EMAILS: &[&str] = &[
    "",
    "  ",
    "ada",
    "ada@",
    "@example.org",
    "ada@example",
    "ada@example.org",
    "ada@@example.org",
    "a@b@example.org",
    "ada@exam ple.org",
    "ada@example.org.",
    "Ada.Lovelace+tag@Example.ORG",
];
const PHONES: &[&str] = &[
    "",
    "  ",
    "030 123",
    "+49 30 1234567",
    "+49301234567",
    "+49 30 12",
    "+",
    "+49 30 12x4567",
    "49 30 1234567",
    "+999999999999999999",
];

fn both(kind: Kind) -> (&'static dyn BasicField, &'static dyn BasicField) {
    let parts = kind.field();
    (parts, parts.variant(Variant::Line).expect("a line variant"))
}

fn accepted(field: &dyn BasicField, parts: &[String]) -> bool {
    field.problem(parts).is_none()
}

fn same_rule(kind: Kind, cases: &[&str]) {
    let (parts, line) = both(kind);
    for text in cases {
        let in_parts = parts.split(text);
        let in_line = line.split(text);
        assert_eq!(
            accepted(parts, &in_parts),
            accepted(line, &in_line),
            "{kind:?}: {text:?}"
        );
        // what is accepted is stored the same way (an incomplete text is not stored, the two-part joiner may add a sign)
        if accepted(line, &in_line) {
            assert_eq!(
                parts.join(&in_parts),
                line.join(&in_line),
                "{kind:?} join {text:?}"
            );
        }
    }
}

#[test]
fn email_line_and_parts_accept_and_refuse_the_same() {
    same_rule(Kind::Email, EMAILS);
}

#[test]
fn phone_line_and_parts_accept_and_refuse_the_same() {
    same_rule(Kind::Phone, PHONES);
}

/// The cases of the old primitive (`contact_input`), with its answers.
#[test]
fn the_old_primitives_cases_have_the_same_answers() {
    use fs_kernel_types::values::ValueProblem as V;
    let line = |k: Kind, t: &str| {
        let f = k.field().variant(Variant::Line).unwrap();
        f.problem(&f.split(t))
    };
    let code = |p: Option<fs_components_fields::Problem>| match p {
        Some(fs_components_fields::Problem::Contact(c)) => Some(c),
        None => None,
        Some(other) => panic!("{other:?}"),
    };
    assert_eq!(code(line(Kind::Email, "")), None);
    assert_eq!(code(line(Kind::Email, "  ")), None);
    assert_eq!(code(line(Kind::Email, "ada")), Some(V::MissingAt));
    assert_eq!(code(line(Kind::Email, "ada@example.org")), None);
    assert_eq!(code(line(Kind::Phone, "030 123")), Some(V::NoCountryCode));
    assert_eq!(code(line(Kind::Phone, "+49 30 1234567")), None);
}

#[test]
fn the_kinds_say_keyboard_and_example_by_name() {
    for (kind, keyboard, example) in [
        (Kind::Email, KeyboardKind::Email, "hint.email.line"),
        (Kind::Phone, KeyboardKind::Tel, "hint.phone.line"),
    ] {
        let (parts, line) = both(kind);
        for f in [parts, line] {
            assert_eq!(f.keyboard(), keyboard);
            assert_eq!(f.example().unwrap().as_str(), example);
        }
        assert_eq!(line.segments().len(), 1);
        assert_eq!(
            parts.segments().len(),
            2,
            "the two-part variant stays the default"
        );
    }
    // a kind without the variant and without hints keeps the base defaults
    let name = Kind::Name.field();
    assert!(name.variant(Variant::Line).is_none());
    assert_eq!(name.keyboard(), KeyboardKind::Text);
    assert!(name.example().is_none());
}
