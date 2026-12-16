//! The tools a canvas has.
//!
//! Pattern: Registry of Strategies – one tool per kind, one active. Filled from the binding (the program's form); the first
//! three are [`Toolbox::standard`]. A new tool is `with(tool)`, no `match`.

use std::sync::{Arc, Mutex};

use fs_components_form::capability::{Done, Told};
use fs_components_form::state::Reason;
use fs_kernel_decision::Ruling;

use super::{ConnectorTool, FrameTool, NoteTool, SelectTool, Tool, ToolIdentity};
use crate::lock::lock;
use crate::{FrameKindDecl, ToolName};

/// Pattern: Registry – the tools and the active one.
pub struct Toolbox {
    tools: Vec<Arc<dyn Tool>>,
    active: Mutex<usize>,
}

impl Toolbox {
    /// No tools: a canvas that only shows.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            tools: Vec::new(),
            active: Mutex::new(0),
        }
    }

    /// The first three tools, `select` active.
    #[must_use]
    pub fn standard() -> Self {
        Self::empty()
            .with(Arc::new(SelectTool::standard()))
            .with(Arc::new(ConnectorTool::standard()))
            .with(Arc::new(NoteTool::standard()))
    }

    /// With one more tool (the first added is active).
    #[must_use]
    pub fn with(mut self, tool: Arc<dyn Tool>) -> Self {
        self.tools.push(tool);
        self
    }

    /// With one frame tool per kind the owner declares (the kinds are the owner's data, never a list here).
    #[must_use]
    pub fn with_frame_kinds(self, kinds: &[FrameKindDecl]) -> Self {
        kinds.iter().fold(self, |toolbox, decl| {
            toolbox.with(Arc::new(FrameTool::new(decl.clone())))
        })
    }

    /// The names of the tools, in order.
    #[must_use]
    pub fn names(&self) -> Vec<ToolName> {
        self.tools.iter().map(|tool| tool.name().clone()).collect()
    }

    /// The name and icon name of each tool, in order (what a host shows as buttons).
    #[must_use]
    pub fn identities(&self) -> Vec<ToolIdentity> {
        self.tools
            .iter()
            .map(|tool| tool.identity().clone())
            .collect()
    }

    /// The active tool; `None` for an empty box.
    #[must_use]
    pub fn active(&self) -> Option<Arc<dyn Tool>> {
        self.tools.get(*lock(&self.active)).cloned()
    }

    /// Make the tool `name` active (the one before drops its gesture); a name the box does not have is a `No`.
    pub fn activate(&self, name: &ToolName) -> Told {
        let Some(at) = self.tools.iter().position(|tool| tool.name() == name) else {
            return Ruling::No(Reason::refused(404, "no-such-tool"));
        };
        let mut active = lock(&self.active);
        let changed = *active != at;
        if changed && let Some(before) = self.tools.get(*active) {
            before.cancel();
        }
        *active = at;
        Ruling::Yes(if changed {
            Done::Changed
        } else {
            Done::Unchanged
        })
    }
}
