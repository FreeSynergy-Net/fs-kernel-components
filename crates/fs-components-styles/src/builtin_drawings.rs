//! The outlines built into the code (24 x 24 grid), the second link of the chain when no icon set has a name.
//!
//! Pattern: Value object — a table of (name, context, outline); drawn by us, none taken from another icon set (ADR 0066).

use crate::icon_context::IconContext;
use crate::icon_name::IconName;
use crate::icon_names;

/// Every built-in icon: its name, its context in a theme and its outline as SVG path data.
pub(crate) const DRAWINGS: &[(IconName, IconContext, &str)] = &[
    (
        icon_names::MAIL_MESSAGE_NEW,
        IconContext::Actions,
        "M4 6h16v12H4z M4 7l8 6 8-6",
    ),
    (
        icon_names::CALL_START,
        IconContext::Actions,
        "M7 3h3l1.5 4-2 1.5a11 11 0 0 0 5 5L16.5 11.5 21 13v3a2 2 0 0 1-2 2A16 16 0 0 1 5 5a2 2 0 0 1 2-2z",
    ),
    (
        icon_names::AVATAR_DEFAULT,
        IconContext::Status,
        "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z M4 20c0-4 3.5-6 8-6s8 2 8 6",
    ),
    (
        icon_names::FREESYNERGY_PLACE,
        IconContext::Places,
        "M12 21s7-6.2 7-11a7 7 0 1 0-14 0c0 4.8 7 11 7 11z M12 12a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z",
    ),
    (
        icon_names::X_OFFICE_CALENDAR,
        IconContext::MimeTypes,
        "M4 6h16v14H4z M4 10h16 M8 3v4 M16 3v4",
    ),
    (
        icon_names::SYSTEM_SEARCH,
        IconContext::Actions,
        "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14z M16 16l4.5 4.5",
    ),
    (
        icon_names::LIST_ADD,
        IconContext::Actions,
        "M12 5v14 M5 12h14",
    ),
    (
        icon_names::WINDOW_CLOSE,
        IconContext::Actions,
        "M6 6l12 12 M18 6L6 18",
    ),
    (
        icon_names::FREESYNERGY_CHECK,
        IconContext::Status,
        "M5 12.5l4.5 4.5L19 7.5",
    ),
    (
        icon_names::DIALOG_WARNING,
        IconContext::Status,
        "M12 4L21 20H3z M12 10v4.5 M12 17.2v.3",
    ),
    (
        icon_names::EDIT_COPY,
        IconContext::Actions,
        "M8 8h11v12H8z M5 16V4h11",
    ),
    (
        icon_names::FOLDER,
        IconContext::Places,
        "M3 7a2 2 0 0 1 2-2h4.5l2 2.5H19a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
    ),
    (
        icon_names::IMAGE_X_GENERIC,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M8.5 17l2.5-3.5 2 2 1.5-1.5 2 3z",
    ),
    (
        icon_names::TEXT_X_GENERIC,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M9 12h6 M9 15h6 M9 18h4",
    ),
    (
        icon_names::PACKAGE_X_GENERIC,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M11 8h2 M11 11h2 M11 14h2 M10.5 17h3v2h-3z",
    ),
    (
        icon_names::AUDIO_X_GENERIC,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M11 17V11l4-1v6 M9.5 18.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z M13.5 17.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z",
    ),
    (
        icon_names::VIDEO_X_GENERIC,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M10 11l5 3-5 3z",
    ),
    (
        icon_names::APPLICATION_PDF,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M8.5 17.5c1.5-1 3-4 3.5-7 .5 3 2 5 3.5 5.5-2 0-4.5.5-7 1.5z",
    ),
    (
        icon_names::X_OFFICE_SPREADSHEET,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M8 11h8 M8 14h8 M8 17h8 M11 11v8",
    ),
    (
        icon_names::X_OFFICE_DOCUMENT,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M8.5 11h7 M8.5 14h7 M8.5 17h5",
    ),
    (
        icon_names::X_OFFICE_PRESENTATION,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M8 11h8v5H8z M12 16v2.5",
    ),
    (
        icon_names::TEXT_X_SCRIPT,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4 M10.5 11l-2 2.5 2 2.5 M13.5 11l2 2.5-2 2.5",
    ),
    (
        icon_names::FREESYNERGY_FILE_UNKNOWN,
        IconContext::MimeTypes,
        "M6 3h8l4 4v14H6z M14 3v4h4",
    ),
    (
        icon_names::EDIT_CUT,
        IconContext::Actions,
        "M7 9a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z M7 20a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z M8.8 7.8L19 17 M8.8 16.2L19 7",
    ),
    (
        icon_names::EDIT_PASTE,
        IconContext::Actions,
        "M7 5h10v16H7z M9.5 3h5v4h-5z M10 12h4 M10 15.5h4",
    ),
    (
        icon_names::FREESYNERGY_EDIT_RENAME,
        IconContext::Actions,
        "M4 20l1-4L16.5 4.5l3 3L8 19z M14.5 6.5l3 3",
    ),
    (
        icon_names::FREESYNERGY_SHARE,
        IconContext::Actions,
        "M18 8a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z M6 14.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z M18 21a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z M8.2 10.8l7.6-4.1 M8.2 13.2l7.6 4.1",
    ),
    (
        icon_names::USER_TRASH,
        IconContext::Places,
        "M5 7h14 M9 7V4.5h6V7 M7 7l1 13h8l1-13 M10 11v6 M14 11v6",
    ),
    (
        icon_names::VIEW_SORT_ASCENDING,
        IconContext::Actions,
        "M8 19V5 M4.5 8.5L8 5l3.5 3.5 M16 5v14 M12.5 15.5L16 19l3.5-3.5",
    ),
    (
        icon_names::VIEW_LIST_DETAILS,
        IconContext::Actions,
        "M4 6h16 M4 12h16 M4 18h16",
    ),
    (
        icon_names::VIEW_GRID,
        IconContext::Actions,
        "M4 4h6.5v6.5H4z M13.5 4H20v6.5h-6.5z M4 13.5h6.5V20H4z M13.5 13.5H20V20h-6.5z",
    ),
    (
        icon_names::FREESYNERGY_VIEW_DETAILS,
        IconContext::Actions,
        "M4 5h16v14H4z M14 5v14 M16.5 9h1 M16.5 12h1",
    ),
    (
        icon_names::GO_PREVIOUS,
        IconContext::Actions,
        "M19 12H5 M11 6l-6 6 6 6",
    ),
    (
        icon_names::GO_NEXT,
        IconContext::Actions,
        "M5 12h14 M13 6l6 6-6 6",
    ),
    (
        icon_names::GO_UP,
        IconContext::Actions,
        "M12 19V5 M6 11l6-6 6 6",
    ),
    (
        icon_names::VIEW_REFRESH,
        IconContext::Actions,
        "M19.5 12a7.5 7.5 0 1 1-2.3-5.4 M19.5 4.5v4h-4",
    ),
    (
        icon_names::USER_HOME,
        IconContext::Places,
        "M4 11l8-7 8 7 M6 10v10h12V10 M10 20v-6h4v6",
    ),
    (
        icon_names::DRIVE_HARDDISK,
        IconContext::Devices,
        "M4 14h16v5H4z M6 14l2-8h8l2 8 M16.5 16.5h.5",
    ),
    (
        icon_names::FREESYNERGY_UPLOAD,
        IconContext::Actions,
        "M12 16V5 M7 9.5L12 5l5 4.5 M5 15v4h14v-4",
    ),
    (
        icon_names::FREESYNERGY_DOWNLOAD,
        IconContext::Actions,
        "M12 5v11 M7 11.5l5 5 5-5 M5 15v4h14v-4",
    ),
    (
        icon_names::FREESYNERGY_FILTER,
        IconContext::Actions,
        "M4 5h16l-6 8v6l-4-2v-4z",
    ),
    (
        icon_names::FREESYNERGY_TRANSFERS,
        IconContext::Actions,
        "M7 4v14 M3.5 14.5L7 18l3.5-3.5 M17 20V6 M13.5 9.5L17 6l3.5 3.5",
    ),
    (icon_names::GO_DOWN, IconContext::Actions, "M6 9l6 6 6-6"),
    (
        icon_names::FREESYNERGY_CHEVRON_RIGHT,
        IconContext::Actions,
        "M9 6l6 6-6 6",
    ),
    (
        icon_names::FREESYNERGY_CHEVRON_UP,
        IconContext::Actions,
        "M6 15l6-6 6 6",
    ),
    (
        icon_names::PREFERENCES_SYSTEM,
        IconContext::Categories,
        "M4 7h10 M18 7h2 M14 5v4 M4 17h2 M10 17h10 M6 15v4 M4 12h16",
    ),
    (
        icon_names::FREESYNERGY_MORE,
        IconContext::Actions,
        "M5 12h.5 M12 12h.5 M19 12h.5",
    ),
    (
        icon_names::DIALOG_INFORMATION,
        IconContext::Status,
        "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z M12 11v6 M12 7.5v.5",
    ),
    (
        icon_names::DOCUMENT_OPEN_RECENT,
        IconContext::Actions,
        "M4 12a8 8 0 1 0 2.5-5.8 M4 4v4h4 M12 8v4.5l3 2",
    ),
    (
        icon_names::FREESYNERGY_LANGUAGE,
        IconContext::Actions,
        "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z M3 12h18 M12 3c3 3 3 15 0 18 M12 3c-3 3-3 15 0 18",
    ),
    (
        icon_names::STARRED,
        IconContext::Status,
        "M12 4l2.4 5 5.6.7-4.1 3.8 1.1 5.5L12 16.3 7 19l1.1-5.5L4 9.7 9.6 9z",
    ),
    (
        icon_names::DOCUMENT_EDIT,
        IconContext::Actions,
        "M5 19l1-4L16.5 4.5a2 2 0 0 1 3 3L9 18z M14.5 6.5l3 3",
    ),
    (
        icon_names::FREESYNERGY_OUTLINE,
        IconContext::Actions,
        "M5 6h14 M5 10h10 M5 14h12 M5 18h7",
    ),
];
