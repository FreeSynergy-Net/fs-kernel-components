//! What sort of thing an item is, for the draw order.
//!
//! Pattern: Value Object – the owner tells the canvas whether an item is a note or not; the canvas has no other say about
//! the look of an item (the data of the draw order puts the sorts in bands).

/// Pattern: Value Object – the sort of an item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Class {
    /// A card or a drawn frame.
    #[default]
    Item,
    /// A note: a free text that lies behind the connectors.
    Note,
}
