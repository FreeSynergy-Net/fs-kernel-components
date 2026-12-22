//! The lanes the host chose, as the board's own plan.
//!
//! Pattern: Adapter – the neutral `LaneChoice` of the form side becomes the `LanePlan` the board draws from.

use fs_components_form::form_read::{HeadRow, Heads, LaneChoice};
use fs_kernel_types::CheckedName;

use crate::swimlanes::{LaneHead, LanePlan};

/// A head row as the board's head: an empty label shows the key.
fn head_of(row: &HeadRow) -> LaneHead {
    let label = if row.label.is_empty() {
        &row.key
    } else {
        &row.label
    };
    LaneHead::new(&row.key, label)
}

impl From<LaneChoice> for LanePlan {
    fn from(choice: LaneChoice) -> Self {
        match (choice.grouping(), choice.heads()) {
            (None, _) => Self::Off,
            (Some(_), Heads::Missing) => Self::Missing,
            (Some(grouping), Heads::Rows(rows)) => Self::On {
                grouping: grouping.as_str().to_owned(),
                heads: rows.iter().map(head_of).collect(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_kernel_types::PartName;

    #[test]
    fn no_grouping_is_off() {
        assert_eq!(LanePlan::from(LaneChoice::off()), LanePlan::Off);
    }

    #[test]
    fn missing_heads_are_missing() {
        let c = LaneChoice::new(
            Some(PartName::parse("assignee").expect("a name")),
            Heads::Missing,
        );
        assert_eq!(LanePlan::from(c), LanePlan::Missing);
    }

    #[test]
    fn heads_become_lane_heads_and_an_empty_label_is_the_key() {
        let c = LaneChoice::on(
            PartName::parse("assignee").expect("a name"),
            vec![HeadRow::new("a", "Ada"), HeadRow::new("b", "")],
        );
        assert_eq!(
            LanePlan::from(c),
            LanePlan::On {
                grouping: "assignee".into(),
                heads: vec![LaneHead::new("a", "Ada"), LaneHead::new("b", "b")],
            }
        );
    }
}
