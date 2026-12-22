//! The icons built into the code: what is drawn when no icon set has a name.
//!
//! Pattern: Registry — a table of names over their outlines (`builtin_drawings.rs`), with the other standard names that mean
//! the same (aliases) in front of it. The lookups live here once; callers ask by [`IconName`], never by a closed enum.
//! Card: the outlines belong in the icon set `fs-icons`; this is the old stock until it carries every name.

use crate::builtin_drawings::DRAWINGS;
use crate::icon_context::IconContext;
use crate::icon_name::IconName;
use crate::icon_names;

/// Other standard names that mean the same as a built-in name: (the other name, the built-in one).
const ALIASES: &[(&str, IconName)] = &[
    ("document-new", icon_names::LIST_ADD),
    ("folder-new", icon_names::FOLDER),
    ("edit-delete", icon_names::USER_TRASH),
    ("edit-find", icon_names::SYSTEM_SEARCH),
    ("go-home", icon_names::USER_HOME),
    ("drive-removable-media", icon_names::DRIVE_HARDDISK),
    ("view-sort-descending", icon_names::VIEW_SORT_ASCENDING),
    ("document-send", icon_names::FREESYNERGY_UPLOAD),
    ("application-x-zip", icon_names::PACKAGE_X_GENERIC),
    ("text-html", icon_names::TEXT_X_SCRIPT),
];

/// The sheet of a file icon with the fold of its corner; the rest of the outline is the sign on it.
const SHEET_OUTLINE: &str = "M6 3h8l4 4v14H6z M14 3v4h4 ";

/// Every built-in name, in a fixed order: for icon sheets, the export of a theme and tests.
pub fn all() -> impl Iterator<Item = IconName> {
    DRAWINGS.iter().map(|(name, ..)| *name)
}

/// The built-in name `name` stands for: its own, or the built-in one an alias means; `None` when nothing is built in.
pub fn resolve(name: IconName) -> Option<IconName> {
    let held = |wanted: &str| DRAWINGS.iter().find(|(n, ..)| n.as_str() == wanted);
    held(name.as_str()).map(|(n, ..)| *n).or_else(|| {
        ALIASES
            .iter()
            .find(|(other, _)| *other == name.as_str())
            .map(|(_, built_in)| *built_in)
    })
}

/// The outline (SVG path data on a 24 x 24 grid) of `name` or of what it is an alias of; `None` when nothing is built in.
pub fn outline(name: IconName) -> Option<&'static str> {
    let built_in = resolve(name)?;
    DRAWINGS
        .iter()
        .find(|(n, ..)| *n == built_in)
        .map(|(.., path)| *path)
}

/// The outline of `name`, or the plain sheet of a file of a kind we do not know when nothing is built in.
pub fn drawing(name: IconName) -> &'static str {
    outline(name).unwrap_or_else(|| outline(icon_names::FREESYNERGY_FILE_UNKNOWN).unwrap_or(""))
}

/// The context of `name` in a theme (`Actions` when nothing is built in).
pub fn context(name: IconName) -> IconContext {
    resolve(name)
        .and_then(|built_in| DRAWINGS.iter().find(|(n, ..)| *n == built_in))
        .map_or(IconContext::Actions, |(_, context, _)| *context)
}

/// Does `name` show a kind of thing (a folder or a file kind), so that it is drawn in colour with a body?
pub fn is_kind(name: IconName) -> bool {
    outline(name).is_some_and(|path| path.starts_with(SHEET_OUTLINE.trim_end()))
        || resolve(name) == Some(icon_names::FOLDER)
}

/// The sign on the sheet of a file icon (what the outline has after the sheet); empty for the others. An arrow icon is its
/// own sign (a pinned folder carries it on its front).
pub fn sign(name: IconName) -> &'static str {
    let path = drawing(name);
    if resolve(name) == Some(icon_names::FREESYNERGY_DOWNLOAD) {
        return path;
    }
    path.strip_prefix(SHEET_OUTLINE).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_held_once_and_has_an_outline() {
        let mut seen = Vec::new();
        for name in all() {
            assert!(!seen.contains(&name), "{name} is used twice");
            seen.push(name);
            assert_eq!(resolve(name), Some(name), "{name}");
            assert!(drawing(name).starts_with('M'), "{name}");
        }
        assert_eq!(seen.len(), 53);
    }

    #[test]
    fn our_own_names_have_the_prefix_and_the_standard_ones_are_the_standard() {
        for name in all() {
            assert!(!name.as_str().contains(' '), "{name}");
        }
        assert_eq!(icon_names::EDIT_COPY.as_str(), "edit-copy");
        assert_eq!(icon_names::GO_PREVIOUS.as_str(), "go-previous");
        assert_eq!(
            resolve(IconName::new("edit-delete")),
            Some(icon_names::USER_TRASH)
        );
        assert_eq!(resolve(IconName::new("nothing-here")), None);
        assert_eq!(context(icon_names::USER_TRASH), IconContext::Places);
    }

    #[test]
    fn a_file_icon_has_a_sign_and_the_others_have_none() {
        assert!(sign(icon_names::APPLICATION_PDF).starts_with('M'));
        assert_eq!(sign(icon_names::USER_TRASH), "");
        assert_eq!(all().filter(|n| is_kind(*n)).count(), 12);
    }

    #[test]
    fn an_unknown_name_is_drawn_as_the_unknown_file() {
        assert_eq!(
            drawing(IconName::new("nothing-here")),
            drawing(icon_names::FREESYNERGY_FILE_UNKNOWN)
        );
    }
}
