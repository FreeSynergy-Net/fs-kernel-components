//! The text of a layout, read and written.
//!
//! Pattern: Memento codec – the ONE place that knows the words of [`StoredLayout`]; a key the view does not know is dropped by
//! the caller, nonsense reads as nothing.

use std::collections::{BTreeMap, BTreeSet};

use fs_components_form::sorting::ColumnKey;
use fs_kernel_types::contract_name::CheckedName;

use super::StoredLayout;
use crate::table::kind::ColumnWidth;

/// What a stored text says, with keys that parse; whether the view knows them is for the layout to decide.
#[derive(Default)]
pub(super) struct Said {
    pub order: Vec<ColumnKey>,
    pub hidden: BTreeSet<ColumnKey>,
    pub widths: BTreeMap<ColumnKey, ColumnWidth>,
}

/// The words for these.
pub(super) fn write(
    order: &[ColumnKey],
    hidden: &BTreeSet<ColumnKey>,
    widths: &BTreeMap<ColumnKey, ColumnWidth>,
) -> StoredLayout {
    let keys = |list: Vec<&ColumnKey>| {
        list.into_iter()
            .map(CheckedName::as_str)
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut parts = vec![format!("order={}", keys(order.iter().collect()))];
    if !hidden.is_empty() {
        parts.push(format!("hidden={}", keys(hidden.iter().collect())));
    }
    parts.extend(
        widths
            .iter()
            .map(|(key, width)| format!("width.{key}={}", width.pixels())),
    );
    StoredLayout::from_text(parts.join(";"))
}

/// What the text says.
pub(super) fn read(stored: &StoredLayout) -> Said {
    let mut said = Said::default();
    for part in stored.as_text().split(';') {
        let Some((name, value)) = part.split_once('=') else {
            continue;
        };
        let keys = || value.split(',').filter_map(|k| ColumnKey::parse(k).ok());
        match name {
            "order" => {
                for key in keys() {
                    if !said.order.contains(&key) {
                        said.order.push(key);
                    }
                }
            }
            "hidden" => said.hidden.extend(keys()),
            _ => {
                let width = value.parse::<u16>().ok().and_then(ColumnWidth::of);
                if let (Some(key), Some(width)) = (
                    name.strip_prefix("width.")
                        .and_then(|k| ColumnKey::parse(k).ok()),
                    width,
                ) {
                    said.widths.insert(key, width);
                }
            }
        }
    }
    said
}
