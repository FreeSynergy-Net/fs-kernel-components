//! The hosted-root contract compiles and works with no toolkit: a fake root keeps what a host tells it.
//!
//! Tests: Fake object behind the port – the shape of every method is plain data.

use std::sync::{Arc, Mutex};

use fs_components_commands::{Keymap, TextKey};
use fs_components_form::hosted_menu::Menu;
use fs_components_form::hosted_root::{
    BeforeBuild, HostedRoot, OnChoose, RootError, RootId, RootMenus, RootStatus,
};
use fs_components_form::privacy::Privacy;
use fs_components_form::status::Status;
use fs_kernel_words::Locale;

#[derive(Default)]
struct Fake {
    title: Mutex<String>,
    status: Mutex<Option<(Status, Privacy)>>,
    close: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    hook: Mutex<Option<BeforeBuild>>,
}

impl RootStatus for Fake {
    fn status(&self) -> Option<Status> {
        self.status.lock().unwrap().clone().map(|(s, _)| s)
    }
    fn set_status(&self, status: Option<Status>) {
        self.set_status_with(status, Privacy::Open);
    }
    fn set_status_with(&self, status: Option<Status>, privacy: Privacy) {
        *self.status.lock().unwrap() = status.map(|s| (s, privacy));
    }
}

impl RootMenus for Fake {
    fn set_menus(&self, menus: Vec<Menu>, _on_choose: OnChoose) -> Result<(), RootError> {
        if menus.len() > 1 {
            return Err(RootError::Refused("one menu only".to_owned()));
        }
        Ok(())
    }
    fn set_shortcuts(
        &self,
        _keymap: Keymap,
        _say: Box<dyn Fn(&TextKey) -> String + Send + Sync>,
        _locale: Locale,
    ) {
    }
}

impl HostedRoot for Fake {
    fn id(&self) -> RootId {
        RootId(7)
    }
    fn title(&self) -> String {
        self.title.lock().unwrap().clone()
    }
    fn set_title(&self, title: String) -> bool {
        let mut mine = self.title.lock().unwrap();
        let changed = *mine != title;
        *mine = title;
        changed
    }
    fn set_quit(&self, close: Box<dyn Fn() + Send + Sync>) {
        *self.close.lock().unwrap() = Some(close);
    }
    fn quit(&self) -> bool {
        self.close.lock().unwrap().as_ref().is_some_and(|close| {
            close();
            true
        })
    }
    fn select(&self, id: &str) -> bool {
        id == "main"
    }
    fn set_before_build(&self, hook: BeforeBuild) {
        *self.hook.lock().unwrap() = Some(hook);
    }
}

#[test]
fn a_fake_root_works_through_the_trait_object() {
    let root: Arc<dyn HostedRoot> = Arc::new(Fake::default());
    assert!(root.set_title("A".to_owned()));
    assert!(!root.set_title("A".to_owned()));
    assert_eq!(root.title(), "A");
    assert!(!root.quit());
    root.set_quit(Box::new(|| {}));
    assert!(root.quit());
    assert!(root.select("main") && !root.select("other"));
    root.set_status(Some(Status::Problem("bad".to_owned())));
    assert_eq!(root.status(), Some(Status::Problem("bad".to_owned())));
    assert_eq!(root.id(), RootId(7));
    let hooked = Arc::new(Mutex::new(false));
    let seen = Arc::clone(&hooked);
    root.set_before_build(Arc::new(move |_root| *seen.lock().unwrap() = true));
}
