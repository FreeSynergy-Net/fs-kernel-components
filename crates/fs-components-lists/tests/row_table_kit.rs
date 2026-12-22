//! The kit rows of the row-table objects (CUT-table-kinds, part 1): the sort cycle, the layout, the stores and a handle (the fake).
//!
//! Pattern: Object Mother – the samples of `row_table::fake`.

use std::sync::Arc;

use fs_components_form::capability::Sorts;
use fs_components_form::sorting::Sorting;
use fs_components_form::view_choice::ViewName;
use fs_components_lists::row_table::fake::{FakeRowTable, key, sample_defaults, sample_view};
use fs_components_lists::row_table::kit::{
    check_layout, check_row_table, check_sort_cycle, check_sorting, check_store,
};
use fs_components_lists::row_table::{
    ColumnStore, LegacyColumnSource, MemoryStore, MigratingStore, NoStore, RowTableView,
    StoreProblem, WidthLimits,
};
use fs_components_lists::table::kind::ColumnWidth;
use fs_kernel_types::contract_name::CheckedName;

#[test]
fn the_sort_cycle_holds() {
    assert_eq!(check_sort_cycle(), []);
}

#[test]
fn a_sorting_state_holds() {
    assert_eq!(
        check_sorting(&Sorting::new(), &key("name"), &key("size")),
        []
    );
}

#[test]
fn the_layout_holds_over_the_sample_columns() {
    assert_eq!(
        check_layout(&sample_defaults(), &WidthLimits::standard()),
        []
    );
}

#[test]
fn the_data_limits_are_valid_and_a_bad_file_is_refused() {
    let limits = WidthLimits::standard();
    assert!(limits.least().pixels() > 0);
    assert!(WidthLimits::parse("[width]\nleast = 500\nmost = 40").is_err());
    assert!(WidthLimits::parse("nonsense").is_err());
}

#[test]
fn the_memory_store_holds_and_the_null_store_does_not_keep() {
    let (a, b) = (sample_view(), ViewName::parse("other").expect("a word"));
    assert_eq!(check_store(&MemoryStore::default(), &a, &b), []);
    // counter test: a store that keeps nothing fails the round trip row
    assert_eq!(
        check_store(&NoStore, &a, &b).len(),
        1,
        "only the round trip row fails"
    );
}

#[test]
fn a_fake_row_table_holds_and_its_choice_survives_a_reopen() {
    let store = Arc::new(MemoryStore::default());
    let handle = FakeRowTable::over(store.clone());
    assert_eq!(check_row_table(&handle, &*store), []);
    let again = FakeRowTable::over(store);
    let wide = again.columns().layout().width_of(&key("size"));
    assert_eq!(
        wide.map(ColumnWidth::pixels),
        Some(333),
        "kept by the store, read by the next handle"
    );
    assert!(
        again.sorted_by().is_none(),
        "the sort is not kept, only the columns"
    );
}

