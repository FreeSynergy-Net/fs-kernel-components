//! The secret field of the command dialog: masked, typed text goes ONLY to the vault's port, everything else sees an id or a marker.
//!
//! Tests: the CANARY test of the secret field (like the vault's canary: a planted value that must be found where it is, and nowhere
//! else). The typing is the keyboard events of the window (the same path a played input takes); a fake `SecretSink` plays the vault.
//!
//! Mutants (each was made by hand and turned a test red; the report says so):
//! - the entry is not masked (`masked(false)`)                          -> "the canary is drawn"
//! - the field gives out the typed text as its value (a `peek` of the entry as `WriteValue::Text`) -> "the canary is in the form state"
//! - `take` copies instead of moving and wiping                         -> "the entry is wiped"
//! - the guard that drops the selection is left out                      -> "a cut found nothing selected"

#[path = "secret_common/mod.rs"]
mod secret_common;

use std::sync::atomic::Ordering;

use fs_components_form::form_write::WriteValue;
use fs_kernel_types::{ObjectId, SecretId};
use secret_common::{CANARY, PLANT, bullets, rig, rig_with};

#[test]
fn the_canary_is_nowhere_but_at_the_vault() {
    let mut r = rig();
    r.type_into("ask-f-name-0", "x");
    r.type_into("ask-f-token-0", CANARY);
    let tree = r.tree_dump();
    assert!(!tree.contains(CANARY), "the canary is drawn: {tree}");
    assert!(
        tree.contains(&bullets(CANARY.chars().count())),
        "bullets are drawn instead"
    );
    assert!(
        !tree.contains("DECLARED"),
        "a declared value of a secret is shown"
    );
    let state = r.state_dump();
    assert!(
        !state.contains(CANARY),
        "the canary is in the form state: {state}"
    );
    assert!(
        r.vault.got.lock().unwrap().is_empty(),
        "nothing reaches the vault before the submit"
    );

    // submit
    r.h.click("ask-ok");
    r.h.settle();
    let sent = r.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "the dialog sent its arguments");
    let args = format!("{sent:?}");
    assert!(
        !args.contains(CANARY) && !args.contains("DECLARED"),
        "the arguments carry the id: {args}"
    );
    let token = sent[0]
        .iter()
        .find(|a| a.name == "token")
        .expect("the token argument");
    assert_eq!(
        token.value,
        WriteValue::Secret(SecretId::new(ObjectId([1; 16])))
    );
    assert_eq!(
        *r.vault.got.lock().unwrap(),
        vec![CANARY.to_owned()],
        "exactly once at the vault"
    );

    assert!(
        !r.tree_dump().contains(CANARY),
        "the canary is drawn after the submit"
    );
    assert!(
        !r.state_dump().contains(CANARY),
        "the canary is in the form state after the submit"
    );
    let logs = r.logs.up_to(tracing::Level::INFO);
    assert!(!logs.contains(CANARY), "the canary is in a log: {logs}");
}

/// The scans can see: a planted canary in a plain text field and in an event is found (a scan that is blind proves nothing).
#[test]
fn the_scans_are_not_blind() {
    let mut r = rig();
    r.type_into("ask-f-name-0", PLANT);
    assert!(
        r.tree_dump().contains(PLANT),
        "the tree scan must see a plain field"
    );
    assert!(
        r.state_dump().contains(PLANT),
        "the state scan must see a plain value"
    );
    tracing::info!("planted {PLANT}");
    assert!(
        r.logs.up_to(tracing::Level::INFO).contains(PLANT),
        "the log scan must see an event"
    );
}

#[test]
fn the_entry_is_wiped_when_the_text_is_handed_over() {
    let mut r = rig();
    r.type_into("ask-f-token-0", "abc");
    assert!(r.dialog.groups().deposit_secrets().is_ok());
    r.h.settle();
    assert_eq!(*r.vault.got.lock().unwrap(), vec!["abc".to_owned()]);
    let tree = r.tree_dump();
    assert!(!tree.contains(&bullets(3)), "the entry is wiped");
    // another handing over has nothing to give: the first id stays, the vault is not asked again
    assert!(r.dialog.groups().deposit_secrets().is_ok());
    assert_eq!(r.vault.got.lock().unwrap().len(), 1);
    assert_eq!(r.dialog.groups().values().len(), 1);
}

#[test]
fn a_refusal_of_the_vault_stays_at_the_field_and_the_text_is_gone() {
    let mut r = rig();
    *r.vault.refuse.lock().unwrap() = true;
    r.type_into("ask-f-token-0", CANARY);
    r.h.click("ask-ok");
    r.h.settle();
    assert!(r.sent.lock().unwrap().is_empty(), "nothing is sent");
    assert_eq!(
        r.dialog.groups().said_at("token").as_deref(),
        Some("vault-closed")
    );
    assert!(!r.tree_dump().contains(CANARY));
    assert!(!r.state_dump().contains(CANARY));
}

