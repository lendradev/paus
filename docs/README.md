---
title: Documentation index — Paus
date: 2026-12-06
status: draft
tags: [documentation, index]
---

# Documentation — Paus

Index of the public design documents in this repository. Update this table
whenever a document is added, renamed, or changes status.

| Document | Contents | Status |
|---|---|---|
| [architecture.md]({{< relref "architecture.md" >}}) | Crate structure, responsibility boundaries, the GPUI layer | draft |
| [setup.md]({{< relref "setup.md" >}}) | Build recipe, container setup, system dependencies, and the gotchas already solved | draft |
| [research/2026-12-06-zed-stack.md]({{< relref "research/2026-12-06-zed-stack.md" >}}) | Zed's tech stack and per-crate licensing (257 crates) | draft |
| [research/2026-12-06-orca-ade.md]({{< relref "research/2026-12-06-orca-ade.md" >}}) | Orca ADE architecture, agentic features, what is worth porting | draft |
| [adr/0001-license-and-reuse-boundary.md]({{< relref "adr/0001-license-and-reuse-boundary.md" >}}) | Paus's license and the boundary on reuse from Zed | accepted |

## Layout

This folder holds the project's public design documents, inside the git
repository.

- `research/` — research reports and spike notes (`YYYY-MM-DD-topic.md`)
- `adr/` — final architecture decisions (`NNNN-title.md`)

General documents (architecture, setup) live directly in this folder. The
source code is at the repository root, alongside this folder.

## Language

All documents are written in English. See the language rule in the project
`CLAUDE.md`, section 5a.
