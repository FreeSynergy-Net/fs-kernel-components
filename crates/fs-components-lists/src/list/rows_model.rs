//! The form `rows` read as the model of a list.
//!
//! Pattern: Adapter (channels in, `ShownValue` items out) – the cells come from the one mapping of the form (`columns_and_cells` below, shared
//! with table, grid, tree and row table); here the text of a cell is checked ONCE by the value kind `text` and becomes a leaf, so the list never
//! holds a bare string. A cell with several values (lines) becomes `Many`, an empty cell `Missing`.

use fs_components_commands::TextKey;
use fs_components_core::flat::BindRefused;
use fs_components_form::component::{Content, ShownPart, ShownValue};
use fs_components_form::form_read::{FieldInfo, FormInput};
use fs_components_form::form_view::{DrawCtx, said_or};
use fs_components_form::referent::ShownText;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::{BasicKind, Canonical, PartName, ValueKindName, Written};
use fs_kernel_types::{BasicType, TypeProblem};

use super::{ListBinding, ListItem, ListModel, PartSpec, RowsRefused};
use crate::grid::Column;

/// The value kind of a cell: text.
fn text_kind() -> Option<ValueKindName> {
    ValueKindName::basic(BasicType::Text)
}

/// A line of a cell as a checked leaf.
fn leaf(line: &str) -> Result<Canonical, TypeProblem> {
    BasicKind::of(BasicType::Text).map_or(Err(TypeProblem::Character), |kind| {
        fs_kernel_types::ValueKind::check(kind, &Written::new(line))
    })
}

