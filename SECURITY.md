# Security Policy

## Supported versions

Paus is under active development and has no stable release yet. Security fixes
land on `main`. There are no long-term support branches yet.

## Reporting a vulnerability

Please report security issues privately rather than in a public issue or
discussion.

Open a [private security advisory](https://github.com/lendradev/paus/security/advisories/new)
on GitHub. If that is not possible for you, open a public issue that says only
that you want to report a vulnerability privately, without details.

Include:

- What the issue is, and what an attacker could do with it.
- Steps to reproduce, or a proof of concept.
- The version or commit you tested against.

You can expect an acknowledgement within a few days. Please give reasonable
time for a fix to be prepared before any public disclosure.

## Scope

Paus runs local coding agents with the user's own permissions, spawns processes,
and manages git worktrees. Issues in these areas are in scope:

- Command injection through agent output, file paths, or repository content.
- Path traversal in file handling, worktree management, or file open/save.
- Escaping the intended isolation between agent sessions.
- Secrets leaking into logs, telemetry, or generated files.
- Unsafe deserialization of data received from an agent process.

## Out of scope

- Vulnerabilities that require the user to already run untrusted code as
  themselves with no Paus involvement.
- Findings in third-party dependencies, unless Paus uses them in a way that
  creates or widens the exposure. Report those upstream.
- Denial of service through legitimately opening very large files, which is an
  expected resource cost rather than a defect.
