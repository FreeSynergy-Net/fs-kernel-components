//! Tests: a row carries the kind the object host resolved for its record, and none when the source did not say it.

use fs_components_form::form_read::FormRow;
use fs_kernel_types::contract_name::{CheckedName, KindName};

#[test]
fn a_row_has_no_kind_until_the_host_gives_one() {
    assert_eq!(FormRow::of("a", &[("label", "A")]).kind, None);
    let map = [("label".to_owned(), vec!["name".to_owned()])];
    assert_eq!(
        FormRow::from_values("a", Vec::new(), &map, [("name", "A")]).kind,
        None
    );
}

#[test]
fn of_kind_sets_exactly_the_kind_given() {
    let kind = KindName::parse("Task").expect("a kind name");
    let row = FormRow::of("a", &[("label", "A")]).of_kind(kind.clone());
    assert_eq!(row.kind, Some(kind));
}
