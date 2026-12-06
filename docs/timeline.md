---
title: Roadmap and task timeline
date: 2026-12-06
status: draft
owner: Lendra
tags: [roadmap, timeline, tasks]
---
# Roadmap and task timeline

Paus is a Rust text editor and agentic development environment. The UI is
built on GPUI, and the agent model follows Orca ADE: one worktree per agent
session. This document is the task plan. It records what is finished, what is
being worked on now, and what is planned, in the order the work should happen.

The crate boundaries referenced throughout are described in
[architecture.md]({{< relref "architecture.md" >}}). The licensing and reuse
boundary is in [ADR 0001]({{< relref "adr/0001-license-and-reuse-boundary.md" >}}).
Build prerequisites for every phase are in
[setup.md]({{< relref "setup.md" >}}).

Status values are `done`, `in_progress`, and `planned`. Only work that
actually landed is marked `done`. `done` means the task is merged and
verified; `in_progress` means work is under way right now; `planned` means the
task is agreed but not started.

## Phase 1 - Foundation

Get the workspace building, licensed, and publishable so that every later
phase lands on a stable base.

| # | Task | Depends on | Status |
|---|---|---|---|
| 1.1 | Cargo workspace with three crates: `paus-core`, `paus-agent`, `paus-app` | - | done |
| 1.2 | GPUI 0.2.2 wired in, first window opens and renders | 1.1 | done |
| 1.3 | License set to Apache-2.0 OR MIT, reuse boundary written up in ADR 0001 | - | done |
| 1.4 | Vendored `xattr` 0.2.3 patch for the removed `libc::ENOATTR` constant | 1.2 | done |
| 1.5 | Public documentation published under `docs/` | 1.3 | done |
| 1.6 | Static site (Hugo) served through GitHub Pages | 1.5 | in_progress |

The three crates are deliberately thin right now. `paus-core` holds the data
model and knows nothing about rendering, `paus-agent` owns sessions and
worktrees, and `paus-app` is the shell that wires them together. Splitting
them early means the editor core can be tested without a display, which is
what the build and test recipe relies on.

## Phase 2 - Editor MVP

Turn the empty window into a working text editor. The buffer model comes
first, because every later editor feature reads from it.

| # | Task | Depends on | Status |
|---|---|---|---|
| 2.1 | Text buffer with a rope structure: insert and delete at any position without copying the whole text | 1.1 | planned |
| 2.2 | Multi-buffer: many open files over a single buffer model | 2.1 | planned |
| 2.3 | Soft wrap and display chunking, rendering only the visible lines | 2.1 | planned |
| 2.4 | Syntax highlighting via tree-sitter with incremental parsing | 2.1, 2.2 | planned |
| 2.5 | Command palette and keybinding map | 1.1 | planned |
| 2.6 | Search and replace within a buffer | 2.1 | planned |
| 2.7 | Multi-cursor editing | 2.1, 2.6 | planned |
| 2.8 | Panel tabs, status bar, minimap | 2.2, 2.3 | planned |

Nothing in this phase depends on the agent side. The buffer is the only
contract the editor features share, so tasks 2.5, 2.6, and 2.7 can be built
against a single buffer while 2.3 and 2.4 work on rendering.

## Phase 3 - Agent orchestration

Give the editor an agent that works in its own isolated worktree, with a
panel to supervise it and review what it changed.

| # | Task | Depends on | Status |
|---|---|---|---|
| 3.1 | Worktree manager: one `git worktree` per agent task, with create, reuse, and prune | 1.1 | planned |
| 3.2 | Process runner: spawn a CLI agent (Claude Code, Codex) and stream its output | 3.1 | planned |
| 3.3 | Normalized agent status: alive, busy, waiting for permission | 3.2 | planned |
| 3.4 | Agent hooks: permission hold and turn continuity | 3.3 | planned |
| 3.5 | Agent panel: session list, live output, and per-change diff review | 3.2, 3.3 | planned |
| 3.6 | Draft a commit or pull request from the agent result | 3.5 | planned |

A worktree is the isolation unit, not a folder path. Each agent task gets its
own git worktree, which is what makes it safe to let an agent edit files
while the user keeps working in the main checkout. The panel is where the
supervision happens: a human needs to see what the agent did before it
becomes a commit.

## Phase 4 - Terminal and integration

Add the two integrations an editor is expected to have, and open the surface
for third-party extensions.

| # | Task | Depends on | Status |
|---|---|---|---|
| 4.1 | Terminal panel on a native PTY | 1.1 | planned |
| 4.2 | LSP client for diagnostics and completion | 2.4 | planned |
| 4.3 | Extension and plugin registry | 2.5 | planned |

The LSP client comes after syntax highlighting because both need the same
tree-sitter parse of the open file. Highlighting gives a first answer for
what the file contains; the language server gives the authoritative one,
including diagnostics from the build system.

## Phase 5 - Polish

Make the editor comfortable in daily use, and let agents run beyond the local
machine.

| # | Task | Depends on | Status |
|---|---|---|---|
| 5.1 | Command palette made discoverable from the keyboard | 2.5 | planned |
| 5.2 | Search across worktrees | 2.6, 3.1 | planned |
| 5.3 | Remote runtime, running agents on another machine | 3.2 | planned |
| 5.4 | Automations: scheduled runs and webhook triggers | 3.4, 5.3 | planned |
| 5.5 | Theming and high contrast mode | 2.8 | planned |

Theming is late on purpose: it is a presentation layer, and every widget that
should honour a theme has to exist first. High contrast mode is a separate
item from theming because it has an accessibility requirement behind it, not
only a taste requirement.

## Sequencing

The critical path runs 1.1 to 2.1 to 2.4 to 4.2: a buffer model, syntax
highlighting, and language intelligence in that order, because each step needs
the previous one to have a stable shape. The agent side has its own path,
3.1 to 3.2 to 3.5, and it does not wait on the editor: the worktree manager
and the process runner only need the workspace from Phase 1, so agent work can
proceed in parallel with editor work. Two things can also run parallel across
phases: the terminal panel (4.1) is independent of the editor features and
depends only on the shell, and search across worktrees (5.2) needs only the
buffer search from 2.6 plus the worktree manager from 3.1.

Phase 1 item 1.4 is worth keeping in view even though it is marked `done`.
The vendored `xattr` patch is a maintenance obligation: it tracks an upstream
issue that is still open, so the patch has to be revisited whenever that
dependency is bumped.
