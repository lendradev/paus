# Contributing to Paus

Thanks for your interest. Paus is early, so the most useful contributions are
usually design discussion, bug reports, and focused code.

## Getting set up

Paus is a Rust workspace:

```bash
git clone https://github.com/lendradev/paus
cd paus
cargo build
cargo test --workspace
```

The toolchain version is pinned in `rust-toolchain.toml`.

**Builds run on a builder server.** Compiling Rust is heavy enough to make a
developer machine unpleasant, so the project builds remotely by default. If you
are working on this repository locally, use a remote builder or limit the host
build (container with `--cpus 1`). The procedure is documented in `CLAUDE.md`,
section 6b.

## Where things live

| Crate | Owns |
|---|---|
| `paus-core` | Data model: documents, workspace, project state. No UI, no async runtime. |
| `paus-agent` | Agent sessions, git worktree management, CLI agent processes. |
| `paus-app` | Application shell: entry point, GPUI window setup, wiring. |

Keep changes inside the crate that owns the behaviour. A change that needs to
touch several crates usually means the boundary is in the wrong place, and that
is worth discussing in an issue first.

## Before opening a pull request

- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- `cargo test --workspace` passes.
- New non-trivial logic has a test. A change in behaviour comes with a test that
  fails without it.
- Public API changes are documented, and `docs/` is updated where the change
  affects it.

## Design principles

These are the constraints a change is measured against. A change that violates
one needs a good reason, stated in the pull request.

1. **The core has no UI.** `paus-core` must not depend on GPUI or on
   `paus-agent`/`paus-app`.
2. **Light by construction.** New dependencies are attack surface and binary
   weight. Justify them; prefer the standard library.
3. **Permissive licensing.** Everything here is Apache-2.0 OR MIT. GPL-3.0 code
   from Zed must not be copied, forked, or vendored into this repository. This is
   deliberate, and it is the reason some parts are reimplemented rather than
   adapted. See `THIRD_PARTY_NOTICES.md`.
4. **Local first.** Paus stores nothing on a server unless the user asks it to.

## Reporting bugs

Open an issue with:

- What you did, what you expected, what happened instead.
- Your OS, and the output of `paus --version`.
- A minimal reproduction if you have one.

Security issues do not belong in a public issue. See `SECURITY.md`.

## License

Contributions are accepted under the Apache-2.0 OR MIT license, matching the
repository.
