//! Core data model for Paus.
//!
//! Holds the state every other crate depends on: open documents, workspace
//! layout, and the project a window is rooted at. Deliberately free of UI and
//! process-spawning concerns so both the app shell and the agent runtime can
//! depend on it.

pub mod workspace;

pub use workspace::{AgentSessionId, Workspace, WorkspaceItem};

/// A document open in the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub id: DocumentId,
    pub path: std::path::PathBuf,
    pub text: String,
    pub dirty: bool,
}

/// Stable identifier for a document within a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocumentId(u64);

impl DocumentId {
    pub fn new(raw: u64) -> Self {
        Self(raw)
    }
}
