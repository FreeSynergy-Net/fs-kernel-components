//! What a view of the form `rows` shows when the list binding refuses the form: the reason, in words (see `notice`).

mod notice;

#[cfg(test)]
pub(crate) use notice::TEXTS;
pub(crate) use notice::refused_notice;
