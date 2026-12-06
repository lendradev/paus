//! Agent orchestration for Paus.
//!
//! Models an agent session: a CLI coding agent (Claude Code, Codex, ...) driven
//! inside its own git worktree so parallel sessions never collide.

use std::path::PathBuf;

/// A running or finished agent session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    pub id: SessionId,
    pub agent_kind: AgentKind,
    pub worktree: Option<PathBuf>,
    pub state: SessionState,
}

/// Identifier for an agent session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u64);

/// Which CLI agent backs a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentKind {
    ClaudeCode,
    Codex,
    Other,
}

/// Lifecycle of an agent session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Starting,
    Running,
    Idle,
    Finished,
    Failed,
}
