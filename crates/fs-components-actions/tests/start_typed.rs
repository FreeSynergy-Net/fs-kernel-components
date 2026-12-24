//! The start carries typed arguments and the outcome the kernel's answers: what these types can promise by themselves (the gate, the
//! digest and the vault are other crates' rows).

use fs_components_actions::{Outcome, Start};
use fs_kernel_interfaces::decision::NeedKey;
use fs_kernel_interfaces::module::{
    Applied, ChangeKind, ChangeRef, Conflict, Origin, RecordId, Refusal, RevisionToken, Value,
};
use fs_kernel_interfaces::object::OffersScope;
use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
use fs_kernel_types::{ObjectId, SecretId, Utc};

fn scope() -> OffersScope {
    OffersScope::of_record(
        KindName::parse("workflow").expect("kind"),
        RecordId::parse("r1").expect("record"),
    )
}

fn start() -> Start {
    Start::new(
        WorkflowName::parse("object.update.direct").expect("workflow"),
        scope(),
        CommandWord::parse("update").expect("word"),
    )
}

fn change(revision: &str) -> ChangeRef {
    ChangeRef::new(
        "a1",
        "r1",
        revision,
        "1",
        Origin::new("p", "", "", ""),
        ChangeKind::Update,
        Utc::from_millis(0),
    )
}

#[test]
fn a_start_with_typed_arguments_keeps_every_field() {
    let secret = SecretId::new(ObjectId([7; 16]));
    let token = RevisionToken::from_wire_text("3").expect("token");
    let built = start()
        .with_value(Value::new("title", "Plan"))
        .with_secret("password", secret)
        .with_expected_revision(token.clone());
    assert_eq!(built.workflow().as_str(), "object.update.direct");
    assert_eq!(built.on(), &scope());
    assert_eq!(built.command().as_str(), "update");
    assert_eq!(built.values(), [Value::new("title", "Plan")]);
    assert_eq!(built.secrets(), [("password".to_owned(), secret)]);
    assert_eq!(built.expected_revision(), Some(&token));
    assert_eq!(start().expected_revision(), None);
}

#[test]
fn done_carries_the_made_id_and_the_new_revision_only() {
    let mut applied = Applied::default();
    applied.record = "r9".to_owned();
    applied.change = Some(change("4"));
    let outcome = Outcome::done(applied);
    assert_eq!(outcome.made_record(), RecordId::parse("r9").as_ref());
    assert_eq!(
        outcome.new_revision(),
        RevisionToken::from_wire_text("4").as_ref()
    );
    assert!(
        matches!(&outcome, Outcome::Done { made, .. } if made.record().is_some() && made.revision().is_some())
    );
    assert_eq!(Outcome::done(Applied::default()).made_record(), None);
    assert_eq!(outcome.current_revision(), None);
}

#[test]
fn a_refusal_carries_the_typed_code_and_a_conflict_names_the_current_revision() {
    let forbidden = Outcome::refused(Refusal::forbidden("not-yours"));
    assert!(matches!(&forbidden, Outcome::Refused { code, .. } if code.detail() == "not-yours"));
    assert_eq!(forbidden.current_revision(), None);
    let clash = Outcome::refused(Refusal::conflict(
        "stale",
        Conflict::new(change("5"), vec![]),
    ));
    assert!(matches!(&clash, Outcome::Refused { code, .. } if code.clash().is_some()));
    assert_eq!(clash.current_revision(), Some("5"));
    // A conflict the gate filled without the clash (a reader who may not see the record) shows no revision.
    let hidden = Outcome::refused(Refusal::from_wire("conflict", 409, "stale", None));
    assert_eq!(hidden.current_revision(), None);
}

#[test]
fn waiting_names_its_need_key() {
    let waiting = Outcome::waiting(NeedKey::fixed("person.answer"));
    assert!(
        matches!(&waiting, Outcome::Waiting { need, .. } if need == &NeedKey::fixed("person.answer"))
    );
}

#[test]
fn the_types_are_non_exhaustive_and_have_no_default() {
    let source = include_str!("../src/starter.rs");
    assert_eq!(
        source.matches("#[non_exhaustive]").count(),
        6,
        "Start, Outcome, its three variants and Made"
    );
    assert!(
        source
            .lines()
            .filter(|line| line.starts_with("#[derive"))
            .all(|line| !line.contains("Default") && !line.contains("Clone")),
        "no Default and no Clone on Start or Outcome"
    );
}
