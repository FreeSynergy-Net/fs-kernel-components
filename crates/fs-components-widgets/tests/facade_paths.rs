//! The facade `fs_components_widgets`: every public module and every re-export of today stays reachable
//! under its path, and `styles()` stays byte-equal (the order of the sheets is the cascade).
//!
//! The crate is cut into smaller crates; its paths are the contract of the consumers. This file is
//! the list: a path that goes away makes it fail to COMPILE.
//!
//! Pattern: none — a test file.
#![allow(unused_imports)]

// Every `pub mod` of lib.rs.
use fs_components_form::roving;
use fs_components_widgets::{
    agent_tree, avatar_group, badge, banner, breadcrumb, carousel, checklist, chip, column_table,
    craft, dialogs, disclosure, drafts, drop_zone, dropdown, feed, field_card, file_preview,
    file_tile, focus, grid, head_bar, help, icon, icon_theme, keys, landmark, lightbox, list_view,
    listbox, live, message_composer, message_list, meter, name_dialog, page_title, participant,
    person_face, person_picker, plan, popover, progress, range, share_dialog, slash_menu, slider,
    sortable_list, source_error, splitter, states, table, tabs, task_card, text, text_view, toast,
    tool_call, toolbar, tooltip, transfer_list, tree, tree_view,
};

// Every `pub use` of lib.rs, name for name (renames included).
use fs_components_form::key::{Handled, Key, KeyEvent};
use fs_components_widgets::{
    AVATAR_GROUP_MAX_SHOWN, Accordion, Align, AvatarGroup, Block, Breadcrumb, CandidateSource,
    CardAction, Choice, Column, ColumnLayout, ColumnWidth, Crumb, Disclosure, Document, Element,
    Fact, FieldCard, FilePreview, FileStore, FileTile, HeadBar, IconName, IconTheme, Inline, Item,
    KindLabels, Landmark, Lane, LayoutStore, LightBox, LinkHandler, ListItem, ListPosition,
    ListView, Mark, MarkKind, Media, NameDialog, NamePurpose, NoStore, PageTitle, Permission,
    Person, PersonFace, PersonOffer, PersonPicker, PinnedKind, Presence, PreviewContent, Row,
    RowSource, SafeText, Section, Sender, SenderKind, ShareDialog, Size, SlashLabels,
    SortableContent, SortableList, Tab, Tabs, TaskHandler, TextView, TileGrid, TitleLabels, Tone,
    ToolCall, ToolCallView, ToolItem, Toolbar, Transfer, TransferList, TreeNode, TreeView, VecRows,
};

// The functions are reached through `let`, so a changed signature shows too.
#[test]
fn the_re_exported_functions_are_reachable() {
    use fs_components_widgets as w;
    let _ = (
        w::avatar_group_initials,
        w::badge_count,
        w::badge_dot,
        w::cell_box,
        w::count_tasks,
        w::default_base_dirs,
        w::export_theme,
        w::fallback_family,
        w::head_button,
        w::head_face,
        w::icon,
        w::icon_named,
        w::icon_named_stroked,
        w::icon_stroked,
        w::index_theme,
        w::missing_glyphs,
        w::open_external,
        w::picture_fits,
        w::pinned_icon,
        w::safe_text,
        w::set_icon_theme,
        w::sheet_edge,
        w::sheet_edge_by,
        w::styles,
    );
}

/// FNV-1a, 64 bit: enough to see one changed byte; no dependency.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Golden (24.12.: the Craft button takes its size from the tokens (new class `.craft-btn-line-text`); the cell text of `list_view` gets its own class `.fs-list-cell-text`, so the cell draws at the size the fit measures; and the hover, focus and pressed rules of the 50 old-stock interactive classes, state-rule cards of 22.12.): the style sheet of all widgets is byte-equal to this one. The order of the
/// parts is the cascade; moving a module into another crate must not change a byte.
#[test]
fn styles_are_byte_equal_to_the_golden() {
    let css = fs_components_widgets::styles();
    assert_eq!(
        (css.len(), fnv(css.as_bytes())),
        (GOLDEN_LEN, GOLDEN_FNV),
        "styles() changed"
    );
}

/// Measured on main (v0.0.32, 62976de) before the split; re-measured with the `input-dialog` style
/// plus `row_table::STYLES` (+844 bytes: CUT-table-kinds), plus the `disabled` style of fs-components-overlays (+49 bytes), plus the grid rules of `cells-hold` (+232 bytes: P2), plus `card::STYLES` (+1699 bytes: P3), minus `calendar_view::STYLES` (-3307 bytes: B7, the widget is dropped), plus `detail_page::STYLES` replacing the page rules of the people workbench (+941 bytes net: people-B), plus `tile_grid::STYLES` and `.fs-card-shared` (+1184 bytes: people-C), plus `select::STYLES` (+1467 bytes: select-B3), plus `.fs-empty-actions` (+121 bytes: select-B8), minus `.fs-select-mark` (-77 bytes: Blinc's combobox replaced the check boxes), minus `opacity` of `.fs-card-ghost` (-15 bytes: the carried card is opaque), minus the fixed width of `select` (-28 bytes: it comes from the place), plus the widest width of `select` as `--select-width` (+447 bytes: a theme or style can change it), plus the three rules of the tabs frame (+137 bytes: TF-C2), plus the chosen row of `grid` and `table` (+249 bytes: MT-2), plus the chosen tile of `tile-grid` (+75 bytes: SH-3), plus `actor_mark::STYLES` of core replacing `.fs-detail-mark` (+105 bytes net: people blockers).
/// plus the hover and pressed rules of the toolbar on its own grounds (+72 bytes: button states).
/// plus the hover rules of the enabled Craft buttons (+168 bytes: user blocker 23.12.2026, `.craft-btn-line-live:hover` and `.craft-btn-fill-live:hover`).
/// plus the opaque card grounds `--card-hover-bg`, `--card-held-bg`, `--card-slot-bg` instead of `--accent-subtle` and `opacity` in `card::STYLES` (+18 bytes: kanban-drag-opaque-2).
/// plus `message_thread::STYLES` (+1913 bytes: the block message-thread, contract 0.23.0).
/// plus the focus and pressed rules of the six interactive Craft classes (+1011 bytes: kit row `interactive_states.rs`).
/// plus the focus tokens and the known pressed ground in those rules (+227 bytes: review of 6aed18b6).
const GOLDEN_LEN: usize = 78647;
const GOLDEN_FNV: u64 = 2_827_238_092_578_585_023;
