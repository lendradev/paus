# Third-Party Notices

Paus depends on third-party software. Each dependency retains its own license.

## Direct dependencies

| Component | Version | License | Use |
|---|---|---|---|
| `gpui` | 0.2.2 | Apache-2.0 | GPU-accelerated UI framework (from Zed) |

## Design inspiration

The following projects informed Paus's design. No code from them is included.

| Project | License | Relationship |
|---|---|---|
| [Zed](https://github.com/zed-industries/zed) | GPL-3.0-or-later and Apache-2.0 (per crate) | UI architecture, editor layout, crate structure. Zed's editor core (`rope`, `text`, `editor`, `agent`, `agent_ui`) is GPL-3.0 and was **not** copied; those parts are reimplemented in Paus. |
| [Orca](https://github.com/stablyai/orca) | MIT | Agent orchestration model: worktree-as-isolation-unit, layered shell/daemon/runtime architecture, agent session concepts. |

See `docs/adr/0001-lisensi-dan-batas-reuse.md` in the internal docs directory for
the full reasoning.
