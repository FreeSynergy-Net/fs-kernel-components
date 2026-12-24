//! The Blinc side of the hosted-root contract: `AppWidget` is a `HostedRoot`, and `BlincRoots` keeps the widgets it hands out.
//!
//! Pattern: Adapter + Registry – the host sees only `Arc<dyn HostedRoot>` and a `RootId`; this engine object keeps the real
//! `AppWidget` of every root it adopted and finds it again by the id when it must show it. No downcast: a root of another engine
//! has an id this registry does not know, and that is refused in words.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_commands::{Keymap, TextKey};
use fs_components_form::hosted_menu::Menu;
use fs_components_form::hosted_root::{
    BeforeBuild, HostedRoot, OnChoose, RootError, RootId, RootMenus, RootStatus, foreign_root,
};
use fs_components_form::privacy::Privacy;
use fs_components_form::status::Status;
use fs_kernel_words::Locale;

use crate::error::AppError;
use crate::widget::{AppWidget, locked};

impl RootStatus for AppWidget {
    fn status(&self) -> Option<Status> {
        locked(&self.shell).status().cloned()
    }

    fn set_status(&self, status: Option<Status>) {
        AppWidget::set_status(self, status);
    }

    fn set_status_with(&self, status: Option<Status>, privacy: Privacy) {
        AppWidget::set_status_with(self, status, privacy);
    }
}

impl RootMenus for AppWidget {
    fn set_menus(&self, menus: Vec<Menu>, on_choose: OnChoose) -> Result<(), RootError> {
        AppWidget::set_menus(self, menus, on_choose).map_err(|why| match why {
            AppError::DuplicateMenuEntry(id) => RootError::DuplicateMenuEntry(id),
            other => RootError::Refused(other.to_string()),
        })
    }

    fn set_shortcuts(
        &self,
        keymap: Keymap,
        say: Box<dyn Fn(&TextKey) -> String + Send + Sync>,
        locale: Locale,
    ) {
        AppWidget::set_shortcuts(self, keymap, say, locale);
    }
}

impl HostedRoot for AppWidget {
    fn id(&self) -> RootId {
        RootId(self.id)
    }

    fn title(&self) -> String {
        locked(&self.shell).title().to_owned()
    }

    fn set_title(&self, title: String) -> bool {
        AppWidget::set_title(self, title)
    }

    fn set_quit(&self, close: Box<dyn Fn() + Send + Sync>) {
        AppWidget::set_quit(self, close);
    }

    fn quit(&self) -> bool {
        AppWidget::quit(self)
    }

    fn select(&self, id: &str) -> bool {
        AppWidget::select(self, id)
    }

    fn set_before_build(&self, hook: BeforeBuild) {
        *self
            .before_build
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(hook);
    }
}

/// The roots of the Blinc engine: it adopts an `AppWidget`, hands the host a `HostedRoot`, and gives the widget back to the
/// engine's own window code by the id. Clones share the registry.
#[derive(Clone, Default)]
pub struct BlincRoots {
    widgets: Arc<Mutex<HashMap<RootId, AppWidget>>>,
}

impl BlincRoots {
    /// An engine with no roots.
    pub fn new() -> Self {
        Self::default()
    }

    /// Take this widget into the registry and hand out its root.
    pub fn adopt(&self, widget: AppWidget) -> Arc<dyn HostedRoot> {
        let root: Arc<dyn HostedRoot> = Arc::new(widget.clone());
        self.widgets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(root.id(), widget);
        root
    }

    /// The widget behind this id, for the engine's window code (`build`, `styles`).
    ///
    /// # Errors
    /// [`RootError::Refused`] in words when this engine did not make the root.
    pub fn widget(&self, id: RootId) -> Result<AppWidget, RootError> {
        self.widgets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&id)
            .cloned()
            .ok_or_else(|| foreign_root(id))
    }

    /// Let go of the root (its window closed). Returns whether it was known.
    pub fn forget(&self, id: RootId) -> bool {
        self.widgets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id)
            .is_some()
    }
}
