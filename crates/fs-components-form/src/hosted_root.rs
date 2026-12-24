//! The contract of the ROOT component a host shows: its title, its close request, its status line, its menus and shortcuts.
//!
//! Pattern: Port (hexagonal) – the host (window owner, form runner) talks to the root only through these traits and never
//! names the toolkit; a toolkit part implements them for its own root object and keeps that object itself. Every signature is
//! plain data (words, ids, actions, states): no toolkit type, no drawn element, no closure that takes a toolkit type. There is no
//! downcast: a host that must show a root hands the [`RootId`] back to the toolkit part that made it.

use std::fmt;
use std::sync::Arc;

use fs_components_commands::{Keymap, TextKey};
use fs_kernel_words::Locale;

use crate::hosted_menu::Menu;
use crate::privacy::Privacy;
use crate::status::Status;

/// The name of one hosted root, unique within the process; the toolkit part that made the root finds it again by this name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RootId(pub u64);

/// What a hosted root refuses, told in words.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RootError {
    /// Two menu entries have this id; nothing changed.
    DuplicateMenuEntry(String),
    /// Anything else the root refuses, in words.
    Refused(String),
}

impl fmt::Display for RootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateMenuEntry(id) => write!(f, "two menu entries have the id {id:?}"),
            Self::Refused(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for RootError {}

/// What runs when a menu entry is chosen: it receives the id of the entry.
pub type OnChoose = Box<dyn Fn(&str) + Send + Sync>;

/// What runs when the root is about to be built again (a language change words it anew); it gets the root itself.
pub type BeforeBuild = Arc<dyn Fn(&dyn HostedRoot) + Send + Sync>;

/// The status line of a root.
pub trait RootStatus: Send + Sync {
    /// What the status line says now; `None` when it is empty.
    fn status(&self) -> Option<Status>;

    /// Replace what the status line says; `None` empties it. The words are open (may be copied).
    fn set_status(&self, status: Option<Status>);

    /// Replace what the status line says, with the privacy of the words.
    fn set_status_with(&self, status: Option<Status>, privacy: Privacy);
}

/// The menus and shortcuts of a root.
pub trait RootMenus: Send + Sync {
    /// Put these menus into the root; `on_choose` receives the id of a chosen entry. Call again to change them.
    ///
    /// # Errors
    /// [`RootError::DuplicateMenuEntry`] if two entries have the same id; then nothing changes.
    fn set_menus(&self, menus: Vec<Menu>, on_choose: OnChoose) -> Result<(), RootError>;

    /// Install the shortcuts: the keymap, the words of a locked command (`say`) and the language of the root's own messages.
    /// A command a shortcut runs goes to the `on_choose` of [`RootMenus::set_menus`]; set the menus first.
    fn set_shortcuts(
        &self,
        keymap: Keymap,
        say: Box<dyn Fn(&TextKey) -> String + Send + Sync>,
        locale: Locale,
    );
}

/// The ROOT component a host shows: a title, a close request, a selected screen, a status line and menus.
pub trait HostedRoot: RootStatus + RootMenus {
    /// The name of this root, the same for every handle of it.
    fn id(&self) -> RootId;

    /// The title, as the host shows it.
    fn title(&self) -> String;

    /// Replace the title (a language change words it again). Returns whether the root has changed.
    fn set_title(&self, title: String) -> bool;

    /// Set what closes the host's window; the host calls this when it shows the root.
    fn set_quit(&self, close: Box<dyn Fn() + Send + Sync>);

    /// Ask the host to close. Returns `false` if no host is showing the root (nothing was asked).
    fn quit(&self) -> bool;

    /// Show the screen with this id. Returns `false` and changes nothing if there is none.
    fn select(&self, id: &str) -> bool;

    /// Set what runs before the root is built again (for example to word the title in the current language).
    fn set_before_build(&self, hook: BeforeBuild);
}

/// The one thing a toolkit part tells a host that asks for a root that is not its own: a refusal in words, never a panic.
#[must_use]
pub fn foreign_root(id: RootId) -> RootError {
    RootError::Refused(format!("the root {} was not made by this toolkit", id.0))
}
