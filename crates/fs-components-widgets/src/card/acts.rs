//! The card on the keyboard: a press becomes an action word of the key map, and the word becomes what the card does.
//!
//! Pattern: Command (receiver) over the table of `keys.rs` – the card is an [`Acts`] for the navigation words of kind `card`; a word of
//! the family `object-action` (`delete`) never reaches the card: it starts the BOUND WORKFLOW through the object port of the route, the
//! way the button of the same object does, so a key cannot skip what the button does.

use std::sync::Arc;

use fs_components_form::keymap::{Acts, KeyRoute, Meaning, WidgetKind};
use fs_kernel_types::contract_name::CommandWord;

use super::keys::{Mode, Step, step};
use super::widget::{Card, Outcome};
use fs_components_form::key::{Handled, KeyEvent};

/// The kind of widget of the key map (`[kind.card]` of the data file).
const KIND: &str = "card";

impl Card {
    /// The kind of widget the key map is asked for.
    #[must_use]
    pub fn kind() -> WidgetKind {
        WidgetKind::parse(KIND).unwrap_or_else(|_| unreachable!("the kind is a kebab word"))
    }

    /// The route of the keys of a card over the standard key map and no object behind the keys; replace it with [`Card::keys`].
    #[must_use]
    pub fn standard_keys() -> KeyRoute {
        KeyRoute::new(Self::kind())
    }

    /// Where the keys of the card are looked up: the map of the window, and the port an object action (`delete`) starts its workflow through.
    #[must_use]
    pub fn keys(mut self, route: KeyRoute) -> Self {
        self.route = route;
        self
    }

    /// A key. The map says what it means to a card; `Outcome::Nothing` = not the card's.
    pub fn key_press(&self, event: &KeyEvent) -> Outcome {
        match self.route.resolve(event) {
            Meaning::Word(word) => self.word(&word),
            // Only a card at rest (or locked, which the bar answers) has an object action; a held or carried one is moving.
            Meaning::Object(word)
                if matches!(self.mode(), Mode::Rest | Mode::Locked) && self.route.start(&word) =>
            {
                Outcome::Started(word)
            }
            Meaning::Free | Meaning::Object(_) => Outcome::Nothing,
        }
    }

    /// The handler the element binds to its keys: THE `key_press` above (never a second path), so the mode rule of the object actions
    /// (a held or carried card starts no workflow) holds for the drawn card as it does for a direct call.
    #[must_use]
    pub fn key_handler(&self) -> Arc<dyn Fn(KeyEvent) -> Handled + Send + Sync> {
        let card = self.clone();
        Arc::new(move |event| card.key_press(&event) != Outcome::Nothing)
    }

    /// What the card does with a navigation word in the mode it stands in.
    pub fn word(&self, word: &CommandWord) -> Outcome {
        let mode = self.mode();
        match step(mode, word) {
            Step::Pass => Outcome::Nothing,
            Step::Activate => {
                self.events.activate(&self.key);
                Outcome::Activated
            }
            Step::Menu => {
                self.events.menu(&self.key, self.anchor());
                Outcome::Menu
            }
            Step::Refuse => self.refuse_lift(),
            Step::Toggle if self.targets.is_none() && mode != Mode::Held => Outcome::Nothing,
            Step::Toggle => self.toggle(),
            Step::Cancel => self.give_up(),
            Step::Walk(walk) => Outcome::Walk(walk),
        }
    }
}

impl Acts for Card {
    fn act(&mut self, word: CommandWord) -> bool {
        self.word(&word) != Outcome::Nothing
    }
}
