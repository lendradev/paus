<h1 align="center">Paus</h1>

<p align="center">
  A lightweight text editor and agentic development environment, written in Rust.
</p>

<p align="center">
  <a href="#status">Status</a> &middot;
  <a href="#why">Why</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#building">Building</a> &middot;
  <a href="#license">License</a>
</p>

---

## Status

**Early development.** The architecture is settled and the workspace exists, but
there is no working editor yet. Expect the API to change.

## Why

Daily work with AI coding agents is split across two windows: an editor for the
code, and a terminal for the agent. They drift out of sync, and parallel agents
routinely overwrite each other's edits because they share one working tree.

Paus puts both in one window and gives every agent its own `git worktree`, so
parallel sessions never collide.

## Design

Paus is inspired by two projects, and borrows from neither's code.

**From [Zed](https://github.com/zed-industries/zed)** — the UI and the internal
architecture. GPU-accelerated rendering, a layered crate structure, and a text
buffer designed for large files. GPUI, Zed's UI framework, is Apache-2.0 licensed
and published on crates.io, so Paus uses it as an ordinary dependency.

Zed's editor core (`rope`, `text`, `editor`) and its agent stack (`agent`,
`agent_ui`) are GPL-3.0. Those parts are **reimplemented** in Paus rather than
copied. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

**From [Orca](https://github.com/stablyai/orca)** — the agent orchestration model.
Orca is an Agent Development Environment: it runs many CLI coding agents (Claude
Code, Codex, and others) in parallel, each in its own worktree. Paus adopts the
worktree-as-isolation-unit model and the layered shell/daemon/runtime split.

Orca is MIT licensed, but it is an Electron app; Paus is a native Rust binary.
The model transfers, the stack does not.

### Principles

- **Light by construction.** Small binary, fast cold start, low idle memory.
- **The core has no UI.** `paus-core` knows nothing about rendering, which keeps
  the logic testable without a GPU and lets the agent runtime run headless.
- **Agents are peers, not subordinates.** An agent session owns its own state;
  the editor displays its results rather than driving it.
- **Permissive by default.** Everything in this repository is Apache-2.0 OR MIT.

### Layout

```
crates/
  paus-core/    data model: documents, workspace, project state
  paus-agent/   agent sessions, worktrees, CLI agent processes
  paus-app/     application shell: entry point and wiring
```

## Building

The toolchain is pinned by `rust-toolchain.toml`.

```bash
cargo build --release
cargo test --workspace
```

On a shared or resource-constrained machine, run the build inside a container
with explicit CPU, memory, and PID limits so it never takes over the machine.
The CI workflow does the same on every push.

## Documentation

The design docs live in this repository, under [`docs/`](docs/):

| Document | Contents |
|---|---|
| [Architecture](docs/architecture.md) | Crate structure, responsibility boundaries, the GPUI layer |
| [Setup](docs/setup.md) | Build recipe, container setup, Linux system dependencies |
| [Zed stack research](docs/research/2026-12-06-zed-stack.md) | Zed's tech stack and per-crate licensing |
| [Orca research](docs/research/2026-12-06-orca-ade.md) | Orca's agent orchestration model and what is worth porting |
| [ADR 0001](docs/adr/0001-license-and-reuse-boundary.md) | The license and the boundary on reuse from Zed |

The decisions behind them, in short:

| Decision | Summary |
|---|---|
| License | Apache-2.0 OR MIT, chosen to keep a permissive fork path open and to avoid source-disclosure obligations. |
| Zed reuse | GPUI and other Apache-2.0 crates are used as dependencies; GPL-3.0 editor and agent code is reimplemented. |
| Orca reuse | The worktree and session model is reimplemented in Rust. No Electron or TypeScript is carried over. |

## Contributing

Issues and pull requests are welcome. Build and test as described above, and
keep changes scoped to the crate that owns the behaviour.

## License

Apache-2.0 OR MIT. See [LICENSE-APACHE](LICENSE-APACHE) and
[LICENSE-MIT](LICENSE-MIT).
