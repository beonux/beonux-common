<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0001: A second process reads the file

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Films, pictures and PDF files come from strangers, and the libraries that read them are large. A fault in one of them would give the file the rights of the app.

## Decision

Each app reads such a file in a process of its own. Before the first byte that process locks itself in, with Landlock and seccomp, and only finished pieces come back.

## What follows

- A reader that was taken over can show a wrong picture. It cannot open the person's files or reach the network.
- Every number that comes back is checked before it is used.
- It works on Linux only. The rules are plain data, so they can be tested elsewhere.
