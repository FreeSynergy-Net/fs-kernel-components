//! The base of the list kinds (H-1, W1): the model keeps the known keys in order and tells them as a `Listing`; the component
//! entry reads its name and command slots from the real block `list`.

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_commands::TextKey;
use fs_components_form::capability::Listed;
use fs_components_form::component::{Component, Content, Family, ItemKey, ShownValue};
use fs_components_lists::list::{ListComponent, ListItem, ListModel, ListShaped, PartSpec};
use fs_types::Choice;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{PartName, ValueKindName};

fn key(word: &str) -> ItemKey {
    ItemKey::Choice(Choice::pick(word, &[word.to_owned()]).expect("a word"))
}

fn item(word: &str) -> ListItem {
    let kind = ValueKindName::parse("text").expect("a kind name");
    ListItem::new(
        key(word),
        ShownValue {
            kind,
            content: Content::Missing,
        },
    )
}

fn model() -> ListModel {
    let part = PartSpec::new(
        PartName::parse("title").expect("a part"),
        ValueKindName::parse("text").expect("a kind name"),
        TextKey::new("list.title"),
    );
    ListModel::new(vec![part], vec![item("b"), item("a"), item("c")])
}

#[test]
fn the_model_knows_the_keys_in_order_and_tells_them_as_a_listing() {
    let model = model();
    assert_eq!(model.keys(), [key("b"), key("a"), key("c")]);
    assert_eq!(model.listing().items(), model.keys().as_slice());
    assert_eq!(model.list().items().len(), 3);
    assert!(model.item(&key("a")).is_some());
    assert!(
        model.item(&key("z")).is_none(),
        "an unknown key is nothing, never a jump"
    );
}

#[test]
fn the_parts_are_names_and_a_text_key_never_words() {
    let model = model();
    let part = &model.parts()[0];
    assert_eq!(part.part().as_str(), "title");
    assert_eq!(part.kind().as_str(), "text");
    assert_eq!(part.label().as_str(), "list.title");
}

#[test]
fn the_component_is_made_from_the_block_of_the_contract() {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    let block = catalog.block("list").expect("the block list");
    let component = ListComponent::of(block).expect("the entry");
    assert_eq!(component.name().as_str(), "list");
    assert_eq!(component.families(), [Family::Flat]);
    assert!(
        component.serves().is_empty(),
        "a set serves no single value"
    );
    let commands: Vec<&str> = component
        .commands()
        .iter()
        .map(CheckedName::as_str)
        .collect();
    assert_eq!(commands, ["activate", "menu"]);
    let roles: Vec<&str> = component
        .part_roles()
        .iter()
        .map(CheckedName::as_str)
        .collect();
    assert_eq!(roles, ["cell"]);
}
