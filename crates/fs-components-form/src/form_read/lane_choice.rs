//! What the host chose about the lanes of a board: the field they follow and the heads.
//!
//! Pattern: Value Object – the choice travels as one object (the grouping field and the heads), so a view needs no loose pair.

use fs_kernel_types::PartName;

use super::{HeadRow, Heads};

/// The lanes the host asked for: `grouping` is the field the lanes follow (a checked part name) (`None` = no lanes asked), `heads` the list of heads
/// ([`Heads::Missing`] = asked for, but the list did not arrive).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LaneChoice {
    grouping: Option<PartName>,
    heads: Heads,
}

impl LaneChoice {
    /// A choice from the grouping field (if any) and the heads.
    #[must_use]
    pub fn new(grouping: Option<PartName>, heads: Heads) -> Self {
        Self { grouping, heads }
    }

    /// No lanes asked for.
    #[must_use]
    pub fn off() -> Self {
        Self::new(None, Heads::Rows(Vec::new()))
    }

    /// Lanes by `grouping`, with these heads.
    #[must_use]
    pub fn on(grouping: PartName, heads: Vec<HeadRow>) -> Self {
        Self::new(Some(grouping), Heads::Rows(heads))
    }

    /// The field the lanes follow; `None` = no lanes asked.
    #[must_use]
    pub fn grouping(&self) -> Option<&PartName> {
        self.grouping.as_ref()
    }

    /// The heads.
    #[must_use]
    pub fn heads(&self) -> &Heads {
        &self.heads
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_kernel_types::CheckedName;

    #[test]
    fn a_choice_keeps_its_grouping_and_heads() {
        let c = LaneChoice::on(
            PartName::parse("assignee").expect("a name"),
            vec![HeadRow::new("a", "")],
        );
        assert_eq!(
            c.grouping().map(fs_kernel_types::CheckedName::as_str),
            Some("assignee")
        );
        assert!(matches!(c.heads(), Heads::Rows(r) if r.len() == 1));
        assert!(LaneChoice::off().grouping().is_none());
    }
}
