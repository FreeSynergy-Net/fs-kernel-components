//! The context (the directory of a theme, by the Icon Theme Specification) an icon belongs to.
//!
//! Pattern: Value object — a closed set of the directories of the specification, each telling its own names.

/// The context an icon belongs to.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconContext {
    /// Things people do: edit-copy, go-previous ...
    Actions,
    /// Kinds of file: text-x-generic, image-x-generic ...
    MimeTypes,
    /// Places: folder, user-home, user-trash ...
    Places,
    /// Devices: drive-harddisk ...
    Devices,
    /// Status: dialog-warning ...
    Status,
    /// Categories: preferences-system ...
    Categories,
}

impl IconContext {
    /// The directory name of the context in a theme (`actions`, `mimetypes`, ...).
    pub const fn directory(self) -> &'static str {
        match self {
            IconContext::Actions => "actions",
            IconContext::MimeTypes => "mimetypes",
            IconContext::Places => "places",
            IconContext::Devices => "devices",
            IconContext::Status => "status",
            IconContext::Categories => "categories",
        }
    }

    /// The `Context=` of the directory in `index.theme`.
    pub const fn context(self) -> &'static str {
        match self {
            IconContext::Actions => "Actions",
            IconContext::MimeTypes => "MimeTypes",
            IconContext::Places => "Places",
            IconContext::Devices => "Devices",
            IconContext::Status => "Status",
            IconContext::Categories => "Categories",
        }
    }
}
