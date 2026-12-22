//! The person picker's handle: names looked up at each draw, keys and clicks in process.
//!
//! Tests: Model tests over a counting source; an in-process mouse and keyboard.

mod common;

use std::sync::{Arc, Mutex};

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};

use common::{Input, layout, serial, size_of};
use fs_components_widgets::person_picker::{
    Bindings, CandidateSource, FakeSource, Labels, Outcome, PersonOffer, PersonOfferPage,
    PersonPicker, PickerError,
};

fn r(id: &str) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!("urn:p:{id}")).unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// The part of the id after the test scheme.
fn tail(person: &PersonRef) -> String {
    person
        .id
        .canonical()
        .trim_start_matches("urn:p:")
        .to_owned()
}

fn people() -> Vec<PersonOffer> {
    vec![
        PersonOffer::new(r("p-ada")).named("Ada Lovelace"),
        PersonOffer::new(r("p-bob")).named("Bob Marley"),
        PersonOffer::new(r("p-eve")).named("Eve"),
    ]
}

/// A source that counts how often a name is asked for: the picker looks names up at each draw and stores none.
struct Counting {
    asked: Mutex<u32>,
}

impl CandidateSource for Counting {
    fn offers(&self, _q: &str, _l: usize) -> Result<Option<PersonOfferPage>, PickerError> {
        Ok(Some(PersonOfferPage::default()))
    }
    fn own_person(&self) -> Result<Option<PersonRef>, PickerError> {
        Ok(None)
    }
    fn name_of_person(&self, person: &PersonRef) -> Option<String> {
        *self.asked.lock().unwrap() += 1;
        Some(format!("Name of {}", tail(person)))
    }
}

#[test]
fn a_chosen_name_is_looked_up_at_each_draw_and_never_copied() {
    let _g = serial();
    let src = Arc::new(Counting {
        asked: Mutex::new(0),
    });
    let picker = PersonPicker::new(Arc::clone(&src) as Arc<dyn CandidateSource>)
        .id("cp")
        .choose_people(vec![r("p-far")]);
    assert_eq!(*src.asked.lock().unwrap(), 0, "choosing asks for no name");
    let _tree = layout(picker.build(), 520.0, 400.0);
    let first = *src.asked.lock().unwrap();
    assert!(
        first >= 1,
        "the draw asks the source for the chosen person's name"
    );
    let _tree = layout(picker.build(), 520.0, 400.0);
    assert!(
        *src.asked.lock().unwrap() > first,
        "and asks again at the next draw"
    );
    assert_eq!(
        picker.chosen_people(),
        [r("p-far")],
        "what is held is the reference alone"
    );
}

#[test]
fn keys_step_the_picker_and_the_search_field_keeps_its_own_keys() {
    let _g = serial();
    let got: Arc<Mutex<Vec<Outcome>>> = Arc::default();
    let sink = Arc::clone(&got);
    let fake = FakeSource::offering(people());
    let picker = PersonPicker::new(Arc::new(fake))
        .id("kp")
        .keys(Bindings::default())
        .on_outcome(Arc::new(move |o| sink.lock().unwrap().push(o.clone())));
    let mut tree = layout(picker.build(), 520.0, 500.0);
    let mut input = Input::new();
    input.focus(&tree, "kp");
    input.key_broadcast(&mut tree, 40); // Down
    input.key_broadcast(&mut tree, 32); // Space
    assert_eq!(picker.chosen_people(), [r("p-bob")]);
    input.key_broadcast(&mut tree, 27); // Escape
    assert_eq!(got.lock().unwrap().last(), Some(&Outcome::Cancelled));
    // typing into the search field must not choose rows
    let before = picker.chosen_people();
    input.click_at(&mut tree, 260.0, 80.0);
    input.key_broadcast(&mut tree, 32);
    assert_eq!(picker.chosen_people(), before);
}

#[test]
fn clicks_choose_assign_to_me_and_confirm() {
    let _g = serial();
    let got: Arc<Mutex<Vec<Outcome>>> = Arc::default();
    let sink = Arc::clone(&got);
    let fake = FakeSource::offering(people()).with_own_person(r("p-me"));
    let picker = PersonPicker::new(Arc::new(fake))
        .id("cl")
        .on_outcome(Arc::new(move |o| sink.lock().unwrap().push(o.clone())));
    let mut tree = layout(picker.build(), 520.0, 500.0);
    let mut input = Input::new();
    input.click(&mut tree, "cl-pick-urn:p:p-eve");
    let mut tree = layout(picker.build(), 520.0, 500.0);
    input.click(&mut tree, "cl-me");
    assert_eq!(picker.chosen_people(), [r("p-eve"), r("p-me")]);
    let mut tree = layout(picker.build(), 520.0, 500.0);
    input.click(&mut tree, "cl-confirm");
    assert_eq!(
        got.lock().unwrap().last(),
        Some(&Outcome::ConfirmedPeople(vec![r("p-eve"), r("p-me")]))
    );
}

/// A person the source gives no name for is drawn with the word "name not shared", never with the reference as a name.
#[test]
fn a_row_without_a_released_name_shows_the_word_not_the_reference() {
    let _g = serial();
    let mut labels = Labels::default();
    labels.unnamed = "Person whose name is not shared with this window".into();
    let fake = FakeSource::offering(vec![
        PersonOffer::new(r("p-x")),
        PersonOffer::new(r("p-y")).named("Y"),
    ]);
    let picker = PersonPicker::new(Arc::new(fake)).id("un").labels(labels);
    // narrow, so that the long word wraps and the short one stays on one line
    let tree = layout(picker.build(), 240.0, 400.0);
    let (_, unnamed) = size_of(&tree, "un-name-urn:p:p-x");
    let (_, named) = size_of(&tree, "un-name-urn:p:p-y");
    assert!(
        unnamed > named + 5.0,
        "the row holds the long word, not the short reference (height {unnamed} against {named})"
    );
}

/// A chosen person whose name only could not be loaded (the answer failed) is "name could not be loaded", not "name not
/// shared": the two are different facts for the reader. Mutant: the failed phase uses the "not shared" word -> the failed row
/// is as tall as the long word and the first assertion goes red.
#[test]
fn a_chosen_person_after_a_failed_answer_is_unloadable_not_unshared() {
    let _g = serial();
    let mut labels = Labels::default();
    labels.unnamed = "Person whose name is not shared with this window at all".into();
    labels.unloadable = "Gone".into();
    // failed: the directory is missing, so the name could not be loaded
    let failed = PersonPicker::new(Arc::new(FakeSource::missing("directory")))
        .id("fl")
        .labels(labels.clone())
        .choose_people(vec![r("p-x")]);
    let tree = layout(failed.build(), 240.0, 600.0);
    let (_, short) = size_of(&tree, "fl-name-urn:p:p-x");
    // ready: the source answers, the chosen person is not in the answer and has no released name
    let ready = PersonPicker::new(Arc::new(FakeSource::offering(people())))
        .id("rd")
        .labels(labels)
        .choose_people(vec![r("p-x")]);
    let tree = layout(ready.build(), 240.0, 600.0);
    let (_, long) = size_of(&tree, "rd-name-urn:p:p-x");
    assert!(
        long > short + 5.0,
        "failed -> short word (height {short}), not shared -> long word (height {long})"
    );
}
