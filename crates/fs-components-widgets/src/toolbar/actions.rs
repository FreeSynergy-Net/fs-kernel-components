//! The row of action buttons of a record or kind, drawn by the toolbar.
//!
//! Pattern: Adapter - `ActionBar` (what the offers say, `fs-components-actions`) in, `Toolbar` items out; a press tells the bar, the bar
//! starts the workflow the offer names through the host's `ActionStarter`. The toolbar is the one button row (reasons as tooltips,
//! one tab stop, arrow keys); nothing here is a button of its own. No command name: the key of an item is the word of the offer,
//! the label a shared text object read in the language of the person, the icon name stays in the bar.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use fs_components_actions::{ActionBar, ActionStarter, Outcome};
use fs_components_words::Readable;
use fs_kernel_types::Surroundings;
use fs_kernel_types::contract_name::{CheckedName, CommandWord};

use super::{Item, Toolbar};
use crate::Element;
use crate::disabled::Why;
use crate::keys::{Handled, Key};
use fs_components_form::keymap::{ActionWord, ObjectActions};

/// The items of a bar: one button per drawn word, a locked one disabled with its reason as the tooltip; all pressable ones are disabled while a run is pending (draw again when it ends).
#[must_use]
pub fn items(bar: &ActionBar, around: &Surroundings) -> Vec<Item> {
    bar.buttons()
        .iter()
        .map(|button| {
            let item = Item::button(
                button.word().as_str(),
                button.label().said(around).text().to_owned(),
            );
            match button.reason() {
                Some(reason) => {
                    item.disabled_because(Why::Now(reason.said(around).text().to_owned()))
                }
                // A run is open: nothing can be pressed until it ends (the bar would refuse it anyway).
                None if bar.is_pending() => item.disabled(),
                None => item,
            }
        })
        .collect()
}

/// What the host's runtime takes to drive: a local future (the UI thread never awaits it itself).
pub type Drive = Pin<Box<dyn Future<Output = ()>>>;

type Shown = Arc<dyn Fn(&CommandWord, Outcome) + Send + Sync>;

/// Pattern: Facade - the bar, the starter and the place the outcome goes, behind one `build`.
pub struct ActionRow {
    toolbar: Toolbar,
    starts: Arc<Starts>,
}

/// Presses the button of a word: what the toolbar item and a key of the same object (`delete`) both go through, so the key starts the
/// same bound workflow as the button, with the same confirm step, and never anything else.
struct Starts {
    bar: ActionBar,
    starter: Arc<dyn ActionStarter + Send + Sync>,
    drive: Arc<dyn Fn(Drive) + Send + Sync>,
    shown: Shown,
}

impl Starts {
    fn press(&self, word: &CommandWord) {
        let (bar, starter, shown) = (
            self.bar.clone(),
            Arc::clone(&self.starter),
            Arc::clone(&self.shown),
        );
        let word = word.clone();
        (self.drive)(Box::pin(async move {
            if let Some(outcome) = bar.press(&word, starter.as_ref()).await {
                shown(&word, outcome);
            }
        }));
    }
}

impl ObjectActions for Starts {
    /// A word the bar draws is pressed like its button (a locked one does nothing there); a word it does not draw starts nothing.
    fn start(&self, word: &ActionWord) -> Handled {
        let Ok(command) = CommandWord::parse(word.as_str()) else {
            return false;
        };
        if !self.bar.buttons().iter().any(|b| *b.word() == command) {
            return false;
        }
        self.press(&command);
        true
    }
}

impl ActionRow {
    /// A row for `bar`, texts read in `around`. A press of a free button makes the future that starts its workflow through `starter`
    /// and gives it to `drive` (the host's runtime, e.g. spawn local); what came of it goes to `shown` with the word (the host shows
    /// the door's reason of a refusal, a toast or the result). A locked button, or a press while a run is pending, does nothing.
    #[must_use]
    pub fn new(
        bar: ActionBar,
        around: &Surroundings,
        starter: Arc<dyn ActionStarter + Send + Sync>,
        drive: impl Fn(Drive) + Send + Sync + 'static,
        shown: impl Fn(&CommandWord, Outcome) + Send + Sync + 'static,
    ) -> Self {
        let items = items(&bar, around);
        let starts = Arc::new(Starts {
            bar,
            starter,
            drive: Arc::new(drive),
            shown: Arc::new(shown),
        });
        let pressed = Arc::clone(&starts);
        let toolbar = Toolbar::new(items).on_press(move |key, _| {
            if let Ok(word) = CommandWord::parse(key) {
                pressed.press(&word);
            }
        });
        Self { toolbar, starts }
    }

    /// The port a key of an object action (`delete`) starts its workflow through: the very row of buttons, so the key does what the
    /// button does. Hand it to the keys of the object (`KeyRoute::with_objects`).
    #[must_use]
    pub fn objects(&self) -> Arc<dyn ObjectActions> {
        Arc::clone(&self.starts) as Arc<dyn ObjectActions>
    }

    /// The prefix of the ids of the row (the default is the toolbar's), for a page with several rows.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        self.toolbar = self.toolbar.id(id);
        self
    }

    /// A press of the keyboard on the row (arrows move, Enter and Space press the button under the cursor).
    pub fn press(&self, key: Key) -> Handled {
        self.toolbar.press(key)
    }

    /// The row, to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        self.toolbar.build()
    }
}
