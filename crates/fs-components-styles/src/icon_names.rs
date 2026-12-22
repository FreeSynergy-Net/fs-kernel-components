//! The names of the icons the components use: the standard name where the Icon Naming Specification has one, ours with
//! the prefix `freesynergy-` where not.
//!
//! Pattern: Value object — one constant per name, defined once; callers name an [`IconName`], the picture is in an icon set.

use crate::icon_name::IconName;

/// An envelope: e-mail address.
pub const MAIL_MESSAGE_NEW: IconName = IconName::new("mail-message-new");
/// A handset: phone number.
pub const CALL_START: IconName = IconName::new("call-start");
/// A head and shoulders: person, name.
pub const AVATAR_DEFAULT: IconName = IconName::new("avatar-default");
/// A map pin: place, postal address.
pub const FREESYNERGY_PLACE: IconName = IconName::new("freesynergy-place");
/// A calendar page: date.
pub const X_OFFICE_CALENDAR: IconName = IconName::new("x-office-calendar");
/// A magnifier.
pub const SYSTEM_SEARCH: IconName = IconName::new("system-search");
/// A plus.
pub const LIST_ADD: IconName = IconName::new("list-add");
/// A cross.
pub const WINDOW_CLOSE: IconName = IconName::new("window-close");
/// A tick.
pub const FREESYNERGY_CHECK: IconName = IconName::new("freesynergy-check");
/// A triangle with a mark.
pub const DIALOG_WARNING: IconName = IconName::new("dialog-warning");
/// Two sheets.
pub const EDIT_COPY: IconName = IconName::new("edit-copy");
/// A folder.
pub const FOLDER: IconName = IconName::new("folder");
/// A picture file: a sheet with a hill and a sun.
pub const IMAGE_X_GENERIC: IconName = IconName::new("image-x-generic");
/// A text file: a sheet with lines.
pub const TEXT_X_GENERIC: IconName = IconName::new("text-x-generic");
/// An archive: a sheet with a zip.
pub const PACKAGE_X_GENERIC: IconName = IconName::new("package-x-generic");
/// An audio file: a sheet with a note.
pub const AUDIO_X_GENERIC: IconName = IconName::new("audio-x-generic");
/// A video file: a sheet with a play mark.
pub const VIDEO_X_GENERIC: IconName = IconName::new("video-x-generic");
/// A document for reading: a sheet with a fold mark.
pub const APPLICATION_PDF: IconName = IconName::new("application-pdf");
/// A spreadsheet: a sheet with a grid.
pub const X_OFFICE_SPREADSHEET: IconName = IconName::new("x-office-spreadsheet");
/// A document: a sheet with a heading and lines.
pub const X_OFFICE_DOCUMENT: IconName = IconName::new("x-office-document");
/// A presentation: a sheet with a screen.
pub const X_OFFICE_PRESENTATION: IconName = IconName::new("x-office-presentation");
/// A code file: a sheet with brackets.
pub const TEXT_X_SCRIPT: IconName = IconName::new("text-x-script");
/// A file of a kind we do not know: a plain sheet.
pub const FREESYNERGY_FILE_UNKNOWN: IconName = IconName::new("freesynergy-file-unknown");
/// Scissors: cut.
pub const EDIT_CUT: IconName = IconName::new("edit-cut");
/// A clipboard: paste.
pub const EDIT_PASTE: IconName = IconName::new("edit-paste");
/// A pencil: rename.
pub const FREESYNERGY_EDIT_RENAME: IconName = IconName::new("freesynergy-edit-rename");
/// Three dots joined: share.
pub const FREESYNERGY_SHARE: IconName = IconName::new("freesynergy-share");
/// A bin: trash.
pub const USER_TRASH: IconName = IconName::new("user-trash");
/// Two arrows, up and down: sort.
pub const VIEW_SORT_ASCENDING: IconName = IconName::new("view-sort-ascending");
/// Lines: list view.
pub const VIEW_LIST_DETAILS: IconName = IconName::new("view-list-details");
/// Four squares: grid view.
pub const VIEW_GRID: IconName = IconName::new("view-grid");
/// A panel at the side: details.
pub const FREESYNERGY_VIEW_DETAILS: IconName = IconName::new("freesynergy-view-details");
/// An arrow to the left: back.
pub const GO_PREVIOUS: IconName = IconName::new("go-previous");
/// An arrow to the right: forward.
pub const GO_NEXT: IconName = IconName::new("go-next");
/// An arrow up: up one folder.
pub const GO_UP: IconName = IconName::new("go-up");
/// A circle with an arrow: reload.
pub const VIEW_REFRESH: IconName = IconName::new("view-refresh");
/// A house: home.
pub const USER_HOME: IconName = IconName::new("user-home");
/// A drive: a place to keep files.
pub const DRIVE_HARDDISK: IconName = IconName::new("drive-harddisk");
/// An arrow into a tray: upload.
pub const FREESYNERGY_UPLOAD: IconName = IconName::new("freesynergy-upload");
/// An arrow out of a tray: download.
pub const FREESYNERGY_DOWNLOAD: IconName = IconName::new("freesynergy-download");
/// A funnel: filter.
pub const FREESYNERGY_FILTER: IconName = IconName::new("freesynergy-filter");
/// Two arrows, one up and one down: what is being sent and received.
pub const FREESYNERGY_TRANSFERS: IconName = IconName::new("freesynergy-transfers");
/// A chevron pointing down: open, fold out.
pub const GO_DOWN: IconName = IconName::new("go-down");
/// A chevron pointing right: folded, a step in a path.
pub const FREESYNERGY_CHEVRON_RIGHT: IconName = IconName::new("freesynergy-chevron-right");
/// A chevron pointing up: one step more.
pub const FREESYNERGY_CHEVRON_UP: IconName = IconName::new("freesynergy-chevron-up");
/// A slider: settings.
pub const PREFERENCES_SYSTEM: IconName = IconName::new("preferences-system");
/// Three dots: more.
pub const FREESYNERGY_MORE: IconName = IconName::new("freesynergy-more");
/// A circle with an i: information.
pub const DIALOG_INFORMATION: IconName = IconName::new("dialog-information");
/// A clock with a way back: the history of a page.
pub const DOCUMENT_OPEN_RECENT: IconName = IconName::new("document-open-recent");
/// A globe: the language of a page.
pub const FREESYNERGY_LANGUAGE: IconName = IconName::new("freesynergy-language");
/// A star: a favourite.
pub const STARRED: IconName = IconName::new("starred");
/// A pencil: edit.
pub const DOCUMENT_EDIT: IconName = IconName::new("document-edit");
/// Lines of different lengths: the outline of a page.
pub const FREESYNERGY_OUTLINE: IconName = IconName::new("freesynergy-outline");
