//! `empty-state` (the model): what a list or a page shows when there is nothing: a glyph, a title, a line of text, optionally
//! actions. The drawing lives in `fs-components-core`.
//!
//! Pattern: Builder. The words are the caller's (they say what is missing and what to do). Several actions stand in the order they
//! were added (the first is the main one); an action that `needs` a scope is offered only while the [`PageScope`] has a choice for
//! it (a task needs a board), otherwise it is not offered at all (no disabled button, no noise). No toolkit type.

use std::sync::Arc;

use fs_components_styles::IconName;

use crate::page_scope::{NoScope, PageScope};

/// What an action runs.
pub type ActionHandler = Arc<dyn Fn() + Send + Sync>;

/// One action of the surface.
#[derive(Clone)]
pub struct EmptyAction {
    name: String,
    label: String,
    needs: Option<String>,
    handler: ActionHandler,
}

impl EmptyAction {
    /// The name of the action (kebab case): the part of the id of its button.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The words on the button.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// What the button runs.
    pub fn handler(&self) -> &ActionHandler {
        &self.handler
    }
}

/// What an empty surface shows, as plain displayed values (no handler, no scope): the entry of a drawer that is given values that are
/// already bound, such as the scene of the compositor. [`EmptyState::values`] makes it from the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyValues {
    /// The prefix of the ids of the parts.
    pub id: String,
    /// The glyph, when there is one.
    pub glyph: Option<IconName>,
    /// The title.
    pub title: String,
    /// The line of text, when there is one.
    pub text: Option<String>,
    /// The actions that are offered, in the order they were added: `(name, label)`.
    pub actions: Vec<(String, String)>,
    /// The name of the main action (the first one added, also when it is not offered now): its button has the id `<id>-action`.
    pub main: Option<String>,
}

/// The empty surface.
#[derive(Clone)]
pub struct EmptyState {
    id: String,
    glyph: Option<IconName>,
    title: String,
    text: Option<String>,
    actions: Vec<EmptyAction>,
    scope: Arc<dyn PageScope>,
}

impl EmptyState {
    /// A surface with a `title` ("No appointments in this period").
    pub fn new(title: &str) -> Self {
        Self {
            id: "empty-state".to_owned(),
            glyph: None,
            title: title.to_owned(),
            text: None,
            actions: Vec::new(),
            scope: Arc::new(NoScope),
        }
    }

    /// The prefix of the ids of the parts.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// A glyph above the title.
    #[must_use]
    pub fn glyph(mut self, glyph: IconName) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// A line below the title.
    #[must_use]
    pub fn text(mut self, text: &str) -> Self {
        self.text = Some(text.to_owned());
        self
    }

    /// An action: a button with `label` ("Create appointment", "Clear search") that runs `handler`; always offered. The first action
    /// added is the main one (its button has the id `<id>-action`).
    #[must_use]
    pub fn action(self, label: &str, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.named_action("action", label, None, handler)
    }

    /// An action with a `name` (its button has the id `<id>-action-<name>`; the first action keeps `<id>-action`). With `needs` =
    /// `Some(scope)` it is offered only while the page scope has a choice for `scope` (see [`EmptyState::scope`]).
    #[must_use]
    pub fn named_action(
        mut self,
        name: &str,
        label: &str,
        needs: Option<&str>,
        handler: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        self.actions.push(EmptyAction {
            name: name.to_owned(),
            label: label.to_owned(),
            needs: needs.map(str::to_owned),
            handler: Arc::new(handler),
        });
        self
    }

    /// The page scope the `needs` of the actions are read from (default: none, so an action with a `needs` is not offered).
    #[must_use]
    pub fn scope(mut self, scope: Arc<dyn PageScope>) -> Self {
        self.scope = scope;
        self
    }

    /// The displayed values of the surface now: the actions that are offered (a scope that has no choice hides its action).
    pub fn values(&self) -> EmptyValues {
        EmptyValues {
            id: self.id.clone(),
            glyph: self.glyph,
            title: self.title.clone(),
            text: self.text.clone(),
            actions: self
                .offered()
                .map(|a| (a.name().to_owned(), a.label().to_owned()))
                .collect(),
            main: self.main_action().map(str::to_owned),
        }
    }

    /// The prefix of the ids of the parts.
    pub fn id_prefix(&self) -> &str {
        &self.id
    }

    /// The glyph above the title, if any.
    pub fn glyph_name(&self) -> Option<IconName> {
        self.glyph
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The line below the title, if any.
    pub fn line(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// The name of the main action (the first one added), also when it is not offered now.
    pub fn main_action(&self) -> Option<&str> {
        self.actions.first().map(EmptyAction::name)
    }

    /// The actions that are offered now, in the order they were added.
    pub fn offered(&self) -> impl Iterator<Item = &EmptyAction> {
        self.actions.iter().filter(|a| {
            a.needs
                .as_deref()
                .is_none_or(|scope| self.scope.chosen(scope).is_some())
        })
    }
}
