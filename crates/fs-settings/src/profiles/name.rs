//! The names of stored profiles and the refusals of the store.
//!
//! Pattern: Value Object check (reuses [`ProfileName`]: 1 to 64 characters, one line, no control character; card S31)
//! and one maker per refusal.

use fs_interfaces::module::Refusal;

use crate::profile_name::ProfileName;

/// `text` as a profile name, exactly as given: a padded name is refused, never trimmed into another one.
pub(super) fn checked(text: &str) -> Result<ProfileName, Refusal> {
    ProfileName::new(text)
        .ok()
        .filter(|n| n.as_str() == text)
        .ok_or_else(|| bad("a profile name has 1 to 64 characters, one line, no blank at an end"))
}

/// Whether `a` and `b` are the same name (case ignored, as everywhere for profile names).
pub(super) fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

pub(super) fn bad(detail: &str) -> Refusal {
    Refusal::of("bad-arguments", 400, detail)
}

pub(super) fn forbidden(detail: &str) -> Refusal {
    Refusal::of("forbidden", 403, detail)
}

pub(super) fn missing(detail: &str) -> Refusal {
    Refusal::of("not-found", 404, detail)
}

pub(super) fn taken(detail: &str) -> Refusal {
    Refusal::of("conflict", 409, detail)
}

pub(super) fn unavailable(detail: &str) -> Refusal {
    Refusal::of("unavailable", 503, detail)
}
