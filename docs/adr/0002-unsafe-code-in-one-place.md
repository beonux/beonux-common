<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: Unsafe code in named files only

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Sebastien Rousseau

## Context

The lock and the shared memory call the kernel, which Rust cannot check. Everything else can do without.

## Decision

Every crate forbids unsafe code but `core`. There it stands in the files that call the kernel, and `scripts/check_unsafe.py` holds the list. The owner agreed to these exceptions by name on 30 December 2026.

## What follows

- Whoever looks for memory faults has a short list to read.
- A new file with unsafe code fails the check.
