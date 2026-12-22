//! The delivery state of a message.
//!
//! Pattern: State (a closed set of three, named in this one place; the sentence of each is a text object).

use super::words::{DELIVERED, NOT_DELIVERED, SENT};

/// Where a message is on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Handed to the transport.
    Sent,
    /// Arrived at the other side.
    Delivered,
    /// Did not arrive; the reader may try again.
    Failed,
}

impl Delivery {
    /// The state a channel value names; a word that is none of them names nothing (nothing is drawn for it).
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "sent" => Some(Self::Sent),
            "delivered" => Some(Self::Delivered),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    /// The id of the sentence that names the state.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Sent => SENT,
            Self::Delivered => DELIVERED,
            Self::Failed => NOT_DELIVERED,
        }
    }

    /// The class of the mark of this state.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::Sent => "fs-mt-delivery-sent",
            Self::Delivered => "fs-mt-delivery-delivered",
            Self::Failed => "fs-mt-delivery-failed",
        }
    }
}
