//! A fake hosted root for tests of a host: it keeps what the host tells it and answers like a real root, with no toolkit and no window.
//! Behind the feature `kit` (enable it in `[dev-dependencies]` of the crate that tests a host).
//!
//! Pattern: Fake object behind the port (test double) – every method of the three traits keeps its input in plain data the test reads
//! back; the screens it knows are named at the start, so `select` answers like a root with those screens.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use fs_components_commands::{Keymap, TextKey};
use fs_kernel_words::Locale;

use crate::hosted_menu::Menu;
use crate::hosted_root::{
    BeforeBuild, HostedRoot, OnChoose, RootError, RootId, RootMenus, RootStatus,
};
use crate::privacy::Privacy;
use crate::status::Status;

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct Kept {
    title: String,
    status: Option<(Status, Privacy)>,
    selected: Option<String>,
    menus: Vec<Menu>,
    shortcuts_set: bool,
    close: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
    closed: u32,
}

/// A root with a fixed id and a fixed set of screens.
pub struct FakeRoot {
    id: RootId,
    screens: HashSet<String>,
    kept: Mutex<Kept>,
    on_choose: Mutex<Option<OnChoose>>,
    hook: Mutex<Option<BeforeBuild>>,
}

impl FakeRoot {
    /// A root with this id, this title and these screen ids.
    #[must_use]
    pub fn new(id: u64, title: &str, screens: &[&str]) -> Self {
        Self {
            id: RootId(id),
            screens: screens.iter().map(|s| (*s).to_owned()).collect(),
            kept: Mutex::new(Kept {
                title: title.to_owned(),
                ..Kept::default()
            }),
            on_choose: Mutex::new(None),
            hook: Mutex::new(None),
        }
    }

    /// The menu entry a person chose: runs the `on_choose` the host gave; `false` when the host gave none yet.
    pub fn choose(&self, entry: &str) -> bool {
        locked(&self.on_choose).as_ref().is_some_and(|f| {
            f(entry);
            true
        })
    }

    /// The window is built again: runs the before-build hook the host set; `false` when there is none.
    pub fn build_again(&self) -> bool {
        let hook = locked(&self.hook).clone();
        hook.is_some_and(|h| {
            h(self);
            true
        })
    }

    /// The screen the host selected last.
    #[must_use]
    pub fn selected(&self) -> Option<String> {
        locked(&self.kept).selected.clone()
    }

    /// The menus the host put in, in order.
    #[must_use]
    pub fn menus(&self) -> Vec<Menu> {
        locked(&self.kept).menus.clone()
    }

    /// Whether the host installed shortcuts.
    #[must_use]
    pub fn shortcuts_set(&self) -> bool {
        locked(&self.kept).shortcuts_set
    }

    /// How often the host's close request ran.
    #[must_use]
    pub fn closed(&self) -> u32 {
        locked(&self.kept).closed
    }

    /// The privacy the status line was set with.
    #[must_use]
    pub fn status_privacy(&self) -> Option<Privacy> {
        locked(&self.kept).status.as_ref().map(|(_, p)| *p)
    }
}

impl RootStatus for FakeRoot {
    fn status(&self) -> Option<Status> {
        locked(&self.kept).status.clone().map(|(s, _)| s)
    }

    fn set_status(&self, status: Option<Status>) {
        self.set_status_with(status, Privacy::Open);
    }

    fn set_status_with(&self, status: Option<Status>, privacy: Privacy) {
        locked(&self.kept).status = status.map(|s| (s, privacy));
    }
}

impl RootMenus for FakeRoot {
    fn set_menus(&self, menus: Vec<Menu>, on_choose: OnChoose) -> Result<(), RootError> {
        let mut seen = HashSet::new();
        for entry in menus.iter().flat_map(|m| &m.entries) {
            if !seen.insert(entry.id.clone()) {
                return Err(RootError::DuplicateMenuEntry(entry.id.clone()));
            }
        }
        locked(&self.kept).menus = menus;
        *locked(&self.on_choose) = Some(on_choose);
        Ok(())
    }

    fn set_shortcuts(
        &self,
        _keymap: Keymap,
        _say: Box<dyn Fn(&TextKey) -> String + Send + Sync>,
        _locale: Locale,
    ) {
        locked(&self.kept).shortcuts_set = true;
    }
}

impl HostedRoot for FakeRoot {
    fn id(&self) -> RootId {
        self.id
    }

    fn title(&self) -> String {
        locked(&self.kept).title.clone()
    }

    fn set_title(&self, title: String) -> bool {
        let mut kept = locked(&self.kept);
        let changed = kept.title != title;
        kept.title = title;
        changed
    }

    fn set_quit(&self, close: Box<dyn Fn() + Send + Sync>) {
        locked(&self.kept).close = Some(std::sync::Arc::from(close));
    }

    fn quit(&self) -> bool {
        let close = locked(&self.kept).close.clone();
        close.is_some_and(|c| {
            c();
            locked(&self.kept).closed += 1;
            true
        })
    }

    fn select(&self, id: &str) -> bool {
        if !self.screens.contains(id) {
            return false;
        }
        locked(&self.kept).selected = Some(id.to_owned());
        true
    }

    fn set_before_build(&self, hook: BeforeBuild) {
        *locked(&self.hook) = Some(hook);
    }
}
