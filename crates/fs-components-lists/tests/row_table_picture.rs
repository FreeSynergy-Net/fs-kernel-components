//! Pictures of the row-table and the grid-table, drawn offscreen (CUT-table-kinds part 2). They need a graphics adapter; without one the
//! test says so and passes. They are written only when `FS_COMP_SHOTS` names a folder (never into a temp folder: /tmp is RAM).
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]

use std::path::PathBuf;
use std::sync::Arc;

use fs_components_core::form_view::prelude::BlincFormView;
use fs_components_form::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::page_scope::{MemoryScope, PageScope};
use fs_components_form::sorting::{ColumnKey, ColumnSort, SortDirection};
use fs_components_lists::row_table::form_view::View;
use fs_components_lists::row_table::{ColumnStore, MemoryStore, StoredLayout};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_words::Locale;

fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.to_owned(),
        fields: fields
            .iter()
            .map(|f| FieldInfo::new(*f, "field-text").labelled(format!("files.{f}")))
            .collect(),
        choices: Vec::new(),
    }
}

fn row(key: &str, label: &str, size: &str, modified: &str, kind: &str) -> FormRow {
    FormRow::of(key, &[("label", label)]).with_values(
        "columns",
        &[("size", size), ("modified", modified), ("kind", kind)],
    )
}

fn input() -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: vec![
            row("a", "Alpha.txt", "12 KB", "2026-12-14", "text"),
            row("b", "Budget.ods", "88 KB", "2026-12-15", "sheet"),
            row("c", "Cover.png", "1.2 MB", "2026-12-10", "picture"),
            row("d", "Draft.md", "3 KB", "2026-12-16", "text"),
        ],
        channels: vec![channel("columns", &["size", "modified", "kind"])],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(scope: Arc<dyn PageScope>) -> DrawCtx {
    DrawCtx::new(
        fs_components_form::form_view::PlaceInfo::default().with_option("scope", "files-list"),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(|k| match k {
            "files.size" => "Size".to_owned(),
            "files.modified" => "Modified".to_owned(),
            "files.kind" => "Kind".to_owned(),
            "channel.label" => "Name".to_owned(),
            other => other.to_owned(),
        }),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
    .with_page_scope(scope)
}

fn css() -> String {
    [
        fs_components_styles::styles::craft_sheet::SHEET,
        fs_components_lists::table::STYLES,
        fs_components_lists::row_table::STYLES,
        fs_components_lists::grid::STYLES,
    ]
    .concat()
}

fn draw(name: &str, view: &dyn BlincFormView, scope: Arc<dyn PageScope>) {
    let Some(dir) = std::env::var_os("FS_COMP_SHOTS").map(PathBuf::from) else {
        eprintln!("FS_COMP_SHOTS is not set: no picture written");
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let mounted = view.mount(input(), ctx(scope));
    let canvas = Canvas::new(640, 240, css());
    let path = dir.join(name);
    match draw_to_png(&canvas, |w, h| mounted.build(w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => other.expect("the picture is drawn"),
    }
}

#[test]
fn the_row_table_with_a_sorted_column_a_chosen_row_and_a_sized_column() {
    // the person's choice, as a store keeps it: the size column first and wide, the kind column hidden
    let store = Arc::new(MemoryStore::default());
    let view_name = fs_components_form::view_choice::ViewName::parse("files-list").unwrap();
    store
        .save(
            &view_name,
            &StoredLayout::from_text(
                "order=label,modified,size,kind;hidden=kind;width.label=210;width.size=170",
            ),
        )
        .unwrap();
    let scope = MemoryScope::default();
    scope.choose("files-list", Some("b"));
    let view = View::keeping(store).sorted_by(ColumnSort {
        column: ColumnKey::parse("modified").unwrap(),
        direction: SortDirection::Descending,
    });
    draw("rowtable.png", &view, Arc::new(scope));
}

#[test]
fn the_grid_table() {
    draw(
        "gridtable.png",
        &fs_components_lists::grid_table::form_view::View,
        Arc::new(MemoryScope::default()),
    );
}
