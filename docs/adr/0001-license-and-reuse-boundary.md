---
title: ADR 0001 — Project license and the boundary on reuse from Zed
date: 2026-12-06
status: accepted
tags: [adr, licensing, zed, gpui]
---

# ADR 0001 — Project license and the boundary on reuse from Zed

## Status

Accepted

## Context

Paus is inspired 70% by Zed. Two questions had to be answered before any code
was written:

1. May Paus use Zed's code directly?
2. If not, which parts may be reused and which must be rewritten?

The licensing research (see
[Zed tech stack and per-crate licensing]({{< relref "../research/2026-12-06-zed-stack.md" >}}))
gives a clear answer:

- The Zed repository has 257 crates; 219 are GPL-3.0-or-later, 38 are Apache-2.0.
- `gpui`, Zed's UI framework, is Apache-2.0 and the **only** Zed crate with
  `publish = true` (version 0.2.2, on crates.io).
- Zed's editor core (`rope`, `text`, `editor`, `multi_buffer`), its LSP, project,
  workspace and terminal stacks, and its whole agent stack (`agent`,
  `agent_ui`, `acp_thread`, the LLM providers) are GPL-3.0-or-later.

Paus will be a public repository, and a closed-source fork is plausible later.

## Decision

1. **Paus is licensed Apache-2.0 OR MIT.** Dual licensing keeps a permissive
   fork path open and avoids source-disclosure obligations on Paus's own code.
   Apache-2.0 also grants an explicit patent license, which MIT does not, and
   that matters because Paus is a product intended for real use.

2. **Reuse directly from crates.io (Apache-2.0):** `gpui` and its backends
   (wgpu, Metal, D3D11), `sum_tree`, `watch`, `scheduler`, `util`, `path`,
   `collections`, `http_client`, `reqwest_client`, `zlog`, `ztracing`.

3. **Reimplement ourselves (GPL-3.0-or-later):** `rope`, `text`, `editor`,
   `multi_buffer`, `language`, `lsp`, `project`, `workspace`, `terminal`,
   `agent`, `agent_ui`, `acp_thread`, and the LLM providers.

4. **Hard rule:** patterns and architecture may be copied; code may not. Zed's
   GPL crates must not be copied, forked, or vendored into any Paus crate. The
   legitimate references are public documentation, RFCs, and Zed's issue tracker.

The crate boundaries that follow from this decision are described in the
[Paus architecture]({{< relref "../architecture.md" >}}).

## Rationale

- GPUI being Apache-2.0 and already on crates.io makes a Zed-like interface
  reachable with no copyleft at all. That was the single largest risk in this
  plan, and the research removed it.
- Dual Apache-2.0/MIT licensing gives flexibility without foreclosing a
  permissive fork later.
- Rewriting the editor core from scratch is expensive, but it is the price of
  keeping the repository permissive and patent-clean.

## Consequences

- **Positive:** Paus can depend on `gpui` directly. There is no obligation to
  open-source Paus itself. Licensing risk drops substantially.
- **Negative:** the effort to implement a text buffer, syntax highlighting, LSP,
  and the agent panel is far larger than simply forking Zed. The MVP timeline
  stretches accordingly.
- **Negative:** dependency additions need care. Zed's GPL crates are not
  published to crates.io, so adding one means vendoring it by hand. The
  tooling should use `cargo deny` and `cargo about` with the same license
  whitelist Zed uses in `script/licenses/zed-licenses.toml`.

## Alternatives considered

- **Fork GPL Zed outright.** Fastest path, but forces Paus to be GPL-3.0 with no
  patent grant. Rejected, because Paus is a product meant for wide use.
- **Write a renderer from scratch.** Freest, but forfeits all of GPUI's
  investment (wgpu, Metal, D3D11, accessibility via accesskit, font shaping).
  The effort is disproportionate to a "lightweight" goal. Rejected.
- **License Paus as GPL-3.0.** Legal, but closes off a permissive fork. Kept as
  a fallback if direct reuse of GPL Zed code later becomes necessary.

## References

- [Zed tech stack and per-crate licensing]({{< relref "../research/2026-12-06-zed-stack.md" >}})
- <https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/Cargo.toml>
- <https://raw.githubusercontent.com/zed-industries/zed/main/script/licenses/zed-licenses.toml>