/// The content of a cell: none, one line, or several.
fn content(cell: &str) -> Result<Content, RowsRefused> {
    let lines: Vec<&str> = cell.lines().filter(|l| !l.is_empty()).collect();
    let mut leaves = lines
        .iter()
        .map(|l| {
            leaf(l)
                .map(Content::Leaf)
                .map_err(|_| RowsRefused::CellNotText)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(match leaves.len() {
        0 => Content::Missing,
        1 => leaves.remove(0),
        _ => Content::Many(leaves),
    })
}

/// The name of the part of column `index` named `key`: the word of the field when it is a part name, else its place.
fn part_name(key: &str, index: usize) -> Result<PartName, TypeProblem> {
    PartName::parse(key).or_else(|_| PartName::parse(&format!("column{index}")))
}

/// The key of the text that names a column: the word of its field, else the name of the channel.
fn label_key(input: &FormInput, key: &str) -> TextKey {
    let field = ["columns", "state"]
        .iter()
        .filter_map(|channel| input.channel(channel))
        .flat_map(|channel| channel.fields.iter())
        .find(|field| field.name == key && !field.label.is_empty());
    field.map_or_else(
        || TextKey::new(format!("channel.{key}")),
        |field| TextKey::new(field.label.clone()),
    )
}

/// The list model of `input`: one part per column, one item per row (a whole of the cells of that row).
///
/// # Errors
/// [`RowsRefused`]: a row key that names no item, a cell the kind `text` refuses, or one key on two rows.
pub(crate) fn model_of(input: &FormInput, ctx: &DrawCtx) -> Result<ListModel, RowsRefused> {
    let (columns, rows) = columns_and_cells(input, ctx);
    let kind = text_kind().ok_or(RowsRefused::CellNotText)?;
    let names = columns
        .iter()
        .enumerate()
        .map(|(i, c)| part_name(&c.key, i).map_err(|_| RowsRefused::CellNotText))
        .collect::<Result<Vec<_>, _>>()?;
    let parts = columns
        .iter()
        .zip(&names)
        .map(|(c, name)| PartSpec::new(name.clone(), kind.clone(), label_key(input, &c.key)))
        .collect();
    let mut items = Vec::new();
    for (key, cells) in &rows {
        let key = super::keys::item_key(key).ok_or(RowsRefused::KeyNotAnItem)?;
        let mut shown = Vec::new();
        for (name, cell) in names.iter().zip(cells) {
            shown.push(ShownPart {
                name: name.clone(),
                value: ShownValue {
                    kind: kind.clone(),
                    content: content(cell)?,
                },
            });
        }
        let value = ShownValue {
            kind: kind.clone(),
            content: Content::Whole(shown),
        };
        items.push(ListItem::new(key, value));
    }
    ListModel::new(parts, items).map_err(|_| RowsRefused::KeyTwice)
}

/// Pattern: Value Object – the columns of a form `rows` and per row its key and the checked text of its cells (one per column).
pub(crate) struct ReadRows {
    pub(crate) columns: Vec<Column>,
    pub(crate) rows: Vec<(String, Vec<String>)>,
}

impl ListBinding {
    /// The columns of `input` (they depend on the channels only, so a refused form has them too).
    pub(crate) fn columns_of(input: &FormInput, ctx: &DrawCtx) -> Vec<Column> {
        columns_and_cells(input, ctx).0
    }

    /// The columns and cells of `input` as the binding reads them: what every view of `rows` shows.
    ///
    /// # Errors
    /// [`BindRefused`] with the reason of the refusal when the binding cannot read the form (a row key that names no item, one key
    /// on two rows, a cell the kind `text` refuses); the view tells the reason in words, it never shows the rows another way.
    pub(crate) fn read_rows(input: &FormInput, ctx: &DrawCtx) -> Result<ReadRows, BindRefused> {
        let model = model_of(input, ctx)?;
        let columns = Self::columns_of(input, ctx);
        let rows = input
            .rows
            .iter()
            .zip(model.items())
            .map(|(row, item)| (row.key.clone(), cells(item.value())))
            .collect();
        Ok(ReadRows { columns, rows })
    }
}

/// The text of the cells of an item: several lines are joined by a line break, none is empty.
fn cells(whole: &ShownValue) -> Vec<String> {
    match &whole.content {
        Content::Whole(parts) => parts.iter().map(|p| text(&p.value.content)).collect(),
        other => vec![text(other)],
    }
}

fn text(content: &Content) -> String {
    match content {
        Content::Leaf(leaf) => leaf.as_str().to_owned(),
        Content::Many(many) => many.iter().map(text).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

/// The words of the head of a column of a channel (`label`, `state`): the host's sentence for `channel.<name>`, else the name.
fn channel_head(ctx: &DrawCtx, name: &str) -> String {
    let key = format!("channel.{name}");
    said_or((ctx.say)(&key), &key, name)
}

/// The columns of `input` and, per row, its key and cells (one cell per column).
///
/// The one mapping of the form `rows`: the first column is the channel `label`, then one column per field of the channel
/// `columns`, then the channel `state`. A cell holds the values of ITS field (found by the path of the value, never by position):
/// several values are several lines in the cell, none is `""`. The head of a column is the word of the field, else its name.
fn columns_and_cells(
    input: &FormInput,
    ctx: &DrawCtx,
) -> (Vec<Column>, Vec<(String, Vec<String>)>) {
    let fields: &[FieldInfo] = input.channel("columns").map_or(&[], |c| &c.fields);
    // the channel `state` (the mark of a row, e.g. a level) is the last column, named by its field
    let state: Option<&FieldInfo> = input.channel("state").and_then(|c| c.fields.first());
    let mut cols = vec![Column::new("label", channel_head(ctx, "label"))];
    cols.extend(
        fields
            .iter()
            .map(|f| Column::new(f.name.as_str(), f.shown(&*ctx.say))),
    );
    cols.extend(
        state
            .iter()
            .map(|f| Column::new(f.name.as_str(), f.shown(&*ctx.say))),
    );
    let rows = input
        .rows
        .iter()
        .map(|r| {
            let mut cells = vec![r.label_in("label", &*ctx.say)];
            cells.extend(fields.iter().map(|f| {
                let shown = r.field_shown("columns", &f.name, &*ctx.say);
                let lines: Vec<&str> = shown.iter().map(ShownText::as_str).collect();
                lines.join("\n")
            }));
            if state.is_some() {
                let state = r.first_shown("state", &*ctx.say);
                cells.push(state.map(ShownText::into_string).unwrap_or_default());
            }
            (r.key.clone(), cells)
        })
        .collect();
    (cols, rows)
}
