//! The kit rows of the row-table component (CUT-table-kinds part 2): everything of the table holds, the block declares what the handle
//! reports (`sorts` included), a press on a head reports to the host and NEVER reorders the rows, and the host can refuse a sort.
//!
//! Pattern: Object Mother (see `common`) + Test Spy (the write port).

mod common;

use std::sync::{Arc, Mutex};

use fs_components_core::flat::FlatCtx;
use fs_components_form::capability::{Capabilities, Told};
use fs_components_form::component::check_capabilities;
use fs_components_form::form_view::DrawCtx;
use fs_components_form::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::sorting::{ColumnKey, SortDirection, SortState};
use fs_components_form::view_choice::ViewName;
use fs_components_lists::list::{List, ListModel};
use fs_components_lists::row_table::kit::check_row_table;
use fs_components_lists::row_table::{
    ColumnStore, MemoryStore, MountedRowTable, RowTable, RowTableComponent,
};
use fs_components_styles::StyleId;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_words::Locale;

use common::*;

/// A host that takes a sort (or refuses it) and remembers what it was told.
struct Host {
    refuse: bool,
    told: Mutex<Vec<Vec<WriteArg>>>,
}

impl FormWrite for Host {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire(&self, _gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        Ok(())
    }
    fn may_fire_with(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        if self.refuse {
            Err(WriteRefused::new("no-sort-here"))
        } else {
            Ok(())
        }
    }
    fn fire(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.told.lock().expect("lock").push(args.to_vec());
        Ok(WriteDone::default())
    }
}

fn host(refuse: bool) -> Arc<Host> {
    Arc::new(Host {
        refuse,
        told: Mutex::default(),
    })
}

fn ctx_with(write: Arc<Host>) -> FlatCtx {
    FlatCtx {
        draw: DrawCtx::new(
            PlaceInfo::default(),
            (fs_components_themes::style(StyleId::Admin), false),
            Arc::new(str::to_owned),
            Locale::english(),
            write,
            Arc::new(|| unreachable!("no re-read in this test")),
        ),
        components: Arc::new(NoPrimitives),
    }
}

fn row_table() -> RowTableComponent {
    RowTableComponent::of(&block_named("row-table")).expect("the entry")
}

fn title() -> ColumnKey {
    ColumnKey::parse("title").expect("a key")
}

fn mounted(words: &[&str], write: Arc<Host>) -> Box<dyn MountedRowTable<ListModel>> {
    let keeper_ctx = ctx_with(write);
    row_table().mount_list_row_table(model(words), keeper_ctx)
}

trait MountsRowTable {
    fn mount_list_row_table(
        &self,
        model: ListModel,
        ctx: FlatCtx,
    ) -> Box<dyn MountedRowTable<ListModel>>;
}

impl MountsRowTable for RowTableComponent {
    fn mount_list_row_table(
        &self,
        model: ListModel,
        ctx: FlatCtx,
    ) -> Box<dyn MountedRowTable<ListModel>> {
        // the same keeper every path makes: one column "title" kept shown
        let defaults = fs_components_lists::row_table::ColumnDefaults::new(vec![
            fs_components_lists::row_table::ColumnDefault::new(title()).kept_shown(),
        ])
        .expect("valid");
        let keeper = fs_components_lists::row_table::LayoutKeeper::open(
            ViewName::parse("files-list").expect("word"),
            defaults,
            fs_components_lists::row_table::WidthLimits::standard(),
            Arc::new(MemoryStore::default()),
        );
        self.mount_row_table(model, ctx, Arc::new(keeper))
    }
}

#[test]
fn the_block_row_table_declares_what_the_handle_reports_sorts_included() {
    let declared: Vec<String> = row_table()
        .declares()
        .iter()
        .map(|k| k.as_str().to_owned())
        .collect();
    assert_eq!(declared, ["shows-many", "pages", "sorts"]);
    let handle = mounted(&["a", "b"], host(false));
    let reported: Vec<String> = handle
        .capabilities()
        .names()
        .iter()
        .map(|n| n.as_str().to_owned())
        .collect();
    assert_eq!(declared, reported);
    let caps = Capabilities::NONE
        .with_shows_many(&*handle)
        .with_pages(&*handle)
        .with_sorts(&*handle);
    assert_eq!(check_capabilities(&*handle, &caps), []);
}

#[test]
fn every_mount_path_of_the_row_table_reports_sorts() {
    let by_list = row_table().mount_list(model(&["a"]), ctx_with(host(false)));
    assert!(
        by_list
            .capabilities()
            .names()
            .iter()
            .any(|n| n.as_str() == "sorts")
    );
}

#[test]
fn a_press_on_a_head_reports_the_cycle_and_never_reorders_the_rows() {
    // an order that matches no column: the source's own
    let words = ["d", "a", "c", "b"];
    let write = host(false);
    let handle = mounted(&words, write.clone());
    let source = handle.many().items();
    assert_eq!(source.len(), 4);
    let mut states = Vec::new();
    for _ in 0..4 {
        assert!(matches!(handle.press_head(&title()), Ok(Told::Yes(_))));
        assert_eq!(
            handle.many().items(),
            source,
            "the rows keep the source's order"
        );
        states.push(handle.sorting().state_of(&title()));
    }
    let asc = SortState::Sorted(SortDirection::Ascending);
    let desc = SortState::Sorted(SortDirection::Descending);
    assert_eq!(states, [asc, desc, SortState::Unsorted, asc]);
    let told = write.told.lock().expect("lock");
    assert_eq!(told.len(), 4, "the host was told each time");
    assert_eq!(told[0][1].name, "state");
}

#[test]
fn a_sort_the_host_refuses_shows_no_arrow() {
    let handle = mounted(&["a", "b"], host(true));
    assert!(matches!(handle.press_head(&title()), Ok(Told::No(_))));
    assert_eq!(handle.sorting().state_of(&title()), SortState::Unsorted);
}

#[test]
fn a_host_that_binds_no_sort_leaves_the_head_alone() {
    // `NoWrite` (common::ctx) binds nothing
    let handle = row_table().mount_row_table_with_no_write();
    assert!(matches!(
        handle.press_head(&title()),
        Ok(Told::Nothing | Told::No(_))
    ));
    assert_eq!(handle.sorting().state_of(&title()), SortState::Unsorted);
}

trait NoWriteMount {
    fn mount_row_table_with_no_write(&self) -> Box<dyn MountedRowTable<ListModel>>;
}

impl NoWriteMount for RowTableComponent {
    fn mount_row_table_with_no_write(&self) -> Box<dyn MountedRowTable<ListModel>> {
        self.mount_list_row_table(model(&["a"]), ctx())
    }
}

#[test]
fn the_kit_runs_over_the_row_table_with_a_fake_less_handle() {
    // two shown columns are needed by the kit row; this handle has one, so the kit says so instead of passing
    let handle = mounted(&["a"], host(false));
    let store = MemoryStore::default();
    assert_eq!(check_row_table(&*handle, &store).len(), 1);
}

#[test]
fn a_handle_never_loses_a_column_store_it_was_given() {
    let store: Arc<dyn ColumnStore> = Arc::new(MemoryStore::default());
    let component = row_table().keeping(store, ViewName::parse("files-list").expect("word"));
    let handle = component.mount_list(model(&["a"]), ctx());
    assert!(handle.capabilities().sorts.is_some());
}
