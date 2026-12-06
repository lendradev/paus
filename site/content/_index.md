---
title: "Paus"
description: "Paus is a text editor and an agentic development environment, written in Rust."
---

## What it is

Paus puts the code you are editing and the agents that change it in one
window. An editor pane on the left, an agent pane on the right, and the state
of both visible at the same time.

The problem it solves is narrow. Daily work with coding agents is split
across an editor and a terminal. The two drift apart, and parallel agents
routinely overwrite each other's edits because they share one working tree.
Paus gives every agent session its own `git worktree`, so the sessions cannot
collide.

## How it is put together

Three crates, separated by what they know about:

| Crate | Knows about | Does not know about |
|---|---|---|
| `paus-core` | documents, workspace, project state | rendering |
| `paus-agent` | sessions, worktrees, CLI agent processes | the editor UI |
| `paus-app` | the window, the wiring between the two | - |

`paus-core` has no UI dependency at all. That keeps the data model testable
without a GPU, and it lets the agent runtime run headless in a container or
over SSH.

## Where it comes from

The editor architecture is inspired by Zed: GPU-accelerated rendering, a
layered crate structure, and a text buffer built for large files. Zed's UI
framework, GPUI, is Apache-2.0 licensed and published on crates.io, so Paus
uses it as an ordinary dependency. Zed's editor core and its agent stack are
GPL-3.0, and those parts are reimplemented in Paus rather than copied.

The agent model is inspired by Orca, which runs many CLI coding agents in
parallel, each in its own worktree. Paus adopts the worktree-as-isolation
unit model and the layered shell, daemon, and runtime split. The model
transfers; the stack does not.

## Status

Early development. The architecture is settled and the workspace exists, but
there is no working editor yet. The API will change.
