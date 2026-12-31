<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: The core takes nothing from outside

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Crates for Landlock, seccomp and shared memory exist. Each brings more crates, and every app of the family would carry them.

## Decision

`core` and `texts` use the standard library only. `look` uses `gtk4`, because it draws.

## What follows

- The part that keeps strangers out is short enough to read as a whole.
- New calls of the kernel come in only when we write them.
