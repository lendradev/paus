---
title: Paus architecture
date: 2026-12-06
status: draft
tags: [architecture, crate, gpui, agent]
---

# Paus Architecture

This document describes the crate structure and the responsibility boundaries
between them. Licensing and reuse rules live in
[ADR 0001]({{< relref "adr/0001-license-and-reuse-boundary.md" >}}).

## Architectural principles

1. **Zed's patterns, our code.** The layer structure follows Zed (UI framework ->
   tree -> text buffer -> buffer management -> syntax/LSP -> workspace/project ->
   agent panel -> providers), but the GPL implementations are rewritten. See
   [ADR 0001]({{< relref "adr/0001-license-and-reuse-boundary.md" >}}).
2. **The core has no UI.** `paus-core` knows nothing about rendering. That keeps
   the logic testable without a GPU and lets the agent runtime run headless.
3. **Agents are peers, not subordinates.** An agent session owns its own state;
   the editor displays its results rather than driving it.
4. **Lightness as an architectural constraint.** Heavy dependencies (the LSP
   client, per-language tree-sitter grammars) are loaded lazily rather than
   linked statically.

## Cargo workspace

```
paus/
├── Cargo.toml            # workspace root
├── rust-toolchain.toml
├── crates/
│   ├── paus-core/        # data model: documents, workspace, project state
│   ├── paus-agent/       # agent orchestration: sessions, worktrees, CLI agent processes
│   └── paus-app/         # application shell: entry point and wiring
```

### `paus-core`

Owns the data model that every other layer depends on.

| Item | Status |
|---|---|
| `Document` (id, path, text, dirty) | draft |
| `Workspace` (collection of open items) | draft |
| `AgentSessionId` | draft |
| Text buffer (rope structure) | planned |
| Multi-buffer (many files open) | planned |

It must not depend on `paus-agent` or `paus-app`, and it carries no async
runtime. Concurrency is handled in the layers above.

### `paus-agent`

Owns running and supervising CLI coding agents.

| Item | Status |
|---|---|
| `AgentSession` (id, agent kind, worktree, state) | draft |
| `AgentKind` (ClaudeCode, Codex, Other) | draft |
| `SessionState` (Starting/Running/Idle/Finished/Failed) | draft |
| Worktree manager (create/reuse/prune via `git worktree`) | planned |
| Process runner (spawn CLI agent, stream output) | planned |
| Event bus (tool_use, tool_result, message) | planned |

Isolation between sessions uses **git worktrees**, the pattern taken from Orca:
one task equals one worktree, so parallel agents editing the same repository
never overwrite each other.

### `paus-app`

Owns the `paus` binary entry point, window setup, and GPUI wiring.

Later additions: `paus-ui` (widgets and layout), `paus-terminal` (PTY),
`paus-lsp` (LSP client).

## License boundary per crate

| Crate | License | May contain Zed code? |
|---|---|---|
| `paus-core` | Apache-2.0 OR MIT | No (would have to be GPL-3.0-or-later) |
| `paus-agent` | Apache-2.0 OR MIT | No |
| `paus-app` | Apache-2.0 OR MIT | No |

Because no Paus crate is GPL-licensed, no GPL Zed code may enter any of them.
Depending on Apache-2.0 crates from crates.io (gpui, sum_tree, watch,
scheduler, util) remains safe. See
[ADR 0001]({{< relref "adr/0001-license-and-reuse-boundary.md" >}}) for the full
rule and the per-crate licensing research behind it.

## The GPUI layer

GPUI (Apache-2.0, crates.io `gpui` 0.2.2) is the rendering foundation:

- Backends: the published `gpui` 0.2.2 uses `blade-graphics` 0.7, which is
  Vulkan on Linux and Metal on macOS. (`gpui_wgpu` is a Zed-internal crate and
  is not part of the published package.)
- Zed's default GPUI features: `font-kit`, `wayland`, `x11`, `windows-manifest`.
- Accessibility: `accesskit`, included in GPUI.

Paus consumes GPUI as an ordinary dependency. That is what makes a Zed-like
interface reachable without copyleft.

## Build policy summary

Full details, including the container recipe and the system libraries GPUI
needs, are in the [setup and build recipe]({{< relref "setup.md" >}}).

- **Rust compile, build, and test run inside a container.** Mandatory.
- The container is capped at roughly 30% of the CPU, with explicit memory and
  PID limits, and a tmpfs `CARGO_TARGET_DIR`.
- `cargo fetch` is fine on the host: it reads the network but compiles nothing.

## Decision records

| ADR | Topic | Status |
|---|---|---|
| [0001]({{< relref "adr/0001-license-and-reuse-boundary.md" >}}) | Project license and the boundary on reuse from Zed | accepted |
