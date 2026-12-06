//! Workspace layout: the set of open items a window shows.

use crate::Document;

/// What a workspace pane is displaying.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceItem {
    Document(crate::Document),
    AgentSession(crate::AgentSessionId),
}

/// Identifier for an agent session within the workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AgentSessionId(pub(crate) u64);

/// The set of items open in a window.
#[derive(Debug, Clone, Default)]
pub struct Workspace {
    items: Vec<WorkspaceItem>,
}

impl Workspace {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_document(&mut self, document: Document) {
        self.items.push(WorkspaceItem::Document(document));
    }

    pub fn items(&self) -> &[WorkspaceItem] {
        &self.items
    }
}