fn folder(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("fs-row-table-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_legacy_source_reads_what_the_old_view_kept_and_refuses_to_write() {
    let dir = folder("legacy");
    let old = fs_components_lists::list_view::FileStore::new(&dir);
    fs_components_lists::list_view::LayoutStore::save(
        &old,
        "files-list",
        "order=name,size;width.name=250",
    );
    let source = LegacyColumnSource::in_dir(&dir);
    let kept = source.load(&sample_view()).expect("read").expect("kept");
    assert_eq!(kept.as_text(), "order=name,size;width.name=250");
    assert_eq!(
        source.load(&ViewName::parse("none-kept").expect("word")),
        Ok(None)
    );
    assert_eq!(
        source.save(&sample_view(), &kept),
        Err(StoreProblem::ReadOnly),
        "a component kind never writes layout files"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_unreadable_old_file_is_reported_not_taken_for_nothing() {
    let dir = folder("unreadable");
    // a folder where the file should be: it exists and cannot be read
    std::fs::create_dir_all(dir.join("columns-files-list.txt")).expect("folder");
    let source = LegacyColumnSource::in_dir(&dir);
    assert!(matches!(
        source.load(&sample_view()),
        Err(StoreProblem::Unreadable(_))
    ));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_migrating_store_reads_the_old_layout_and_writes_only_to_the_new_store() {
    let dir = folder("migrate");
    let old = fs_components_lists::list_view::FileStore::new(&dir);
    fs_components_lists::list_view::LayoutStore::save(
        &old,
        "files-list",
        "order=name,modified,size;width.name=250",
    );
    let fresh = Arc::new(MemoryStore::default());
    let store: Arc<dyn ColumnStore> = Arc::new(MigratingStore::new(
        fresh.clone(),
        Arc::new(LegacyColumnSource::in_dir(&dir)),
    ));
    let handle = FakeRowTable::over(store.clone());
    // the old layout is in force
    assert_eq!(
        handle
            .columns()
            .layout()
            .order()
            .first()
            .map(ToString::to_string),
        Some("name".to_owned())
    );
    assert_eq!(
        handle
            .columns()
            .layout()
            .width_of(&key("name"))
            .map(ColumnWidth::pixels),
        Some(250)
    );
    // a change goes to the memory store, the old file is not touched, and the view remembers it within the session
    assert!(
        handle
            .columns()
            .resize(&key("size"), ColumnWidth::of(300).expect("w"))
            .is_ok()
    );
    assert!(fresh.load(&sample_view()).expect("read").is_some());
    let again = FakeRowTable::over(store);
    assert_eq!(
        again
            .columns()
            .layout()
            .width_of(&key("size"))
            .map(ColumnWidth::pixels),
        Some(300)
    );
    assert_eq!(
        fs_components_lists::list_view::LayoutStore::load(&old, "files-list").as_deref(),
        Some("order=name,modified,size;width.name=250")
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn every_text_of_the_row_table_has_both_languages_and_the_codes_have_texts() {
    use fs_components_form::sorting::ColumnKey;
    use fs_components_lists::row_table::LayoutProblem;
    use fs_components_mf2::{Mf2Texts, check_pairs};
    use fs_components_words::Locale;
    assert_eq!(
        check_pairs(fs_components_lists::row_table::words::TEXTS),
        Vec::<String>::new()
    );
    let k = ColumnKey::parse("a").expect("key");
    let codes = [
        LayoutProblem::NoColumns.code(),
        LayoutProblem::DuplicateKey(k.clone()).code(),
        LayoutProblem::NothingShown.code(),
        LayoutProblem::UnknownColumn(k.clone()).code(),
        LayoutProblem::KeptShown(k.clone()).code(),
        LayoutProblem::LastShown(k).code(),
        LayoutProblem::BadLimits.code(),
        LayoutProblem::BadData(String::new()).code(),
        LayoutProblem::NotKept(StoreProblem::ReadOnly).code(),
        StoreProblem::ReadOnly.code(),
        StoreProblem::Unreadable(String::new()).code(),
        StoreProblem::NotWritten(String::new()).code(),
        "row-table.layout-not-read",
        "row-table.reset-columns",
        "row-table.hide-column",
        "row-table.show-column",
        "row-table.always-shown",
        "row-table.sorted-ascending",
        "row-table.sorted-descending",
        "state.refused.sorted-by-column",
    ];
    for locale in [Locale::english(), Locale::parse("de").expect("de")] {
        let texts = Mf2Texts::new(fs_components_lists::row_table::words::TEXTS, &locale);
        for code in codes {
            let said = texts.plain(code);
            assert!(
                said != code && !said.is_empty(),
                "{code} has no text in {locale:?}"
            );
        }
    }
}

#[test]
fn the_direction_is_said_in_words_in_both_languages_and_an_unsorted_head_says_nothing() {
    use fs_components_form::sorting::{SortDirection, SortState};
    use fs_components_lists::row_table::sorted_text;
    use fs_components_mf2::Mf2Texts;
    use fs_components_words::Locale;
    let texts = |tag: &str| {
        Mf2Texts::new(
            fs_components_lists::row_table::words::TEXTS,
            &Locale::parse(tag).expect("tag"),
        )
    };
    let asc = sorted_text(SortState::Sorted(SortDirection::Ascending)).expect("a sentence");
    let desc = sorted_text(SortState::Sorted(SortDirection::Descending)).expect("a sentence");
    assert_eq!(texts("en").plain(asc.as_str()), "sorted ascending");
    assert_eq!(texts("en").plain(desc.as_str()), "sorted descending");
    assert_eq!(texts("de").plain(asc.as_str()), "aufsteigend sortiert");
    assert_eq!(texts("de").plain(desc.as_str()), "absteigend sortiert");
    assert_eq!(sorted_text(SortState::Unsorted), None);
}

/// The aria label of a sorted head is ONE message with arguments (title, direction): it must fill in both languages.
#[test]
fn the_head_label_message_fills_its_arguments_in_both_languages() {
    use fs_components_mf2::Mf2Texts;
    use fs_components_words::{Args, Locale, TextId, Words};
    for locale in [Locale::english(), Locale::parse("de").expect("de")] {
        let args = Args::new().text("title", "Name").text("direction", "X");
        let said = Mf2Texts::new(fs_components_lists::row_table::words::TEXTS, &locale)
            .say(&TextId::new("row-table.head-sorted"), &args);
        assert_eq!(said.text(), "Name, X", "{locale:?}");
    }
}
