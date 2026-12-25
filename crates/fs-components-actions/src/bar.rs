//! The row of action buttons of a kind or a record.
//!
//! Pattern: Result Object over the `Offers` of the resolved kind - built once from the answer, drawn from it, pressed through the
//! starter. Tell, don't ask: a caller presses a word and gets what came of it; a locked or absent word does nothing at all.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::{Locked, Offer, Offers, OffersScope, OffersSource};
use fs_kernel_types::contract_name::CommandWord;

use crate::button::{ActionButton, ButtonState};
use crate::starter::{ActionStarter, Outcome, Start};
use crate::words::ActionWords;

/// The buttons for one scope.
#[derive(Clone, Debug)]
pub struct ActionBar {
    scope: OffersScope,
    buttons: Vec<ActionButton>,
    unlabelled: Vec<CommandWord>,
    pending: Arc<AtomicBool>,
}

/// Clears the pending mark when the run ends or its future is dropped.
struct Open(Arc<AtomicBool>);

impl Drop for Open {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl ActionBar {
    /// Ask `source` what may be done in `scope` and make the buttons, in the order of `words`.
    ///
    /// # Errors
    /// The refusal of the source (the bar then draws nothing).
    #[allow(clippy::result_large_err)] // the refusal is the contract's own error type, as in `Reply`
    pub async fn read(
        source: &dyn OffersSource,
        scope: OffersScope,
        words: &ActionWords,
    ) -> Result<Self, Refusal> {
        let offers = source.offers(&scope).await?;
        Ok(Self::of(scope, &offers, words))
    }

    /// The buttons of an answer already read. A word without a row in `words` has no label and is not drawn (see
    /// [`ActionBar::unlabelled`]); a word the kind does not carry is not in the answer.
    #[must_use]
    pub fn of(scope: OffersScope, offers: &Offers, words: &ActionWords) -> Self {
        let mut buttons = Vec::new();
        for known in words.all() {
            let state = match (
                offers.workflow_of(known.word()),
                offers.reason_of(known.word()),
            ) {
                (Some(workflow), _) => ButtonState::Free(workflow.clone()),
                (None, Some(reason)) => ButtonState::Disabled(reason.clone()),
                (None, None) => continue,
            };
            buttons.push(ActionButton::new(
                known.word().clone(),
                known.label(),
                known.icon().clone(),
                state,
            ));
        }
        let unlabelled = offers
            .offered()
            .map(Offer::word)
            .chain(offers.locked().map(Locked::word))
            .filter(|word| words.find(word).is_none())
            .cloned()
            .collect();
        Self {
            scope,
            buttons,
            unlabelled,
            pending: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The buttons to draw, in order; empty when nothing is offered.
    #[must_use]
    pub fn buttons(&self) -> &[ActionButton] {
        &self.buttons
    }

    /// What the buttons are about.
    #[must_use]
    pub fn scope(&self) -> &OffersScope {
        &self.scope
    }

    /// Offered or locked words that have no row in the words file: not drawn, listed so a host can say so.
    #[must_use]
    pub fn unlabelled(&self) -> &[CommandWord] {
        &self.unlabelled
    }

    /// Is a run open? Clones of the bar share the mark. A host draws the buttons unpressable meanwhile (a state of the bar, not an outcome).
    #[must_use]
    pub fn is_pending(&self) -> bool {
        self.pending.load(Ordering::SeqCst)
    }

    /// Press the button of `word`: a free one starts its workflow through `starter` and answers how it ended; a locked one, a word
    /// that is not drawn, or a press while a run is pending does nothing (`None`, the starter is not called: one start per press).
    /// The caller's runtime drives the future; the bar is pending from the start until the future ends or is dropped.
    pub async fn press(&self, word: &CommandWord, starter: &dyn ActionStarter) -> Option<Outcome> {
        let button = self.buttons.iter().find(|button| button.word() == word)?;
        let ButtonState::Free(workflow) = button.state() else {
            return None;
        };
        if self.pending.swap(true, Ordering::SeqCst) {
            return None;
        }
        let _open = Open(Arc::clone(&self.pending));
        Some(
            starter
                .start(&Start::new(
                    workflow.clone(),
                    self.scope.clone(),
                    word.clone(),
                ))
                .await,
        )
    }
}
