---
title: "About"
description: "What Paus is, who builds it, and how it is licensed."
---

## The project

Paus is a text editor and an agentic development environment, written in
Rust. It is a single native binary that opens a window, with an editor pane
and an agent pane side by side.

Every agent session inside Paus owns its own `git worktree`. When two
sessions edit the same file, they edit two different copies of it, and the
merge happens where it belongs: in a pull request, reviewed by a human.

## Principles

**Light by construction.** Small binary, fast cold start, low idle memory.

**The core has no UI.** `paus-core` knows nothing about rendering, so the
logic can be tested without a GPU and the agent runtime can run headless.

**Agents are peers, not subordinates.** An agent session owns its own state.
The editor displays what the agent did rather than driving it.

**Permissive by default.** Everything in the repository is Apache-2.0 OR MIT.

## Building from source

The toolchain is pinned by `rust-toolchain.toml`.

```bash
cargo build --release
cargo test --workspace
```

On a shared or resource-constrained machine, run the build inside a container
with explicit CPU, memory, and PID limits so it never takes over the machine.
The CI workflow does the same on every push.

## Licensing

Paus is Apache-2.0 OR MIT. The choice keeps a permissive fork path open and
avoids source-disclosure obligations.

Two upstream projects are involved in the design, and neither is vendored:

- **Zed** supplies the UI framework (GPUI, Apache-2.0, used as a normal
  dependency) and the architectural reference. Its GPL-3.0 editor core and
  agent stack are reimplemented in Paus.
- **Orca** supplies the agent orchestration model. It is MIT licensed, but it
  is an Electron application; Paus carries over the model, not the code.

The full list of third-party components is in `THIRD_PARTY_NOTICES.md`.