#[test]
fn leaving_the_dialog_lets_the_vault_drop_what_it_took() {
    let mut r = rig();
    r.type_into("ask-f-token-0", "abc");
    assert!(r.dialog.groups().deposit_secrets().is_ok());
    r.dialog.cancel();
    assert_eq!(r.vault.discarded.load(Ordering::SeqCst), 1);
}

/// Cancel, host refusal and success, one test each (one window per test); the drop is the guard `Held` (unit tests in
/// `field_groups/secret.rs`: the toolkit keeps the built tree alive past the test, so a drop of the whole dialog cannot be watched).
#[test]
fn a_host_refusal_removes_the_deposited_secret_at_once() {
    let mut r = rig_with(false);
    r.type_into("ask-f-name-0", "x");
    r.type_into("ask-f-token-0", "abc");
    r.h.click("ask-ok");
    r.h.settle();
    assert_eq!(r.sent.lock().unwrap().len(), 1, "the host was asked");
    assert_eq!(r.vault.discarded.load(Ordering::SeqCst), 1, "host refusal");
    assert!(
        r.dialog.groups().values().iter().all(|a| a.name != "token"),
        "no stale id is sent on the next submit"
    );
    r.dialog.cancel();
    assert_eq!(
        r.vault.discarded.load(Ordering::SeqCst),
        1,
        "no double discard"
    );
}

#[test]
fn a_hand_over_to_the_host_is_not_discarded_by_a_later_close() {
    let mut r = rig();
    r.type_into("ask-f-name-0", "x");
    r.type_into("ask-f-token-0", "abc");
    r.h.click("ask-ok");
    r.h.settle();
    assert_eq!(r.sent.lock().unwrap().len(), 1);
    assert_eq!(r.vault.discarded.load(Ordering::SeqCst), 0, "success");
    r.dialog.cancel();
    assert_eq!(r.vault.discarded.load(Ordering::SeqCst), 0, "later close");
}

#[test]
fn a_refusal_after_a_part_was_deposited_discards_the_part() {
    // a replaced id is discarded, and a later refusal of the vault discards the one deposited before
    let mut r = rig();
    r.type_into("ask-f-token-0", "abc");
    assert!(r.dialog.groups().deposit_secrets().is_ok());
    *r.vault.refuse.lock().unwrap() = true;
    r.type_into("ask-f-token-0", "def");
    r.type_into("ask-f-name-0", "x");
    assert!(!r.dialog.submit());
    assert_eq!(r.vault.discarded.load(Ordering::SeqCst), 1);
}

#[test]
fn a_cut_or_copy_finds_nothing_selected() {
    let mut r = rig();
    r.type_into("ask-f-token-0", "keep-me");
    // select all (Primary+A), then cut (Primary+X): the toolkit would put the text on the system clipboard and delete it
    r.key(65, true);
    r.key(88, true);
    assert!(
        r.tree_dump().contains(&bullets(7)),
        "a cut found nothing selected, the text stays"
    );
    assert!(
        r.tree_dump().contains("secret.no-copy"),
        "the reader is told"
    );
    // a double click selects a word with the pointer; the release drops it again
    r.h.click("ask-f-token-0");
    r.h.click("ask-f-token-0");
    r.key(88, true);
    assert!(
        r.tree_dump().contains(&bullets(7)),
        "a pointer selection is dropped too"
    );
    assert!(!r.state_dump().contains("keep-me"));
}

/// A selection made by a mouse drag that is still held: a copy or cut during the drag finds nothing.
#[test]
fn a_cut_during_a_held_mouse_drag_finds_nothing() {
    let mut r = rig();
    r.type_into("ask-f-token-0", "keep-me");
    let (left, top, width, height) = r.h.bounds("ask-f-token-0");
    let (mid, end) = (top + height / 2.0, left + width - 4.0);
    r.h.hold_at((left + 2.0, mid));
    r.h.drag_to((end, mid));
    r.key(88, true);
    assert!(
        r.tree_dump().contains(&bullets(7)),
        "a cut during the drag found something selected"
    );
    r.h.release_at((end, mid));
}

/// The toolkit's entry logs the whole text at DEBUG on every character (`blinc_layout` `text_input/handlers.rs`: "`TextInput` received
/// char ..., value: ..."). Foreign code: not changed here (CLAUDE.md section 10); the upstream report is the fix. Until then a host never
/// logs `blinc_layout` at DEBUG, and this test (every level) stays ignored: it is red today and must turn green when upstream fixes it.
#[test]
#[ignore = "upstream blinc_layout logs the typed value at DEBUG"]
fn the_canary_is_in_no_log_at_any_level() {
    let mut r = rig();
    r.type_into("ask-f-token-0", CANARY);
    let logs = r.logs.up_to(tracing::Level::TRACE);
    assert!(!logs.contains(CANARY), "the toolkit logs the typed secret");
}
