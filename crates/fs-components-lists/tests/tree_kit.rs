//! The kit rows of the tree (H-2 W6): everything of the list holds for the kind (capabilities incl. `links` on both mount paths,
//! renew, states), the declared `has` equals the handle, the channel `parent` is read as edges, a parent expands and collapses and
//! the closed parents survive a switch of the component.
//!
//! Pattern: Object Mother (see `common`).

mod common;

use fs_components_core::flat::Widget;
use fs_components_form::capability::{Capabilities, Done, Edge, LinkKind, Listing, Told};
use fs_components_form::component::{check_capabilities, check_renew, check_states, check_switch};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::load_state::Load;
use fs_components_form::state::StateName;
use fs_components_lists::list::List;
use fs_components_lists::tree::kind::{MountedTree, Tree, TreeComponent, TreeModel};
use fs_kernel_types::contract_name::CheckedName;

use common::*;

fn tree() -> TreeComponent {
    TreeComponent::of(&block_named("tree")).expect("the entry")
}

fn child() -> LinkKind {
    LinkKind::parse("child").expect("a word")
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: key(from),
        to: key(to),
        kind: child(),
    }
}

/// a, a/b, a/b/c and d: edges a -> b, b -> c.
fn tree_model(words: &[&str]) -> TreeModel {
    let edges = [("a", "b"), ("b", "c")]
        .iter()
        .filter(|(f, t)| words.contains(f) && words.contains(t))
        .map(|(f, t)| edge(f, t))
        .collect();
    TreeModel::new(model(words), edges)
}

fn mounted(words: &[&str]) -> Box<dyn MountedTree<TreeModel>> {
    tree().mount_tree(tree_model(words), ctx())
}

fn the_three(handle: &dyn MountedTree<TreeModel>) -> Capabilities<'_> {
    Capabilities::NONE
        .with_shows_many(handle)
        .with_pages(handle)
        .with_links(handle)
}

fn names(caps: &Capabilities<'_>) -> Vec<String> {
    caps.names().iter().map(|n| n.as_str().to_owned()).collect()
}

#[test]
fn the_block_tree_extends_the_list_adds_links_and_declares_what_the_handle_reports() {
    let declared: Vec<String> = tree()
        .declares()
        .iter()
        .map(|k| k.as_str().to_owned())
        .collect();
    assert_eq!(declared, ["shows-many", "links", "pages"]);
    assert_eq!(names(&mounted(&["a"]).capabilities()), declared);
}

#[test]
fn k_tree_1_every_mount_path_reports_shows_many_pages_and_links() {
    let by_tree = mounted(&["a", "b", "c"]);
    let by_list = tree().mount_list(tree_model(&["a", "b", "c"]), ctx());
    let by_model = tree().mount_model(tree_model(&["a", "b", "c"]), ctx());
    assert_eq!(check_capabilities(&*by_tree, &the_three(&*by_tree)), []);
    assert_eq!(
        names(&by_tree.capabilities()),
        names(&by_list.capabilities())
    );
    assert_eq!(
        names(&by_tree.capabilities()),
        names(&by_model.capabilities())
    );
}

#[test]
fn k_tree_2_renew_keeps_current_and_selection_replaces_the_edges_and_the_states_hold() {
    let handle = mounted(&["a", "b", "c"]);
    let keys = |words: &[&str]| Listing::new(words.iter().map(|w| key(w)).collect());
    assert_eq!(
        check_renew(&*handle, &keys(&["a", "b", "c"]), &keys(&["b", "c", "d"])),
        []
    );
    let words = "default hover focus cursor pressed selected current checked expanded collapsed disabled unsupported \
                 busy invalid required readonly open editing locked hidden invisible withheld";
    let listed: Vec<StateName> = words
        .split_whitespace()
        .map(|w| StateName::parse(w).expect("word"))
        .collect();
    assert_eq!(check_states(&*handle, &listed), []);
    // the model told again replaces the edges of the handle
    let _ = handle.refresh_model(tree_model(&["a", "b"]));
    assert_eq!(handle.edges().all(), [edge("a", "b")]);
}

#[test]
fn the_channel_parent_is_read_as_edges_and_an_unknown_parent_is_a_root() {
    let form = FormInput {
        form: "tree@1.0.0".to_owned(),
        rows: vec![
            FormRow::of("a", &[("label", "A"), ("parent", "")]),
            FormRow::of("b", &[("label", "B"), ("parent", "a")]),
            FormRow::of("c", &[("label", "C"), ("parent", "b")]),
            FormRow::of("d", &[("label", "D"), ("parent", "gone")]),
        ],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    };
    let model = TreeModel::of(&form, &ctx().draw).expect("the form reads");
    assert_eq!(model.edges(), [edge("a", "b"), edge("b", "c")]);
    let handle = tree().mount_tree(model, ctx());
    assert_eq!(handle.edges().of(&key("b")).len(), 2);
}

#[test]
fn a_parent_expands_and_collapses_and_hides_the_rows_below_at_any_depth() {
    let handle = mounted(&["a", "b", "c", "d"]);
    assert!(handle.shows(&key("c")));
    assert_eq!(handle.collapse(&key("a")), Told::Yes(Done::Changed));
    assert_eq!(handle.collapse(&key("a")), Told::Yes(Done::Unchanged));
    assert!(handle.shows(&key("a")), "the parent itself stays");
    assert!(!handle.shows(&key("b")));
    assert!(!handle.shows(&key("c")), "also the grandchild");
    assert!(handle.shows(&key("d")), "a root beside it is not hidden");
    assert_eq!(handle.expand(&key("a")), Told::Yes(Done::Changed));
    assert!(handle.shows(&key("c")));
}

#[test]
fn k_tree_3_a_switch_carries_selection_and_the_closed_parents() {
    let first = mounted(&["a", "b", "c"]);
    let _ = first.select(&key("b"));
    let _ = first.collapse(&key("b"));
    let other = tree().mount_list(tree_model(&["a", "b", "c"]), ctx());
    let back = mounted(&["a", "b", "c"]);
    assert_eq!(check_switch(&*first, &*other, &*back), []);
    assert!(back.collapsed().is_closed(&key("b")));
    assert!(!back.shows(&key("c")));
    assert_eq!(back.many().selected().0, [key("b")]);
}

#[test]
fn the_parked_state_is_typed_and_a_view_without_closed_parents_leaves_them_alone() {
    let handle = mounted(&["a", "b"]);
    let _ = handle.collapse(&key("a"));
    let parked = handle.parked();
    assert!(
        parked
            .0
            .iter()
            .any(|(k, v)| k.as_str() == "collapsed-choice" && v.as_str() == "a")
    );
    let empty = fs_components_form::component::ViewState::EMPTY;
    assert_eq!(handle.unpark(&empty), Told::Yes(Done::Unchanged));
    assert!(handle.collapsed().is_closed(&key("a")));
}
